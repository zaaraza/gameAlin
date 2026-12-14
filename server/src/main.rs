use argon2::{
    password_hash::{
        Error as PasswordError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Argon2,
};
use axum::{
    extract::{Request, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::post,
    Json, Router,
};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tower_http::services::ServeDir;

#[path = "../../game_wasm/src/vector_items.rs"]
mod vector_items;
use vector_items::{BASIS_VECTORS, WORLD_HEIGHT, WORLD_WIDTH};

const SESSION_COOKIE: &str = "vector_valley_session";
const SESSION_TTL: Duration = Duration::from_secs(8 * 60 * 60);

type ApiError = (StatusCode, Json<ErrRes>);

struct AppState {
    db: Mutex<Connection>,
    sessions: Mutex<HashMap<String, Session>>,
    auth_slots: Semaphore,
}

struct Session {
    user_id: i64,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct AuthReq {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct MarkovLogRes {
    run_id: String,
    cycle_no: i64,
    entity: String,
    from_state: u8,
    to_state: u8,
    prob_overheat: f64,
}

#[derive(Serialize)]
struct AuthRes {
    user_id: i64,
    pos_x: f32,
    pos_y: f32,
    spotted_count: i64,
    vector_ids: Vec<u8>,
    hacked_orbs: u8,
    basis_first: u8,
    basis_second: u8,
    arena_flux: u8,
    boss_state: u8,
    victories: i64,
    current_floor: u8,
    gold: i64,
    potions: i64,
    sword_level: u8,
    armor_level: u8,
    mana_level: u8,
    dash_level: u8,
    shortcut_unlocked: bool,
    opened_chests: u8,
    floor1_levers: u8,
    floor2_unlocked: bool,
    miniboss_defeated: bool,
    miniboss2_defeated: bool,
    recent_logs: Vec<MarkovLogRes>,
}

#[derive(Serialize)]
struct ErrRes {
    error: String,
}

fn default_one_u8() -> u8 {
    1
}
fn default_gold() -> i64 {
    30
}
fn default_potions() -> i64 {
    1
}

#[derive(Deserialize)]
struct SaveReq {
    pos_x: f32,
    pos_y: f32,
    spotted_count: i64,
    #[serde(default)]
    vector_ids: Vec<u8>,
    #[serde(default)]
    hacked_orbs: u8,
    #[serde(default)]
    basis_first: u8,
    #[serde(default = "default_one_u8")]
    basis_second: u8,
    #[serde(default)]
    arena_flux: u8,
    #[serde(default)]
    boss_state: u8,
    #[serde(default)]
    victories: i64,
    #[serde(default)]
    current_floor: u8,
    #[serde(default = "default_gold")]
    gold: i64,
    #[serde(default = "default_potions")]
    potions: i64,
    #[serde(default = "default_one_u8")]
    sword_level: u8,
    #[serde(default = "default_one_u8")]
    armor_level: u8,
    #[serde(default = "default_one_u8")]
    mana_level: u8,
    #[serde(default = "default_one_u8")]
    dash_level: u8,
    #[serde(default)]
    shortcut_unlocked: bool,
    #[serde(default)]
    opened_chests: u8,
    #[serde(default)]
    floor1_levers: u8,
    #[serde(default)]
    floor2_unlocked: bool,
    #[serde(default)]
    miniboss_defeated: bool,
    #[serde(default)]
    miniboss2_defeated: bool,
}

#[derive(Deserialize)]
struct MarkovLogReq {
    run_id: String,
    cycle_no: i64,
    entity: String,
    from_state: u8,
    to_state: u8,
    prob_overheat: f64,
}

fn api_error(status: StatusCode, message: &str) -> ApiError {
    (
        status,
        Json(ErrRes {
            error: message.to_string(),
        }),
    )
}

fn internal_error(error: impl std::fmt::Display) -> ApiError {
    eprintln!("{error}");
    api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Terjadi kesalahan server.",
    )
}

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, ApiError> {
    mutex.lock().map_err(internal_error)
}

fn hash_password(password: &str) -> Result<String, PasswordError> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

fn migrate_passwords(conn: &mut Connection) -> Result<(), Box<dyn std::error::Error>> {
    conn.pragma_update(None, "secure_delete", true)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let legacy = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('users') WHERE name = 'password')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if legacy {
        tx.execute_batch("ALTER TABLE users RENAME COLUMN password TO password_hash;")?;
        let accounts = {
            let mut stmt = tx.prepare("SELECT id, password_hash FROM users")?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for (id, password) in accounts {
            let hash = hash_password(&password).map_err(|error| error.to_string())?;
            tx.execute(
                "UPDATE users SET password_hash = ?1 WHERE id = ?2",
                params![hash, id],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

fn has_column(conn: &Connection, table: &str, col: &str) -> Result<bool, rusqlite::Error> {
    conn.query_row(
        &format!("SELECT EXISTS(SELECT 1 FROM pragma_table_info('{table}') WHERE name = ?1)"),
        [col],
        |row| row.get(0),
    )
}

fn migrate_schema(conn: &mut Connection) -> Result<(), Box<dyn std::error::Error>> {
    conn.pragma_update(None, "foreign_keys", true)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            name TEXT PRIMARY KEY,
            applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        );",
    )?;

    conn.execute_batch(include_str!("../../migrations/01_init.sql"))?;
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (name) VALUES ('01_init.sql')",
        [],
    )?;

    migrate_passwords(conn)?;

    if !has_column(conn, "player_saves", "spotted_count")? {
        conn.execute_batch(include_str!("../../migrations/02_add_stats.sql"))?;
    }
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (name) VALUES ('02_add_stats.sql')",
        [],
    )?;

    if !has_column(conn, "player_saves", "hacked_orbs")? {
        conn.execute_batch(include_str!("../../migrations/03_basis_arena.sql"))?;
    } else {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS player_vectors (
                id INTEGER PRIMARY KEY,
                user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                item_id INTEGER NOT NULL,
                label TEXT NOT NULL,
                x REAL NOT NULL,
                y REAL NOT NULL,
                UNIQUE (user_id, item_id)
            );",
        )?;
    }
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (name) VALUES ('03_basis_arena.sql')",
        [],
    )?;

    if !has_column(conn, "player_saves", "arena_flux")? {
        conn.execute_batch(include_str!("../../migrations/04_markov_survivor.sql"))?;
    } else {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS markov_logs (
                id INTEGER PRIMARY KEY,
                user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                run_id TEXT NOT NULL CHECK (length(run_id) > 0),
                cycle_no INTEGER NOT NULL CHECK (cycle_no > 0),
                entity TEXT NOT NULL CHECK (entity IN ('boss', 'flux')),
                from_state INTEGER NOT NULL CHECK (from_state BETWEEN 0 AND 3),
                to_state INTEGER NOT NULL CHECK (to_state BETWEEN 0 AND 3),
                prob_overheat REAL NOT NULL,
                created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                UNIQUE (user_id, run_id, cycle_no, entity)
            );
            CREATE INDEX IF NOT EXISTS markov_logs_user_order ON markov_logs (user_id, id);",
        )?;
    }
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (name) VALUES ('04_markov_survivor.sql')",
        [],
    )?;

    if !has_column(conn, "player_saves", "gold")? {
        conn.execute_batch(include_str!("../../migrations/05_rpg_progression.sql"))?;
    }
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (name) VALUES ('05_rpg_progression.sql')",
        [],
    )?;

    if !has_column(conn, "player_saves", "mana_level")? {
        conn.execute_batch(include_str!("../../migrations/06_extended_dungeon.sql"))?;
    }
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (name) VALUES ('06_extended_dungeon.sql')",
        [],
    )?;

    Ok(())
}

fn resolve_paths() -> (PathBuf, PathBuf) {
    if Path::new("../public").is_dir() {
        (PathBuf::from("game.db"), PathBuf::from("../public"))
    } else {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        (manifest_dir.join("game.db"), manifest_dir.join("../public"))
    }
}

async fn no_cache_middleware(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store, must-revalidate"),
    );
    res
}

#[tokio::main]
async fn main() {
    let (db_path, public_dir) = resolve_paths();
    let mut conn = Connection::open(&db_path).expect("Gagal membuka game.db");
    migrate_schema(&mut conn).expect("Gagal menjalankan migrasi SQLite");

    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        sessions: Mutex::new(HashMap::new()),
        auth_slots: Semaphore::new(2),
    });
    let app = Router::new()
        .route("/api/login", post(login_or_register))
        .route("/api/save", post(save_progress))
        .route("/api/markov-log", post(record_markov_log))
        .nest_service("/", ServeDir::new(&public_dir))
        .layer(middleware::from_fn(no_cache_middleware))
        .with_state(state);

    let port = std::env::var("VECTOR_VALLEY_PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("Database SQLite: {}", db_path.display());
    println!("Folder statis: {}", public_dir.display());
    println!("Server berjalan di http://localhost:{port}");
    axum::serve(listener, app).await.unwrap();
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE).then_some(value))
}

fn session_user_id(state: &AppState, headers: &HeaderMap) -> Result<i64, ApiError> {
    let sessions = lock(&state.sessions)?;
    session_token(headers)
        .and_then(|token| sessions.get(token))
        .filter(|session| session.expires_at > Instant::now())
        .map(|session| session.user_id)
        .ok_or_else(|| {
            api_error(
                StatusCode::UNAUTHORIZED,
                "Sesi berakhir. Silakan login kembali.",
            )
        })
}

fn find_user(conn: &Connection, username: &str) -> rusqlite::Result<Option<(i64, String)>> {
    conn.query_row(
        "SELECT id, password_hash FROM users WHERE username = ?1",
        [username],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

fn authenticate(db: &Mutex<Connection>, req: AuthReq) -> Result<AuthRes, ApiError> {
    let username = req.username.trim();
    let existing = {
        let conn = lock(db)?;
        find_user(&conn, username).map_err(internal_error)?
    };
    let (user_id, stored_hash) = match existing {
        Some(user) => user,
        None => {
            let hash = hash_password(&req.password).map_err(internal_error)?;
            let conn = lock(db)?;
            conn.execute(
                "INSERT INTO users (username, password_hash) VALUES (?1, ?2) ON CONFLICT(username) DO NOTHING",
                params![username, hash],
            )
            .map_err(internal_error)?;
            find_user(&conn, username)
                .map_err(internal_error)?
                .ok_or_else(|| internal_error("Akun tidak ditemukan setelah registrasi"))?
        }
    };
    let parsed_hash = PasswordHash::new(&stored_hash).map_err(internal_error)?;
    match Argon2::default().verify_password(req.password.as_bytes(), &parsed_hash) {
        Ok(()) => (),
        Err(PasswordError::Password) => {
            return Err(api_error(
                StatusCode::UNAUTHORIZED,
                "Kata sandi untuk akun ini salah.",
            ))
        }
        Err(error) => return Err(internal_error(error)),
    }

    let conn = lock(db)?;
    conn.execute(
        "INSERT OR IGNORE INTO player_saves (user_id) VALUES (?1)",
        [user_id],
    )
    .map_err(internal_error)?;
    let res = conn
        .query_row(
            "SELECT pos_x, pos_y, spotted_count, hacked_orbs, basis_first, basis_second, arena_flux, boss_state, victories, current_floor, gold, potions, sword_level, armor_level, mana_level, dash_level, shortcut_unlocked, opened_chests, floor1_levers, floor2_unlocked, miniboss_defeated, miniboss2_defeated FROM player_saves WHERE user_id = ?1",
            [user_id],
            |row| {
                Ok(AuthRes {
                    user_id,
                    pos_x: row.get(0)?,
                    pos_y: row.get(1)?,
                    spotted_count: row.get(2)?,
                    vector_ids: Vec::new(),
                    hacked_orbs: row.get::<_, i64>(3)? as u8,
                    basis_first: row.get::<_, i64>(4)? as u8,
                    basis_second: row.get::<_, i64>(5)? as u8,
                    arena_flux: row.get::<_, i64>(6)? as u8,
                    boss_state: row.get::<_, i64>(7)? as u8,
                    victories: row.get(8)?,
                    current_floor: row.get::<_, i64>(9)? as u8,
                    gold: row.get(10)?,
                    potions: row.get(11)?,
                    sword_level: row.get::<_, i64>(12)? as u8,
                    armor_level: row.get::<_, i64>(13)? as u8,
                    mana_level: row.get::<_, i64>(14)? as u8,
                    dash_level: row.get::<_, i64>(15)? as u8,
                    shortcut_unlocked: row.get::<_, i64>(16)? != 0,
                    opened_chests: row.get::<_, i64>(17)? as u8,
                    floor1_levers: row.get::<_, i64>(18)? as u8,
                    floor2_unlocked: row.get::<_, i64>(19)? != 0,
                    miniboss_defeated: row.get::<_, i64>(20)? != 0,
                    miniboss2_defeated: row.get::<_, i64>(21)? != 0,
                    recent_logs: Vec::new(),
                })
            },
        )
        .map_err(internal_error)?;

    let mut stmt = conn
        .prepare("SELECT item_id FROM player_vectors WHERE user_id = ?1 ORDER BY item_id")
        .map_err(internal_error)?;
    let vector_ids = stmt
        .query_map([user_id], |row| Ok(row.get::<_, i64>(0)? as u8))
        .map_err(internal_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal_error)?;

    let mut log_stmt = conn
        .prepare(
            "SELECT run_id, cycle_no, entity, from_state, to_state, prob_overheat FROM markov_logs WHERE user_id = ?1 ORDER BY id DESC LIMIT 12",
        )
        .map_err(internal_error)?;
    let recent_logs = log_stmt
        .query_map([user_id], |row| {
            Ok(MarkovLogRes {
                run_id: row.get(0)?,
                cycle_no: row.get(1)?,
                entity: row.get(2)?,
                from_state: row.get::<_, i64>(3)? as u8,
                to_state: row.get::<_, i64>(4)? as u8,
                prob_overheat: row.get(5)?,
            })
        })
        .map_err(internal_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal_error)?;

    Ok(AuthRes {
        vector_ids,
        recent_logs,
        ..res
    })
}

async fn login_or_register(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<AuthReq>,
) -> Result<(HeaderMap, Json<AuthRes>), ApiError> {
    if req.username.trim().is_empty() || req.password.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Nama pengguna dan kata sandi wajib diisi.",
        ));
    }
    let auth_state = Arc::clone(&state);
    let response = tokio::task::spawn_blocking(move || {
        let _permit = auth_state.auth_slots.try_acquire().map_err(|_| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Server sedang sibuk. Coba login lagi.",
            )
        })?;
        authenticate(&auth_state.db, req)
    })
    .await
    .map_err(internal_error)??;

    let mut random = [0; 32];
    OsRng.try_fill_bytes(&mut random).map_err(internal_error)?;
    let token = SaltString::encode_b64(&random)
        .map_err(internal_error)?
        .to_string();
    let mut response_headers = HeaderMap::new();
    let cookie = format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}",
        SESSION_TTL.as_secs(),
    );
    response_headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(internal_error)?,
    );
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

    let mut sessions = lock(&state.sessions)?;
    let now = Instant::now();
    sessions.retain(|_, session| session.expires_at > now);
    if let Some(previous) = session_token(&headers) {
        sessions.remove(previous);
    }
    sessions.insert(
        token,
        Session {
            user_id: response.user_id,
            expires_at: now + SESSION_TTL,
        },
    );
    Ok((response_headers, Json(response)))
}

async fn save_progress(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SaveReq>,
) -> Result<&'static str, ApiError> {
    let user_id = session_user_id(&state, &headers)?;

    if !req.pos_x.is_finite()
        || !req.pos_y.is_finite()
        || !(0.0..=WORLD_WIDTH).contains(&req.pos_x)
        || !(0.0..=WORLD_HEIGHT).contains(&req.pos_y)
        || req.spotted_count < 0
        || req.hacked_orbs > 0b111
        || req.arena_flux > 2
        || req.boss_state > 3
        || req.victories < 0
        || req.current_floor > 5
        || req.gold < 0
        || !(0..=9).contains(&req.potions)
        || !(1..=4).contains(&req.sword_level)
        || !(1..=3).contains(&req.armor_level)
        || !(1..=3).contains(&req.mana_level)
        || !(1..=3).contains(&req.dash_level)
        || req.opened_chests > 0b11111
        || req.floor1_levers > 0b11
        || usize::from(req.basis_first) >= BASIS_VECTORS.len()
        || usize::from(req.basis_second) >= BASIS_VECTORS.len()
        || req
            .vector_ids
            .iter()
            .any(|&id| usize::from(id) >= BASIS_VECTORS.len())
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Data progres tidak valid.",
        ));
    }

    let mut conn = lock(&state.db)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(internal_error)?;
    let affected = tx
        .execute(
            "UPDATE player_saves SET pos_x = ?1, pos_y = ?2, spotted_count = ?3, hacked_orbs = ?4, basis_first = ?5, basis_second = ?6, arena_flux = ?7, boss_state = ?8, victories = ?9, current_floor = ?10, gold = ?11, potions = ?12, sword_level = ?13, armor_level = ?14, mana_level = ?15, dash_level = ?16, shortcut_unlocked = ?17, opened_chests = ?18, floor1_levers = ?19, floor2_unlocked = ?20, miniboss_defeated = ?21, miniboss2_defeated = ?22, updated_at = CURRENT_TIMESTAMP WHERE user_id = ?23",
            params![
                req.pos_x,
                req.pos_y,
                req.spotted_count,
                i64::from(req.hacked_orbs),
                i64::from(req.basis_first),
                i64::from(req.basis_second),
                i64::from(req.arena_flux),
                i64::from(req.boss_state),
                req.victories,
                i64::from(req.current_floor),
                req.gold,
                req.potions,
                i64::from(req.sword_level),
                i64::from(req.armor_level),
                i64::from(req.mana_level),
                i64::from(req.dash_level),
                i64::from(req.shortcut_unlocked),
                i64::from(req.opened_chests),
                i64::from(req.floor1_levers),
                i64::from(req.floor2_unlocked),
                i64::from(req.miniboss_defeated),
                i64::from(req.miniboss2_defeated),
                user_id
            ],
        )
        .map_err(internal_error)?;
    if affected == 0 {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "Progres tersimpan untuk akun ini tidak ditemukan.",
        ));
    }

    for &id in &req.vector_ids {
        let (label, vx, vy) = BASIS_VECTORS[usize::from(id)];
        tx.execute(
            "INSERT OR IGNORE INTO player_vectors (user_id, item_id, label, x, y) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![user_id, i64::from(id), label, vx, vy],
        )
        .map_err(internal_error)?;
    }
    tx.commit().map_err(internal_error)?;
    Ok("OK")
}

async fn record_markov_log(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<MarkovLogReq>,
) -> Result<&'static str, ApiError> {
    let user_id = session_user_id(&state, &headers)?;
    if req.run_id.trim().is_empty()
        || req.cycle_no <= 0
        || (req.entity != "boss" && req.entity != "flux")
        || req.from_state > 3
        || req.to_state > 3
        || !req.prob_overheat.is_finite()
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Log Markov tidak valid.",
        ));
    }

    let conn = lock(&state.db)?;
    conn.execute(
        "INSERT OR IGNORE INTO markov_logs (user_id, run_id, cycle_no, entity, from_state, to_state, prob_overheat) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            user_id,
            req.run_id.trim(),
            req.cycle_no,
            req.entity,
            i64::from(req.from_state),
            i64::from(req.to_state),
            req.prob_overheat
        ],
    )
    .map_err(internal_error)?;
    Ok("OK")
}
