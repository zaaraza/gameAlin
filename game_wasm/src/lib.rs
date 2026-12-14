mod basis;
mod dungeon;
mod linalg;
pub mod markov;
mod vector_items;

use dungeon::{
    build_floor_map, campfire_pos, floor_enemies, floor_spawn, is_throne_enrage_lava_tile,
    portal_pos, stairs_down_pos, EnemyKind, ALTAR_POSITIONS, BOSS_SPAWN, CHESTS,
    FLOOR1_LEVER_POSITIONS, FLOOR2_LEVER_POS, FLOOR2_MAGNET_POS, MURALS, NPCS, REGEN_CRYSTAL_POS,
    TILE_BUMPER, TILE_CARPET, TILE_GATE, TILE_ICE, TILE_LASER, TILE_LAVA, TILE_PORTAL,
    TILE_SPIKES, TILE_STAIRS_DOWN, TILE_WALL, TILE_WIND, TORCHES_FLOOR0, TORCHES_FLOOR1,
    TORCHES_FLOOR2, TORCHES_FLOOR3, TORCHES_FLOOR4, TORCHES_FLOOR5,
};
use linalg::{trainer_can_see, Vec2};
use markov::{advance, sample, stationary, Distribution, Transition};
use serde::{Deserialize, Serialize};
use vector_items::{
    BASIS_VECTORS, MAP_COLS, MAP_ROWS, STARTER_VECTOR_MASK, WORLD_HEIGHT, WORLD_WIDTH,
};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 640;
const HEIGHT: usize = 360;
const LIGHT_W: usize = WIDTH / 8;
const LIGHT_H: usize = HEIGHT.div_ceil(8);
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

const BOSS_MAX_HP: i32 = 550;
const MINIBOSS1_MAX_HP: i32 = 200;
const MINIBOSS2_MAX_HP: i32 = 220;
const REGEN_CRYSTAL_MAX_HP: i32 = 50;
const PHASE_BEAM_MANA_COST: i32 = 25;

const HERO_SPRITE: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/hero.rgba");
const SMITH_SPRITE: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/npc_smith.rgba");
const GOBLIN_SPRITE: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/enemy_goblin.rgba");
const MAGE_SPRITE: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/enemy_mage.rgba");
const CHARGER_SPRITE: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/enemy_charger.rgba");
const SHIELD_SPRITE: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/enemy_shield.rgba");
const MINIBOSS1_SPRITE: &[u8; 24 * 24 * 4] =
    include_bytes!("../../assets/sprites/miniboss_warden.rgba");
const MINIBOSS2_SPRITE: &[u8; 24 * 24 * 4] =
    include_bytes!("../../assets/sprites/miniboss_mage.rgba");
const BOSS_SPRITE: &[u8; 32 * 32 * 4] = include_bytes!("../../assets/sprites/boss_demon.rgba");
const CHEST_SPRITE: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/chest.rgba");
const ALTAR_SPRITE: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/altar_seal.rgba");
const RELIC_SPRITE: &[u8; 12 * 12 * 4] = include_bytes!("../../assets/sprites/relic_gem.rgba");

const FLUX_TRANSITION: Transition<3> =
    [[0.60, 0.25, 0.20], [0.25, 0.55, 0.25], [0.15, 0.20, 0.55]];

/// Matriks transisi Markov 4x4 Bos Besar:
/// State 0 = Seruduk (Charge), 1 = Hujan Spiral, 2 = Ledakan Zona (Cursed Nova), 3 = Kelelahan (Staggered).
pub fn boss_transition_matrix(hacked_count: u32, phase: u8) -> Transition<4> {
    if phase >= 3 {
        return if hacked_count >= 3 {
            [
                [0.26, 0.22, 0.22, 0.22],
                [0.24, 0.28, 0.22, 0.22],
                [0.22, 0.22, 0.28, 0.20],
                [0.28, 0.28, 0.28, 0.36],
            ]
        } else {
            [
                [0.34, 0.30, 0.28, 0.30],
                [0.30, 0.34, 0.28, 0.30],
                [0.28, 0.28, 0.36, 0.28],
                [0.08, 0.08, 0.08, 0.12],
            ]
        };
    }
    if phase == 2 {
        return if hacked_count >= 3 {
            [
                [0.22, 0.18, 0.18, 0.16],
                [0.20, 0.24, 0.18, 0.16],
                [0.18, 0.18, 0.24, 0.16],
                [0.40, 0.40, 0.40, 0.52],
            ]
        } else {
            [
                [0.32, 0.28, 0.26, 0.26],
                [0.28, 0.32, 0.26, 0.26],
                [0.26, 0.26, 0.34, 0.26],
                [0.14, 0.14, 0.14, 0.22],
            ]
        };
    }
    match hacked_count {
        0 => [
            [0.38, 0.30, 0.28, 0.32],
            [0.30, 0.36, 0.28, 0.32],
            [0.26, 0.28, 0.38, 0.28],
            [0.06, 0.06, 0.06, 0.08],
        ],
        1 => [
            [0.30, 0.26, 0.24, 0.24],
            [0.26, 0.30, 0.24, 0.24],
            [0.24, 0.24, 0.32, 0.24],
            [0.20, 0.20, 0.20, 0.28],
        ],
        2 => [
            [0.22, 0.20, 0.18, 0.18],
            [0.20, 0.22, 0.18, 0.18],
            [0.20, 0.20, 0.26, 0.16],
            [0.38, 0.38, 0.38, 0.48],
        ],
        _ => [
            [0.16, 0.14, 0.12, 0.12],
            [0.14, 0.16, 0.12, 0.12],
            [0.14, 0.14, 0.20, 0.10],
            [0.56, 0.56, 0.56, 0.66],
        ],
    }
}

fn state_one_hot_3(idx: u8) -> Distribution<3> {
    match idx {
        0 => [1.0, 0.0, 0.0],
        1 => [0.0, 1.0, 0.0],
        _ => [0.0, 0.0, 1.0],
    }
}

fn state_one_hot_4(idx: u8) -> Distribution<4> {
    match idx {
        0 => [1.0, 0.0, 0.0, 0.0],
        1 => [0.0, 1.0, 0.0, 0.0],
        2 => [0.0, 0.0, 1.0, 0.0],
        _ => [0.0, 0.0, 0.0, 1.0],
    }
}

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
    pub spotted_count: i32,
}

#[derive(Serialize)]
struct MarkovLogEvent {
    cycle_no: u32,
    entity: &'static str,
    from_state: u8,
    to_state: u8,
    prob_overheat: f64,
}

#[derive(Serialize)]
struct HudState<'a> {
    current_floor: u8,
    gold: i32,
    potions: i32,
    sword_level: u8,
    armor_level: u8,
    mana_level: u8,
    dash_level: u8,
    max_hp: i32,
    mana: i32,
    max_mana: i32,
    dash_cd: u8,
    shortcut_unlocked: bool,
    opened_chests_mask: u8,
    floor1_levers: u8,
    floor2_unlocked: bool,
    miniboss_defeated: bool,
    miniboss2_defeated: bool,
    miniboss_hp: i32,
    miniboss_max_hp: i32,
    miniboss_name: &'static str,
    inventory_mask: u8,
    basis_first: u8,
    basis_second: u8,
    basis_shift: bool,
    det: f32,
    spans_plane: bool,
    hacked_orbs_mask: u8,
    orb_hp: [i32; 3],
    spotted_count: i32,
    spotted: bool,
    cam_x: f32,
    cam_y: f32,
    last_event: &'a str,
    last_beam_summary: &'a str,
    nearby_prompt: &'a str,
    dialog_title: &'a str,
    dialog_body: &'a str,
    player_hp: i32,
    boss_hp: i32,
    boss_max_hp: i32,
    boss_shield_pct: u8,
    boss_state: u8,
    boss_phase: u8,
    regen_crystal_hp: i32,
    boss_probs: Distribution<4>,
    boss_matrix: Transition<4>,
    boss_stationary: Distribution<4>,
    arena_flux: u8,
    flux_probs: Distribution<3>,
    flux_stationary: Distribution<3>,
    game_outcome: u8,
    victories: i32,
    run_ticks: u32,
    objective_hint: String,
}

struct Enemy {
    kind: EnemyKind,
    pos: Vec2,
    vel: Vec2,
    dir: Vec2,
    hp: i32,
    max_hp: i32,
    attack_cd: u16,
    telegraph: u8,
    charge_ticks: u8,
    charge_dir: Vec2,
    hit_flash: u8,
    size: f32,
}

struct HazardZone {
    pos: Vec2,
    radius: f32,
    timer: u8,
    max_timer: u8,
    dmg: i32,
}

struct SwordSwingFx {
    timer: u8,
    max_timer: u8,
    origin: Vec2,
    aim_angle: f32,
    arc_half: f32,
    radius: f32,
    det: f32,
}

struct RailLaserFx {
    timer: u8,
    origin: Vec2,
    axis_px: Vec2,
}

struct BeamFx {
    timer: u8,
    origin: Vec2,
    mid: Vec2,
    end: Vec2,
}

struct HitSpark {
    pos: Vec2,
    vel: Vec2,
    timer: u8,
    color: [u8; 4],
}

struct Projectile {
    pos: Vec2,
    vel: Vec2,
    ttl: u16,
    color: [u8; 4],
    dmg: i32,
    bounces: u8,
}

fn math_to_screen(v: Vec2) -> Vec2 {
    Vec2::new(v.x, -v.y)
}

fn basis_vec(idx: u8) -> (&'static str, Vec2) {
    let i = usize::from(idx).min(BASIS_VECTORS.len() - 1);
    let (label, x, y) = BASIS_VECTORS[i];
    (label, Vec2::new(x, y))
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    lightmap: Vec<[f32; 3]>,
    map: [[u8; MAP_COLS]; MAP_ROWS],
    current_floor: u8,
    gold: i32,
    potions: i32,
    sword_level: u8,
    armor_level: u8,
    mana_level: u8,
    dash_level: u8,
    max_hp: i32,
    mana: i32,
    max_mana: i32,
    dash_ticks: u8,
    dash_cd: u8,
    dash_dir: Vec2,
    shortcut_unlocked: bool,
    opened_chests_mask: u8,
    floor1_levers: u8,
    floor2_unlocked: bool,
    miniboss_defeated: bool,
    miniboss2_defeated: bool,
    player_pos: Vec2,
    player_vel: Vec2,
    player_dir: Vec2,
    player_facing_left: bool,
    bounce_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    enemies: Vec<Enemy>,
    hazards: Vec<HazardZone>,
    spotted: bool,
    spotted_count: i32,
    tick: u32,
    input_mask: u8,
    inventory_mask: u8,
    basis_first: u8,
    basis_second: u8,
    basis_shift: bool,
    hacked_orbs_mask: u8,
    orb_hp: [i32; 3],
    sword_fx: Option<SwordSwingFx>,
    rail_fx: Option<RailLaserFx>,
    beam_fx: Option<BeamFx>,
    hit_sparks: Vec<HitSpark>,
    cooldown_sword: u8,
    cooldown_beam: u8,
    warden_hit_flash: u8,
    orb_hit_flash: [u8; 3],
    crystal_hit_flash: u8,
    cam_x: f32,
    cam_y: f32,
    last_event: String,
    last_beam_summary: String,
    nearby_prompt: String,
    active_dialog_title: String,
    active_dialog_body: String,
    seed: u32,
    player_hp: i32,
    player_invuln: u8,
    boss_hp: i32,
    boss_state: u8,
    boss_phase: u8,
    regen_crystal_hp: i32,
    boss_probs: Distribution<4>,
    boss_cycle_ticks: u32,
    boss_attack_ticks: u32,
    boss_telegraph_ticks: u8,
    boss_charge_ticks: u8,
    boss_charge_dir: Vec2,
    boss_spiral_waves: u8,
    enrage_summon_cycles: u8,
    arena_flux: u8,
    flux_probs: Distribution<3>,
    flux_cycle_ticks: u32,
    projectiles: Vec<Projectile>,
    game_outcome: u8,
    victories: i32,
    run_ticks: u32,
    cycle_no: u32,
    pending_logs: Vec<MarkovLogEvent>,
}

#[wasm_bindgen]
impl GameEngine {
    #[allow(clippy::too_many_arguments)]
    #[wasm_bindgen(constructor)]
    pub fn new(
        pos_x: f32,
        pos_y: f32,
        spotted_count: i32,
        hacked_orbs_mask: u8,
        basis_first: u8,
        basis_second: u8,
        seed: u32,
        arena_flux: u8,
        boss_state: u8,
        victories: i32,
        current_floor: u8,
        gold: i32,
        potions: i32,
        sword_level: u8,
        armor_level: u8,
        mana_level: u8,
        dash_level: u8,
        shortcut_unlocked: bool,
        opened_chests_mask: u8,
        floor1_levers: u8,
        floor2_unlocked: bool,
        miniboss_defeated: bool,
        miniboss2_defeated: bool,
    ) -> Self {
        let floor = current_floor.min(5);
        let sw_lv = sword_level.clamp(1, 4);
        let ar_lv = armor_level.clamp(1, 3);
        let mn_lv = mana_level.clamp(1, 3);
        let ds_lv = dash_level.clamp(1, 3);
        let max_hp = 100 + i32::from(ar_lv - 1) * 30;
        let max_mana = 100 + i32::from(mn_lv - 1) * 30;
        let max_idx = (BASIS_VECTORS.len() - 1) as u8;
        let bf = basis_first.min(max_idx);
        let bs = basis_second.min(max_idx);
        let hacked = hacked_orbs_mask & 0b111;
        let mut orb_hp = [30, 30, 30];
        for (i, hp) in orb_hp.iter_mut().enumerate() {
            if hacked & (1 << i) != 0 {
                *hp = 0;
            }
        }
        let flux = arena_flux.min(2);
        let b_state = boss_state.min(3);
        let boss_mat = boss_transition_matrix(hacked.count_ones(), 1);

        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            lightmap: vec![[0.5, 0.5, 0.5]; LIGHT_W * LIGHT_H],
            map: build_floor_map(floor),
            current_floor: floor,
            gold: gold.max(0),
            potions: potions.clamp(0, 9),
            sword_level: sw_lv,
            armor_level: ar_lv,
            mana_level: mn_lv,
            dash_level: ds_lv,
            max_hp,
            mana: max_mana,
            max_mana,
            dash_ticks: 0,
            dash_cd: 0,
            dash_dir: Vec2::new(0.0, -1.0),
            shortcut_unlocked,
            opened_chests_mask: opened_chests_mask & 0b11111,
            floor1_levers: floor1_levers & 0b11,
            floor2_unlocked,
            miniboss_defeated,
            miniboss2_defeated,
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            player_dir: Vec2::new(0.0, -1.0),
            player_facing_left: false,
            bounce_vel: Vec2::new(0.0, 0.0),
            trainer_pos: BOSS_SPAWN,
            trainer_dir: Vec2::new(0.0, 1.0),
            enemies: Vec::new(),
            hazards: Vec::new(),
            spotted: false,
            spotted_count,
            tick: 0,
            input_mask: 0,
            inventory_mask: STARTER_VECTOR_MASK,
            basis_first: bf,
            basis_second: bs,
            basis_shift: false,
            hacked_orbs_mask: hacked,
            orb_hp,
            sword_fx: None,
            rail_fx: None,
            beam_fx: None,
            hit_sparks: Vec::new(),
            cooldown_sword: 0,
            cooldown_beam: 0,
            warden_hit_flash: 0,
            orb_hit_flash: [0; 3],
            crystal_hit_flash: 0,
            cam_x: 0.0,
            cam_y: 0.0,
            last_event: String::from("Base Camp: Tempa perlengkapan atau turun ke Lantai 1!"),
            last_beam_summary: String::new(),
            nearby_prompt: String::new(),
            active_dialog_title: String::new(),
            active_dialog_body: String::new(),
            seed: if seed == 0 { 2026 } else { seed },
            player_hp: max_hp,
            player_invuln: 0,
            boss_hp: BOSS_MAX_HP,
            boss_state: b_state,
            boss_phase: 1,
            regen_crystal_hp: 0,
            boss_probs: advance(state_one_hot_4(b_state), boss_mat),
            boss_cycle_ticks: 0,
            boss_attack_ticks: 0,
            boss_telegraph_ticks: 0,
            boss_charge_ticks: 0,
            boss_charge_dir: Vec2::new(0.0, 1.0),
            boss_spiral_waves: 0,
            enrage_summon_cycles: 0,
            arena_flux: flux,
            flux_probs: advance(state_one_hot_3(flux), FLUX_TRANSITION),
            flux_cycle_ticks: 0,
            projectiles: Vec::new(),
            game_outcome: 0,
            victories,
            run_ticks: 0,
            cycle_no: 0,
            pending_logs: Vec::new(),
        };

        engine.spawn_floor_enemies();
        if !engine.player_pos.x.is_finite()
            || !engine.player_pos.y.is_finite()
            || engine.hits_wall(engine.player_pos.x, engine.player_pos.y)
        {
            engine.player_pos = floor_spawn(floor);
        }
        engine.refresh_nearby_prompt();
        engine.update_camera();
        engine.render();
        engine
    }

    fn spawn_floor_enemies(&mut self) {
        self.enemies.clear();
        for &(kind, ex, ey) in floor_enemies(self.current_floor) {
            if kind == EnemyKind::MiniBoss1 && self.miniboss_defeated {
                continue;
            }
            if kind == EnemyKind::MiniBoss2 && self.miniboss2_defeated {
                continue;
            }
            let (hp, size) = match kind {
                EnemyKind::Melee => (42, 16.0),
                EnemyKind::Ranged => (34, 16.0),
                EnemyKind::Charger => (48, 16.0),
                EnemyKind::ShieldKnight => (62, 16.0),
                EnemyKind::MiniBoss1 => (MINIBOSS1_MAX_HP, 24.0),
                EnemyKind::MiniBoss2 => (MINIBOSS2_MAX_HP, 24.0),
            };
            self.enemies.push(Enemy {
                kind,
                pos: Vec2::new(ex, ey),
                vel: Vec2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
                hp,
                max_hp: hp,
                attack_cd: 45,
                telegraph: 0,
                charge_ticks: 0,
                charge_dir: Vec2::new(0.0, 1.0),
                hit_flash: 0,
                size,
            });
        }
    }

    fn enter_floor(&mut self, floor: u8, spawn: Vec2) {
        self.current_floor = floor.min(5);
        self.map = build_floor_map(self.current_floor);
        self.player_pos = spawn;
        self.player_vel = Vec2::new(0.0, 0.0);
        self.bounce_vel = Vec2::new(0.0, 0.0);
        self.dash_ticks = 0;
        self.projectiles.clear();
        self.hazards.clear();
        self.sword_fx = None;
        self.rail_fx = None;
        self.beam_fx = None;
        self.hit_sparks.clear();
        self.spotted = false;
        self.spawn_floor_enemies();
        self.last_event = match self.current_floor {
            0 => String::from("Base Camp: Area aman untuk belanja, tempa, & pulih penuh."),
            1 => String::from("Lantai 1: Katakomba Es. Tarik 2 Tuas Barat & Timur!"),
            2 => String::from("Lantai 2: Lorong Badai & Magnet. Hati-hati Ksatria Perisai!"),
            3 => String::from("Lantai 3: Benteng Eksekutor. Kalahkan Mini-Boss 1 untuk Shortcut!"),
            4 => String::from("Lantai 4: Gua Lava. Hancurkan 3 Altar Segel & Penyihir Abisal!"),
            _ => String::from("Lantai 5: Ruang Persiapan & Takhta Raja Iblis (3 Fase)!"),
        };
        self.refresh_nearby_prompt();
        self.update_camera();
        self.render();
    }

    pub fn return_to_base_camp(&mut self) {
        self.game_outcome = 0;
        self.player_hp = self.max_hp;
        self.mana = self.max_mana;
        self.player_invuln = 0;
        self.reset_boss_state();
        self.enter_floor(0, floor_spawn(0));
    }

    fn reset_boss_state(&mut self) {
        self.boss_hp = BOSS_MAX_HP;
        self.boss_phase = 1;
        self.boss_state = 0;
        self.regen_crystal_hp = 0;
        self.trainer_pos = BOSS_SPAWN;
        let mat = boss_transition_matrix(self.hacked_orbs_mask.count_ones(), 1);
        self.boss_probs = advance(state_one_hot_4(0), mat);
        self.boss_cycle_ticks = 0;
        self.boss_attack_ticks = 0;
        self.boss_telegraph_ticks = 0;
        self.boss_charge_ticks = 0;
        self.boss_spiral_waves = 0;
        self.enrage_summon_cycles = 0;
    }

    pub fn reset_run(&mut self) {
        self.game_outcome = 0;
        self.player_hp = self.max_hp;
        self.mana = self.max_mana;
        self.player_invuln = 0;
        self.reset_boss_state();
        self.run_ticks = 0;
        let f = self.current_floor;
        self.enter_floor(f, floor_spawn(f));
    }

    pub fn load_inventory(&mut self, ids: &[u8]) {
        self.inventory_mask = STARTER_VECTOR_MASK;
        for &id in ids {
            if usize::from(id) < BASIS_VECTORS.len() {
                self.inventory_mask |= 1 << id;
            }
        }
        if self.inventory_mask & (1 << self.basis_first) == 0 {
            self.basis_first = 0;
        }
        if self.inventory_mask & (1 << self.basis_second) == 0 {
            self.basis_second = 1;
        }
        self.render();
    }

    pub fn set_basis(&mut self, first: u8, second: u8) -> bool {
        if usize::from(first) >= BASIS_VECTORS.len() || usize::from(second) >= BASIS_VECTORS.len() {
            return false;
        }
        let need = (1 << first) | (1 << second);
        if self.inventory_mask & need != need {
            return false;
        }
        self.basis_first = first;
        self.basis_second = second;
        let (l1, b1) = basis_vec(first);
        let (l2, b2) = basis_vec(second);
        let det = basis::determinant(b1, b2);
        if basis::spans_plane(b1, b2) {
            self.last_event = format!("Kartu ({l1}, {l2}) aktif. |det| = {:.1}.", det.abs());
        } else {
            self.last_event = format!(
                "MODE REL 1D! ({l1}, {l2}) segaris -> Tembus Laser & Klik Kiri tembak Laser 1D!"
            );
        }
        self.render();
        true
    }

    pub fn toggle_basis_shift(&mut self) -> bool {
        self.basis_shift = !self.basis_shift;
        self.last_event = if self.basis_shift {
            String::from("Jalan Miring AKTIF: gerak mengikuti arah Kartu 1 & 2.")
        } else {
            String::from("Jalan Miring NONAKTIF: gerak normal.")
        };
        self.render();
        self.basis_shift
    }

    pub fn trigger_dash(&mut self) -> bool {
        if self.dash_cd > 0 || self.dash_ticks > 0 || self.game_outcome != 0 {
            return false;
        }
        let mut dir = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            dir.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            dir.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            dir.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            dir.x += 1.0;
        }
        self.dash_dir = if dir.norm() > 0.1 {
            dir.normalize()
        } else if self.player_dir.norm() > 0.1 {
            self.player_dir.normalize()
        } else {
            Vec2::new(0.0, -1.0)
        };
        self.dash_ticks = 10;
        self.player_invuln = self.player_invuln.max(14);
        self.dash_cd = 54_u8.saturating_sub((self.dash_level - 1) * 10);
        self.spawn_sparks(self.player_pos.add(Vec2::new(8.0, 8.0)), [110, 225, 255, 255]);
        true
    }

    pub fn buy_potion(&mut self) -> bool {
        if self.gold < 25 || self.potions >= 9 {
            return false;
        }
        self.gold -= 25;
        self.potions += 1;
        self.last_event = format!("Beli 1 Potion! (Stok: {}, Emas: {})", self.potions, self.gold);
        self.render();
        true
    }

    pub fn upgrade_sword(&mut self) -> bool {
        let cost = match self.sword_level {
            1 => 35,
            2 => 65,
            3 => 100,
            _ => return false,
        };
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        self.sword_level += 1;
        self.last_event = format!("Pedang ditempa ke Lv.{}!", self.sword_level);
        self.render();
        true
    }

    pub fn upgrade_armor(&mut self) -> bool {
        let cost = match self.armor_level {
            1 => 40,
            2 => 80,
            _ => return false,
        };
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        self.armor_level += 1;
        self.max_hp = 100 + i32::from(self.armor_level - 1) * 30;
        self.player_hp = (self.player_hp + 30).min(self.max_hp);
        self.last_event = format!("Zirah Lv.{} (Max HP {})!", self.armor_level, self.max_hp);
        self.render();
        true
    }

    pub fn upgrade_mana_ring(&mut self) -> bool {
        let cost = match self.mana_level {
            1 => 35,
            2 => 75,
            _ => return false,
        };
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        self.mana_level += 1;
        self.max_mana = 100 + i32::from(self.mana_level - 1) * 30;
        self.mana = self.max_mana;
        self.last_event = format!("Cincin Mana Lv.{} (Max Mana {})!", self.mana_level, self.max_mana);
        self.render();
        true
    }

    pub fn upgrade_dash_boots(&mut self) -> bool {
        let cost = match self.dash_level {
            1 => 35,
            2 => 75,
            _ => return false,
        };
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        self.dash_level += 1;
        self.last_event = format!("Sepatu Dash Lv.{} (Cooldown lebih cepat)!", self.dash_level);
        self.render();
        true
    }

    pub fn drink_potion(&mut self) -> bool {
        if self.potions <= 0 || self.player_hp >= self.max_hp || self.game_outcome != 0 {
            return false;
        }
        self.potions -= 1;
        self.player_hp = (self.player_hp + 50).min(self.max_hp);
        self.last_event = format!("Minum Potion (+50 HP)! Sisa: {}", self.potions);
        self.render();
        true
    }

    pub fn interact(&mut self) -> String {
        if self.game_outcome != 0 {
            return String::new();
        }
        let pc = self.player_pos.add(Vec2::new(8.0, 8.0));

        for npc in &NPCS {
            if npc.floor == self.current_floor && pc.sub(npc.pos.add(Vec2::new(8.0, 8.0))).norm() <= 30.0 {
                if npc.is_shop {
                    return String::from("open_shop");
                }
                self.active_dialog_title = String::from(npc.title);
                self.active_dialog_body = String::from(npc.body);
                return String::from("open_dialog");
            }
        }

        if let Some(cf) = campfire_pos(self.current_floor) {
            if pc.sub(cf.add(Vec2::new(8.0, 8.0))).norm() <= 30.0 {
                self.player_hp = self.max_hp;
                self.mana = self.max_mana;
                self.last_event = String::from("Api Unggun: Darah & Mana pulih penuh + tersimpan!");
                self.render();
                return String::from("campfire_save");
            }
        }

        for ch in &CHESTS {
            if ch.floor == self.current_floor
                && (self.opened_chests_mask & (1 << ch.id) == 0)
                && pc.sub(ch.pos.add(Vec2::new(8.0, 8.0))).norm() <= 28.0
            {
                self.opened_chests_mask |= 1 << ch.id;
                self.gold += ch.gold;
                self.potions = (self.potions + ch.potions).min(9);
                let mut extra = String::new();
                if let Some(rid) = ch.relic_id {
                    self.inventory_mask |= 1 << rid;
                    let (label, vx, vy) = BASIS_VECTORS[usize::from(rid)];
                    extra = format!(" + Permata {label} ({vx},{vy})");
                }
                self.last_event = format!("Peti dibuka: +{} Emas, +{} Potion{extra}!", ch.gold, ch.potions);
                self.refresh_nearby_prompt();
                self.render();
                return String::from("chest");
            }
        }

        if self.current_floor == 1 {
            for (i, lv) in FLOOR1_LEVER_POSITIONS.iter().enumerate() {
                if (self.floor1_levers & (1 << i) == 0)
                    && pc.sub(lv.add(Vec2::new(8.0, 8.0))).norm() <= 28.0
                {
                    self.floor1_levers |= 1 << i;
                    self.last_event = if self.floor1_levers == 0b11 {
                        String::from("Kedua Tuas ditarik! Gerbang Lantai 2 terbuka!")
                    } else {
                        String::from("Tuas 1/2 ditarik! Cari 1 tuas lagi di sayap seberang.")
                    };
                    self.refresh_nearby_prompt();
                    self.render();
                    return String::from("lever");
                }
            }
        }

        if self.current_floor == 2
            && !self.floor2_unlocked
            && pc.sub(FLOOR2_LEVER_POS.add(Vec2::new(8.0, 8.0))).norm() <= 28.0
        {
            self.floor2_unlocked = true;
            self.last_event = String::from("Tuas Lantai 2 ditarik! Gerbang Benteng Lantai 3 terbuka!");
            self.refresh_nearby_prompt();
            self.render();
            return String::from("lever");
        }

        for mu in &MURALS {
            if mu.floor == self.current_floor && pc.sub(mu.pos.add(Vec2::new(8.0, 8.0))).norm() <= 30.0 {
                self.active_dialog_title = String::from(mu.title);
                self.active_dialog_body = String::from(mu.body);
                return String::from("open_dialog");
            }
        }

        if let Some(st) = stairs_down_pos(self.current_floor) {
            if pc.sub(st.add(Vec2::new(8.0, 8.0))).norm() <= 28.0 {
                if self.current_floor == 1 && self.floor1_levers != 0b11 {
                    self.last_event = String::from("Gerbang terkunci! Tarik kedua Tuas (Barat & Timur).");
                    self.render();
                    return String::new();
                }
                if self.current_floor == 2 && !self.floor2_unlocked {
                    self.last_event = String::from("Gerbang terkunci! Tarik Tuas di Timur.");
                    self.render();
                    return String::new();
                }
                if self.current_floor == 3 && !self.miniboss_defeated {
                    self.last_event = String::from("Kalahkan Ksatria Eksekutor terlebih dahulu!");
                    self.render();
                    return String::new();
                }
                if self.current_floor == 4 && !self.miniboss2_defeated {
                    self.last_event = String::from("Kalahkan Penyihir Abisal terlebih dahulu!");
                    self.render();
                    return String::new();
                }
                let next_f = self.current_floor + 1;
                self.enter_floor(next_f, floor_spawn(next_f));
                return String::from("stairs");
            }
        }

        if let Some(pt) = portal_pos(self.current_floor) {
            if pc.sub(pt.add(Vec2::new(8.0, 8.0))).norm() <= 28.0 {
                if self.current_floor == 0 {
                    if self.miniboss2_defeated {
                        self.enter_floor(5, floor_spawn(5));
                        return String::from("portal");
                    }
                    if self.shortcut_unlocked || self.miniboss_defeated {
                        self.enter_floor(3, Vec2::new(368.0, 120.0));
                        return String::from("portal");
                    }
                    self.last_event = String::from("Portal Pintas terkunci! Kalahkan Mini-Boss Lantai 3 dulu.");
                    self.render();
                    return String::new();
                }
                self.enter_floor(0, floor_spawn(0));
                return String::from("portal");
            }
        }

        String::new()
    }

    pub fn advance_flux(&mut self) -> u8 {
        let prev = self.arena_flux;
        self.flux_probs = advance(state_one_hot_3(prev), FLUX_TRANSITION);
        let (next_state, next_seed) = sample(self.flux_probs, self.seed);
        self.seed = next_seed;
        self.arena_flux = next_state as u8;
        self.cycle_no += 1;
        let flux_stat = stationary(FLUX_TRANSITION);
        self.pending_logs.push(MarkovLogEvent {
            cycle_no: self.cycle_no,
            entity: "flux",
            from_state: prev,
            to_state: self.arena_flux,
            prob_overheat: flux_stat[self.arena_flux as usize],
        });
        let name = match self.arena_flux {
            0 => "Aura Beku",
            1 => "Badai Lorong",
            _ => "Denyut Magnet",
        };
        self.last_event = format!("Cuaca Dungeon: {name}.");
        self.render();
        self.arena_flux
    }

    pub fn take_pending_log_json(&mut self) -> String {
        if self.pending_logs.is_empty() {
            return String::new();
        }
        let log = self.pending_logs.remove(0);
        serde_json::to_string(&log).expect("log serializable")
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn game_outcome(&self) -> u8 {
        self.game_outcome
    }

    fn boss_shield_pct(&self) -> u8 {
        let base = match self.hacked_orbs_mask.count_ones() {
            0 => 90,
            1 => 65,
            2 => 35,
            _ => 0,
        };
        if self.regen_crystal_hp > 0 {
            (base + 30).min(90)
        } else {
            base
        }
    }

    fn compute_objective_hint(&self) -> String {
        if self.game_outcome == 1 {
            return String::from("MENANG! Raja Iblis 3 Fase berhasil ditumbangkan!");
        }
        if self.game_outcome == 2 {
            return String::from("KALAH! Kembali ke Base Camp untuk upgrade atau coba lagi.");
        }
        match self.current_floor {
            0 => String::from("Base Camp: Tempa perlengkapan di Pandai Besi [E], lalu naik ke Lantai 1."),
            1 => {
                if self.floor1_levers != 0b11 {
                    format!("Lantai 1: Tarik 2 Tuas Barat & Timur ({}/2) + ambil Peti Permata A!", self.floor1_levers.count_ones())
                } else {
                    String::from("Gerbang Utara Lantai 1 terbuka! Masuk ke Tangga Utara menuju Lantai 2.")
                }
            }
            2 => {
                if !self.floor2_unlocked {
                    String::from("Lantai 2: Ambil Peti (C & B), hindari Perisai Ksatria, tarik Tuas Timur!")
                } else {
                    String::from("Gerbang Utara Lantai 2 terbuka! Naik ke Benteng Lantai 3.")
                }
            }
            3 => {
                if !self.miniboss_defeated {
                    String::from("Lantai 3: Ambil Peti D & kalahkan Mini-Boss Ksatria Eksekutor!")
                } else {
                    String::from("Shortcut 1 terbuka! Pakai Portal ke Base Camp atau lanjut ke Lantai 4.")
                }
            }
            4 => {
                let hc = self.hacked_orbs_mask.count_ones();
                if hc < 3 {
                    if self.hacked_orbs_mask == 0b011 && !self.is_collapsed_1d() {
                        String::from("Pasang Kartu A + B bersamaan untuk menembus Gerbang Laser ke Altar ke-3!")
                    } else {
                        format!("Lantai 4: Hancurkan 3 Altar Segel ({hc}/3) & kalahkan Penyihir Abisal!")
                    }
                } else if !self.miniboss2_defeated {
                    String::from("Semua Altar Hancur! Kalahkan Penyihir Abisal untuk buka gerbang ke Lantai 5!")
                } else {
                    String::from("Shortcut 2 terbuka! Masuk ke Tangga Utara menuju Ruang Takhta Lantai 5.")
                }
            }
            _ => {
                if self.regen_crystal_hp > 0 {
                    String::from("FASE 2: Hancurkan KRISTAL REGEN (kiri) segera agar Bos berhenti menyembuhkan diri!")
                } else if self.boss_phase == 3 {
                    String::from("FASE 3 ENRAGE! Hindari Ring Lava di tepi, Dash (Shift) & kalahkan Raja Iblis!")
                } else if self.boss_state == 3 {
                    String::from("IBLIS KELELAHAN (1.8x Damage)! Tebas sekarang untuk damage besar & isi Mana!")
                } else {
                    format!("Lantai 5 (Fase {}): Tebas pedang isi Mana, Dash (Shift) hindari Seruduk & Nova!", self.boss_phase)
                }
            }
        }
    }

    pub fn hud_state_json(&self) -> String {
        let (_, b1) = basis_vec(self.basis_first);
        let (_, b2) = basis_vec(self.basis_second);
        let det = basis::determinant(b1, b2);
        let spans = basis::spans_plane(b1, b2);
        let boss_mat = boss_transition_matrix(self.hacked_orbs_mask.count_ones(), self.boss_phase);
        let boss_stat = stationary(boss_mat);
        let flux_stat = stationary(FLUX_TRANSITION);
        let mini = self
            .enemies
            .iter()
            .find(|e| e.kind == EnemyKind::MiniBoss1 || e.kind == EnemyKind::MiniBoss2);
        let (mini_hp, mini_max, mini_name) = match mini {
            Some(e) if e.kind == EnemyKind::MiniBoss1 => (e.hp, MINIBOSS1_MAX_HP, "Ksatria Eksekutor"),
            Some(e) => (e.hp, MINIBOSS2_MAX_HP, "Penyihir Abisal"),
            None => (0, MINIBOSS1_MAX_HP, ""),
        };
        let hint = self.compute_objective_hint();
        serde_json::to_string(&HudState {
            current_floor: self.current_floor,
            gold: self.gold,
            potions: self.potions,
            sword_level: self.sword_level,
            armor_level: self.armor_level,
            mana_level: self.mana_level,
            dash_level: self.dash_level,
            max_hp: self.max_hp,
            mana: self.mana,
            max_mana: self.max_mana,
            dash_cd: self.dash_cd,
            shortcut_unlocked: self.shortcut_unlocked,
            opened_chests_mask: self.opened_chests_mask,
            floor1_levers: self.floor1_levers,
            floor2_unlocked: self.floor2_unlocked,
            miniboss_defeated: self.miniboss_defeated,
            miniboss2_defeated: self.miniboss2_defeated,
            miniboss_hp: mini_hp,
            miniboss_max_hp: mini_max,
            miniboss_name: mini_name,
            inventory_mask: self.inventory_mask,
            basis_first: self.basis_first,
            basis_second: self.basis_second,
            basis_shift: self.basis_shift,
            det,
            spans_plane: spans,
            hacked_orbs_mask: self.hacked_orbs_mask,
            orb_hp: self.orb_hp,
            spotted_count: self.spotted_count,
            spotted: self.spotted,
            cam_x: self.cam_x,
            cam_y: self.cam_y,
            last_event: &self.last_event,
            last_beam_summary: &self.last_beam_summary,
            nearby_prompt: &self.nearby_prompt,
            dialog_title: &self.active_dialog_title,
            dialog_body: &self.active_dialog_body,
            player_hp: self.player_hp,
            boss_hp: self.boss_hp,
            boss_max_hp: BOSS_MAX_HP,
            boss_shield_pct: self.boss_shield_pct(),
            boss_state: self.boss_state,
            boss_phase: self.boss_phase,
            regen_crystal_hp: self.regen_crystal_hp,
            boss_probs: self.boss_probs,
            boss_matrix: boss_mat,
            boss_stationary: boss_stat,
            arena_flux: self.arena_flux,
            flux_probs: self.flux_probs,
            flux_stationary: flux_stat,
            game_outcome: self.game_outcome,
            victories: self.victories,
            run_ticks: self.run_ticks,
            objective_hint: hint,
        })
        .expect("hud state serializable")
    }

    pub fn trigger_sword_dir(&mut self) {
        let dir = if self.player_dir.norm() < 0.1 {
            Vec2::new(1.0, 0.0)
        } else {
            self.player_dir.normalize()
        };
        self.perform_sword_swing(dir);
    }

    pub fn trigger_sword_at_screen(&mut self, sx: f32, sy: f32) {
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let world_target = Vec2::new(self.cam_x + sx, self.cam_y + sy);
        let dir = world_target.sub(player_center).normalize();
        let aim = if dir.norm() < 0.05 { self.player_dir } else { dir };
        self.perform_sword_swing(aim);
    }

    fn refill_mana_on_hit(&mut self) {
        let gain = 18 + i32::from(self.mana_level - 1) * 4;
        self.mana = (self.mana + gain).min(self.max_mana);
    }

    fn perform_sword_swing(&mut self, aim_dir: Vec2) {
        if self.cooldown_sword > 0 || self.game_outcome != 0 {
            return;
        }
        self.cooldown_sword = 16;
        if aim_dir.x < -0.1 {
            self.player_facing_left = true;
        } else if aim_dir.x > 0.1 {
            self.player_facing_left = false;
        }

        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let (_, b1) = basis_vec(self.basis_first);
        let (_, b2) = basis_vec(self.basis_second);
        let det = basis::determinant(b1, b2);

        if basis::spans_plane(b1, b2) {
            let radius = 26.0 + (self.sword_level as f32) * 3.5 + det.abs().clamp(0.5, 2.0) * 3.0;
            let arc_half = 1.0_f32;
            let cos_half = arc_half.cos();
            let base_dmg = (8 + i32::from(self.sword_level) * 3)
                + (det.abs().clamp(0.5, 2.5) * 2.0).round() as i32;
            let mut hits = 0;

            let mut idx = 0;
            while idx < self.enemies.len() {
                let ec = self.enemies[idx].pos.add(Vec2::new(
                    self.enemies[idx].size * 0.5,
                    self.enemies[idx].size * 0.5,
                ));
                let rel = ec.sub(player_center);
                let dist = rel.norm();
                let in_cone = dist < 4.0
                    || (dist <= radius + self.enemies[idx].size * 0.45
                        && rel.normalize().dot(aim_dir) >= cos_half);
                if in_cone {
                    self.damage_enemy_at(idx, base_dmg, rel.normalize(), false);
                    self.refill_mana_on_hit();
                    hits += 1;
                    if idx < self.enemies.len() && self.enemies[idx].hp <= 0 {
                        continue;
                    }
                }
                idx += 1;
            }

            if self.current_floor == 4 {
                for i in 0..3 {
                    if self.orb_hp[i] > 0 {
                        let oc = ALTAR_POSITIONS[i].add(Vec2::new(8.0, 8.0));
                        let rel = oc.sub(player_center);
                        let dist = rel.norm();
                        if dist <= radius + 8.0 && (dist < 4.0 || rel.normalize().dot(aim_dir) >= cos_half) {
                            self.damage_orb(i, base_dmg);
                            self.refill_mana_on_hit();
                            hits += 1;
                        }
                    }
                }
            }

            if self.current_floor == 5 {
                if self.regen_crystal_hp > 0 {
                    let cc = REGEN_CRYSTAL_POS.add(Vec2::new(8.0, 8.0));
                    let rel = cc.sub(player_center);
                    let dist = rel.norm();
                    if dist <= radius + 10.0 && (dist < 4.0 || rel.normalize().dot(aim_dir) >= cos_half) {
                        self.damage_regen_crystal(base_dmg);
                        self.refill_mana_on_hit();
                        hits += 1;
                    }
                }
                let bc = self.trainer_pos.add(Vec2::new(16.0, 16.0));
                let rel_b = bc.sub(player_center);
                let dist_b = rel_b.norm();
                if dist_b <= radius + 18.0 && (dist_b < 4.0 || rel_b.normalize().dot(aim_dir) >= cos_half) {
                    self.damage_boss(base_dmg, false);
                    self.refill_mana_on_hit();
                    hits += 1;
                }
            }

            self.sword_fx = Some(SwordSwingFx {
                timer: 10,
                max_timer: 10,
                origin: player_center,
                aim_angle: aim_dir.y.atan2(aim_dir.x),
                arc_half,
                radius,
                det,
            });
            if hits > 0 {
                self.last_event = format!("Tebasan Pedang Lv.{} mengenai {hits} target (+Mana)!", self.sword_level);
            }
        } else {
            let axis = math_to_screen(b1).normalize();
            let dir = if axis.norm() < 1e-6 { Vec2::new(1.0, 0.0) } else { axis };
            let dmg = 11 + i32::from(self.sword_level) * 2;
            let mut hits = 0;

            let mut idx = 0;
            while idx < self.enemies.len() {
                let ec = self.enemies[idx].pos.add(Vec2::new(
                    self.enemies[idx].size * 0.5,
                    self.enemies[idx].size * 0.5,
                ));
                let rel = ec.sub(player_center);
                let along = rel.dot(dir);
                let perp = rel.sub(dir.scale(along)).norm();
                if along.abs() <= 170.0 && perp <= 14.0 {
                    self.damage_enemy_at(idx, dmg, dir, true);
                    self.refill_mana_on_hit();
                    hits += 1;
                    if idx < self.enemies.len() && self.enemies[idx].hp <= 0 {
                        continue;
                    }
                }
                idx += 1;
            }

            if self.current_floor == 4 {
                for i in 0..3 {
                    if self.orb_hp[i] > 0 {
                        let oc = ALTAR_POSITIONS[i].add(Vec2::new(8.0, 8.0));
                        let rel = oc.sub(player_center);
                        let along = rel.dot(dir);
                        let perp = rel.sub(dir.scale(along)).norm();
                        if along.abs() <= 170.0 && perp <= 12.0 {
                            self.damage_orb(i, dmg);
                            self.refill_mana_on_hit();
                            hits += 1;
                        }
                    }
                }
            }

            if self.current_floor == 5 {
                if self.regen_crystal_hp > 0 {
                    let cc = REGEN_CRYSTAL_POS.add(Vec2::new(8.0, 8.0));
                    let rel = cc.sub(player_center);
                    let along = rel.dot(dir);
                    let perp = rel.sub(dir.scale(along)).norm();
                    if along.abs() <= 170.0 && perp <= 14.0 {
                        self.damage_regen_crystal(dmg);
                        self.refill_mana_on_hit();
                        hits += 1;
                    }
                }
                let bc = self.trainer_pos.add(Vec2::new(16.0, 16.0));
                let rel_b = bc.sub(player_center);
                let along_b = rel_b.dot(dir);
                let perp_b = rel_b.sub(dir.scale(along_b)).norm();
                if along_b.abs() <= 170.0 && perp_b <= 18.0 {
                    self.damage_boss(dmg, true);
                    self.refill_mana_on_hit();
                    hits += 1;
                }
            }

            self.rail_fx = Some(RailLaserFx {
                timer: 12,
                origin: player_center,
                axis_px: dir.scale(170.0),
            });
            self.last_event = format!("Laser 1D Penembus ({hits} kena).");
        }
        self.render();
    }

    pub fn trigger_phase_beam_auto(&mut self) {
        if self.game_outcome != 0 {
            return;
        }
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let mut best: Option<(f32, Vec2)> = None;
        if self.current_floor == 5 && self.regen_crystal_hp > 0 {
            best = Some((0.0, REGEN_CRYSTAL_POS.add(Vec2::new(8.0, 8.0))));
        }
        if best.is_none() {
            for e in &self.enemies {
                let c = e.pos.add(Vec2::new(e.size * 0.5, e.size * 0.5));
                let d = c.sub(player_center).norm();
                if d <= 260.0 && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, c));
                }
            }
        }
        if best.is_none() && self.current_floor == 4 {
            for i in 0..3 {
                if self.orb_hp[i] > 0 {
                    let c = ALTAR_POSITIONS[i].add(Vec2::new(8.0, 8.0));
                    let d = c.sub(player_center).norm();
                    if d <= 260.0 && best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, c));
                    }
                }
            }
        }
        let target = match best {
            Some((_, pos)) => pos,
            None => self.trainer_pos.add(Vec2::new(16.0, 16.0)),
        };
        self.fire_phase_beam_world(target);
    }

    pub fn trigger_phase_beam_at_screen(&mut self, sx: f32, sy: f32) {
        if self.game_outcome != 0 {
            return;
        }
        let wx = (self.cam_x + sx).clamp(0.0, WORLD_WIDTH);
        let wy = (self.cam_y + sy).clamp(0.0, WORLD_HEIGHT);
        self.fire_phase_beam_world(Vec2::new(wx, wy));
    }

    fn fire_phase_beam_world(&mut self, target: Vec2) {
        if self.cooldown_beam > 0 {
            return;
        }
        if self.mana < PHASE_BEAM_MANA_COST {
            self.last_event = String::from("Mana kurang (butuh 25)! Tebas musuh pakai Pedang untuk isi Mana.");
            self.render();
            return;
        }
        let (l1, b1) = basis_vec(self.basis_first);
        let (l2, b2) = basis_vec(self.basis_second);
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let rel_screen = target.sub(player_center);
        let rel_math = Vec2::new(rel_screen.x / 16.0, -rel_screen.y / 16.0);

        let Some(c) = basis::coordinates_in_basis(b1, b2, rel_math) else {
            self.last_event =
                String::from("Petir Belok gagal di Mode Rel 1D! Klik Kiri untuk Laser 1D.");
            self.render();
            return;
        };

        self.mana -= PHASE_BEAM_MANA_COST;
        self.cooldown_beam = 18;
        let mid = player_center.add(math_to_screen(b1).scale(c.x * 16.0));
        let dmg = 10 + i32::from(self.sword_level) * 2;
        let mut hits = 0;

        let mut idx = 0;
        while idx < self.enemies.len() {
            let ec = self.enemies[idx].pos.add(Vec2::new(
                self.enemies[idx].size * 0.5,
                self.enemies[idx].size * 0.5,
            ));
            if ec.sub(target).norm() <= 22.0 {
                let dir = ec.sub(player_center).normalize();
                self.damage_enemy_at(idx, dmg, dir, true);
                hits += 1;
                if idx < self.enemies.len() && self.enemies[idx].hp <= 0 {
                    continue;
                }
            }
            idx += 1;
        }

        if self.current_floor == 4 {
            for i in 0..3 {
                if self.orb_hp[i] > 0 {
                    let orb_center = ALTAR_POSITIONS[i].add(Vec2::new(8.0, 8.0));
                    if orb_center.sub(target).norm() <= 22.0 {
                        self.damage_orb(i, dmg);
                        hits += 1;
                    }
                }
            }
        }

        if self.current_floor == 5 {
            if self.regen_crystal_hp > 0
                && REGEN_CRYSTAL_POS.add(Vec2::new(8.0, 8.0)).sub(target).norm() <= 22.0
            {
                self.damage_regen_crystal(dmg + 6);
                hits += 1;
            }
            let warden_center = self.trainer_pos.add(Vec2::new(16.0, 16.0));
            if warden_center.sub(target).norm() <= 24.0 {
                self.damage_boss(dmg, false);
                hits += 1;
            }
        }

        self.beam_fx = Some(BeamFx {
            timer: 16,
            origin: player_center,
            mid,
            end: target,
        });
        self.last_beam_summary = format!(
            "t=({:.1},{:.1}) = {:.2}*{} + {:.2}*{}",
            rel_math.x, rel_math.y, c.x, l1, c.y, l2
        );
        self.last_event = format!("Petir Belok (-25 Mana, {hits} kena).");
        self.render();
    }

    fn spawn_sparks(&mut self, pos: Vec2, color: [u8; 4]) {
        for k in 0..5 {
            let ang = (k as f32) * 1.25 + (self.tick as f32) * 0.2;
            self.hit_sparks.push(HitSpark {
                pos,
                vel: Vec2::new(ang.cos() * 1.8, ang.sin() * 1.8),
                timer: 10,
                color,
            });
        }
    }

    fn damage_enemy_at(&mut self, idx: usize, dmg: i32, push_dir: Vec2, pierce_shield: bool) {
        let kind = self.enemies[idx].kind;
        let blocked = !pierce_shield
            && kind == EnemyKind::ShieldKnight
            && push_dir.dot(self.enemies[idx].dir) < -0.25;
        let actual = if blocked { 2 } else { dmg };
        let e = &mut self.enemies[idx];
        e.hp = (e.hp - actual).max(0);
        e.hit_flash = 8;
        if kind != EnemyKind::MiniBoss1 && kind != EnemyKind::MiniBoss2 {
            e.vel = e.vel.add(push_dir.scale(if blocked { 1.2 } else { 3.2 }));
        }
        let spark_pos = e.pos.add(Vec2::new(e.size * 0.5, e.size * 0.5));
        let dead = e.hp == 0;
        self.spawn_sparks(
            spark_pos,
            if blocked { [145, 205, 255, 255] } else { [255, 225, 110, 255] },
        );
        if blocked {
            self.last_event = String::from("Diblokir Perisai! Dash ke belakang atau pakai Petir Belok / Laser 1D!");
        }
        if dead {
            self.enemies.swap_remove(idx);
            match kind {
                EnemyKind::MiniBoss1 => {
                    self.miniboss_defeated = true;
                    self.shortcut_unlocked = true;
                    self.gold += 70;
                    self.last_event = String::from("Ksatria Eksekutor kalah! +70 Emas & Shortcut 1 terbuka!");
                }
                EnemyKind::MiniBoss2 => {
                    self.miniboss2_defeated = true;
                    self.shortcut_unlocked = true;
                    self.gold += 90;
                    self.last_event = String::from("Penyihir Abisal kalah! +90 Emas & Gerbang Lantai 5 terbuka!");
                }
                _ => {
                    self.gold += 14;
                }
            }
        }
    }

    fn damage_orb(&mut self, idx: usize, dmg: i32) {
        if self.orb_hp[idx] <= 0 {
            return;
        }
        self.orb_hp[idx] = (self.orb_hp[idx] - dmg).max(0);
        self.orb_hit_flash[idx] = 10;
        self.spawn_sparks(ALTAR_POSITIONS[idx].add(Vec2::new(8.0, 8.0)), [255, 110, 125, 255]);
        if self.orb_hp[idx] == 0 {
            self.hacked_orbs_mask |= 1 << idx;
            let mat = boss_transition_matrix(self.hacked_orbs_mask.count_ones(), self.boss_phase);
            let stat = stationary(mat);
            self.last_event = format!(
                "Altar Segel #{} HANCUR! Perisai Iblis {}% & Peluang Lelah {:.0}%.",
                idx + 1,
                self.boss_shield_pct(),
                stat[3] * 100.0
            );
        }
    }

    fn damage_regen_crystal(&mut self, dmg: i32) {
        if self.regen_crystal_hp <= 0 {
            return;
        }
        self.regen_crystal_hp = (self.regen_crystal_hp - dmg).max(0);
        self.crystal_hit_flash = 10;
        self.spawn_sparks(REGEN_CRYSTAL_POS.add(Vec2::new(8.0, 8.0)), [255, 95, 145, 255]);
        if self.regen_crystal_hp == 0 {
            self.last_event = String::from("KRISTAL REGEN HANCUR! Bos tidak lagi memulihkan HP!");
        }
    }

    fn damage_boss(&mut self, base_dmg: i32, armor_pierce: bool) {
        if self.boss_hp <= 0 || self.current_floor != 5 {
            return;
        }
        let mut mult = (100 - i32::from(self.boss_shield_pct())) as f32 / 100.0;
        if armor_pierce {
            mult = (mult + 0.20).min(1.0);
        }
        if self.boss_state == 3 {
            mult *= 1.8;
        }
        let actual = ((base_dmg as f32) * mult).round().max(1.0) as i32;
        self.boss_hp = (self.boss_hp - actual).max(0);
        self.warden_hit_flash = 10;
        self.spawn_sparks(self.trainer_pos.add(Vec2::new(16.0, 16.0)), [255, 195, 95, 255]);

        if self.boss_hp > 0 && self.boss_hp <= (BOSS_MAX_HP * 65 / 100) && self.boss_phase < 2 {
            self.boss_phase = 2;
            self.regen_crystal_hp = REGEN_CRYSTAL_MAX_HP;
            self.summon_boss_minions();
            self.last_event =
                String::from("FASE 2: BLOOD AWAKENING! Hancurkan Kristal Regen & Minion!");
        }
        if self.boss_hp > 0 && self.boss_hp <= (BOSS_MAX_HP * 30 / 100) && self.boss_phase < 3 {
            self.boss_phase = 3;
            self.summon_boss_minions();
            self.last_event =
                String::from("FASE 3: ABYSSAL ENRAGE! Ring Lava menyala di tepi Ruang Takhta!");
        }

        if self.boss_hp == 0 {
            self.game_outcome = 1;
            self.victories += 1;
            self.gold += 200;
            self.enemies.clear();
            self.projectiles.clear();
            self.hazards.clear();
            self.regen_crystal_hp = 0;
            self.last_event = String::from("MENANG! Raja Iblis 3 Fase berhasil ditumbangkan!");
        }
    }

    fn summon_boss_minions(&mut self) {
        if self.enemies.len() >= 3 {
            return;
        }
        self.enemies.push(Enemy {
            kind: EnemyKind::Charger,
            pos: Vec2::new(288.0, 144.0),
            vel: Vec2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
            hp: 36,
            max_hp: 36,
            attack_cd: 40,
            telegraph: 0,
            charge_ticks: 0,
            charge_dir: Vec2::new(0.0, 1.0),
            hit_flash: 0,
            size: 16.0,
        });
        self.enemies.push(Enemy {
            kind: EnemyKind::Ranged,
            pos: Vec2::new(560.0, 144.0),
            vel: Vec2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
            hp: 28,
            max_hp: 28,
            attack_cd: 55,
            telegraph: 0,
            charge_ticks: 0,
            charge_dir: Vec2::new(0.0, 1.0),
            hit_flash: 0,
            size: 16.0,
        });
    }

    fn damage_player(&mut self, dmg: i32) {
        if self.player_invuln > 0 || self.game_outcome != 0 {
            return;
        }
        self.player_hp = (self.player_hp - dmg).max(0);
        self.player_invuln = 46;
        if self.player_hp == 0 {
            self.game_outcome = 2;
            self.projectiles.clear();
            self.hazards.clear();
            self.last_event = String::from("KALAH! Pahlawan gugur.");
        }
    }

    fn refresh_nearby_prompt(&mut self) {
        let pc = self.player_pos.add(Vec2::new(8.0, 8.0));
        self.nearby_prompt.clear();
        for npc in &NPCS {
            if npc.floor == self.current_floor && pc.sub(npc.pos.add(Vec2::new(8.0, 8.0))).norm() <= 30.0 {
                self.nearby_prompt = if npc.is_shop {
                    format!("[E] Toko & Tempa {}", npc.name)
                } else {
                    format!("[E] Bicara: {}", npc.name)
                };
                return;
            }
        }
        if let Some(cf) = campfire_pos(self.current_floor) {
            if pc.sub(cf.add(Vec2::new(8.0, 8.0))).norm() <= 30.0 {
                self.nearby_prompt = String::from("[E] Api Unggun: Pulih Penuh & Simpan");
                return;
            }
        }
        for ch in &CHESTS {
            if ch.floor == self.current_floor
                && (self.opened_chests_mask & (1 << ch.id) == 0)
                && pc.sub(ch.pos.add(Vec2::new(8.0, 8.0))).norm() <= 28.0
            {
                self.nearby_prompt = String::from("[E] Buka Peti Harta");
                return;
            }
        }
        if self.current_floor == 1 {
            for (i, lv) in FLOOR1_LEVER_POSITIONS.iter().enumerate() {
                if (self.floor1_levers & (1 << i) == 0)
                    && pc.sub(lv.add(Vec2::new(8.0, 8.0))).norm() <= 28.0
                {
                    self.nearby_prompt = format!("[E] Tarik Tuas #{} Lantai 1", i + 1);
                    return;
                }
            }
        }
        if self.current_floor == 2
            && !self.floor2_unlocked
            && pc.sub(FLOOR2_LEVER_POS.add(Vec2::new(8.0, 8.0))).norm() <= 28.0
        {
            self.nearby_prompt = String::from("[E] Tarik Tuas Gerbang Lantai 3");
            return;
        }
        for mu in &MURALS {
            if mu.floor == self.current_floor && pc.sub(mu.pos.add(Vec2::new(8.0, 8.0))).norm() <= 30.0 {
                self.nearby_prompt = format!("[E] Baca {}", mu.title);
                return;
            }
        }
        if let Some(st) = stairs_down_pos(self.current_floor) {
            if pc.sub(st.add(Vec2::new(8.0, 8.0))).norm() <= 28.0 {
                self.nearby_prompt = format!("[E] Turun ke Lantai {}", self.current_floor + 1);
                return;
            }
        }
        if let Some(pt) = portal_pos(self.current_floor) {
            if pc.sub(pt.add(Vec2::new(8.0, 8.0))).norm() <= 28.0 {
                self.nearby_prompt = if self.current_floor == 0 {
                    if self.miniboss2_defeated {
                        String::from("[E] Portal Pintas ke Lantai 5 (Bos)")
                    } else {
                        String::from("[E] Portal Pintas ke Lantai 3")
                    }
                } else {
                    String::from("[E] Portal Kembali ke Base Camp")
                };
            }
        }
    }

    pub fn update(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.cooldown_sword > 0 {
            self.cooldown_sword -= 1;
        }
        if self.cooldown_beam > 0 {
            self.cooldown_beam -= 1;
        }
        if self.dash_cd > 0 {
            self.dash_cd -= 1;
        }
        if self.player_invuln > 0 {
            self.player_invuln -= 1;
        }
        if self.warden_hit_flash > 0 {
            self.warden_hit_flash -= 1;
        }
        if self.crystal_hit_flash > 0 {
            self.crystal_hit_flash -= 1;
        }
        for f in &mut self.orb_hit_flash {
            if *f > 0 {
                *f -= 1;
            }
        }
        if let Some(fx) = &mut self.sword_fx {
            if fx.timer <= 1 {
                self.sword_fx = None;
            } else {
                fx.timer -= 1;
            }
        }
        if let Some(fx) = &mut self.rail_fx {
            if fx.timer <= 1 {
                self.rail_fx = None;
            } else {
                fx.timer -= 1;
            }
        }
        if let Some(fx) = &mut self.beam_fx {
            if fx.timer <= 1 {
                self.beam_fx = None;
            } else {
                fx.timer -= 1;
            }
        }
        let mut s_idx = 0;
        while s_idx < self.hit_sparks.len() {
            let sp = &mut self.hit_sparks[s_idx];
            if sp.timer <= 1 {
                self.hit_sparks.swap_remove(s_idx);
            } else {
                sp.pos = sp.pos.add(sp.vel);
                sp.timer -= 1;
                s_idx += 1;
            }
        }

        if self.game_outcome != 0 {
            self.render();
            return;
        }

        self.run_ticks += 1;
        if self.tick % 25 == 0 && self.mana < self.max_mana {
            self.mana += 1;
        }

        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let (_, b1) = basis_vec(self.basis_first);
        let (_, b2) = basis_vec(self.basis_second);
        let collapsed_1d = !basis::spans_plane(b1, b2);

        if self.dash_ticks > 0 {
            self.dash_ticks -= 1;
            self.player_vel = self.dash_dir.scale(5.2);
            if self.dash_ticks % 2 == 0 {
                self.hit_sparks.push(HitSpark {
                    pos: self.player_pos.add(Vec2::new(8.0, 8.0)),
                    vel: Vec2::new(0.0, 0.0),
                    timer: 7,
                    color: [110, 225, 255, 255],
                });
            }
        } else {
            let move_dir = if collapsed_1d {
                let rail = math_to_screen(b1).normalize();
                if rail.norm() < 1e-6 {
                    Vec2::new(0.0, 0.0)
                } else {
                    rail.scale(input.dot(rail))
                }
            } else if self.basis_shift {
                math_to_screen(basis::linear_combination(b1, b2, input.x, -input.y)).normalize()
            } else {
                input.normalize()
            };

            if move_dir.norm() > 0.05 {
                self.player_dir = move_dir.normalize();
                if self.player_dir.x < -0.1 {
                    self.player_facing_left = true;
                } else if self.player_dir.x > 0.1 {
                    self.player_facing_left = false;
                }
            }

            let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
            let ice_lerp = if self.arena_flux == 0 { 0.06 } else { 0.1 };
            if collapsed_1d {
                self.player_vel = move_dir.scale(2.7);
            } else if tile == TILE_ICE {
                if move_dir.norm() > 0.0 {
                    let target = move_dir.scale(1.7);
                    self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(ice_lerp));
                }
            } else {
                self.player_vel = move_dir.scale(1.75);
            }

            if tile == TILE_WIND {
                let wind_x = if self.arena_flux == 1 { -0.90 } else { -0.50 };
                self.player_vel = self.player_vel.add(Vec2::new(wind_x, 0.0));
            }

            if self.current_floor == 2 {
                let to_magnet = FLOOR2_MAGNET_POS.sub(self.player_pos);
                let dist = to_magnet.norm();
                let mag_radius = if self.arena_flux == 2 { 86.0 } else { 54.0 };
                let mag_pull = if self.arena_flux == 2 { 0.90 } else { 0.60 };
                if dist > 4.0 && dist < mag_radius {
                    self.player_vel = self.player_vel.add(to_magnet.normalize().scale(mag_pull));
                }
            }
        }

        self.player_vel = self.player_vel.add(self.bounce_vel);
        self.bounce_vel = self.bounce_vel.scale(0.85);
        if self.bounce_vel.norm() < 0.05 {
            self.bounce_vel = Vec2::new(0.0, 0.0);
        }

        let bumper_mult = if self.arena_flux == 2 { 2.7 } else { 2.2 };
        let mut next = self.player_pos.add(self.player_vel);

        if self.hits_bumper(next.x, self.player_pos.y) {
            let n = Vec2::new(1.0, 0.0);
            let reflected = self.player_vel.sub(self.player_vel.project_onto(n).scale(2.0));
            self.bounce_vel = reflected.scale(bumper_mult);
            next.x = self.player_pos.x;
        } else if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }

        if self.hits_bumper(next.x, next.y) {
            let n = Vec2::new(0.0, 1.0);
            let reflected = self.player_vel.sub(self.player_vel.project_onto(n).scale(2.0));
            self.bounce_vel = reflected.scale(bumper_mult);
            next.y = self.player_pos.y;
        } else if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.player_pos = next;

        // Hazard tiles: Spikes, Lava, and Phase 3 Throne Enrage Lava Ring
        let ptx = ((self.player_pos.x + 8.0).floor() as i32).div_euclid(16).clamp(0, (MAP_COLS - 1) as i32) as usize;
        let pty = ((self.player_pos.y + 8.0).floor() as i32).div_euclid(16).clamp(0, (MAP_ROWS - 1) as i32) as usize;
        let cur_tile = self.map[pty][ptx];
        let enrage_lava = self.current_floor == 5 && self.boss_phase == 3 && is_throne_enrage_lava_tile(ptx, pty);
        if cur_tile == TILE_LAVA || enrage_lava || (cur_tile == TILE_SPIKES && (self.tick % 120) >= 75) {
            self.damage_player(10);
            if self.game_outcome != 0 {
                self.render();
                return;
            }
        }

        if self.current_floor > 0 {
            let flux_period = if self.boss_phase >= 3 { 260 } else { 480 };
            self.flux_cycle_ticks += 1;
            if self.flux_cycle_ticks >= flux_period {
                self.flux_cycle_ticks = 0;
                self.advance_flux();
            }
        }

        self.update_enemies();
        if self.game_outcome != 0 {
            self.render();
            return;
        }

        if self.current_floor == 5 {
            if self.regen_crystal_hp > 0 && self.tick % 30 == 0 && self.boss_hp > 0 {
                self.boss_hp = (self.boss_hp + 2).min(BOSS_MAX_HP);
            }
            let boss_period = match self.boss_phase {
                1 => 195,
                2 => 165,
                _ => 135,
            };
            self.boss_cycle_ticks += 1;
            if self.boss_cycle_ticks >= boss_period {
                self.boss_cycle_ticks = 0;
                let prev = self.boss_state;
                let mat = boss_transition_matrix(
                    self.hacked_orbs_mask.count_ones(),
                    self.boss_phase,
                );
                self.boss_probs = advance(state_one_hot_4(prev), mat);
                let (new_state, next_seed) = sample(self.boss_probs, self.seed);
                self.seed = next_seed;
                self.boss_state = new_state as u8;
                self.cycle_no += 1;
                let stat = stationary(mat);
                self.pending_logs.push(MarkovLogEvent {
                    cycle_no: self.cycle_no,
                    entity: "boss",
                    from_state: prev,
                    to_state: self.boss_state,
                    prob_overheat: stat[3],
                });
                self.boss_attack_ticks = 0;
                self.boss_telegraph_ticks = 0;
                self.boss_charge_ticks = 0;
                self.boss_spiral_waves = 0;
                if self.boss_phase >= 2 && self.enemies.is_empty() {
                    self.enrage_summon_cycles += 1;
                    if self.enrage_summon_cycles >= 2 {
                        self.enrage_summon_cycles = 0;
                        self.summon_boss_minions();
                    }
                }
            }
            self.update_boss();
        } else {
            self.spotted = false;
        }

        self.update_hazards();
        if self.game_outcome != 0 {
            self.render();
            return;
        }
        self.update_projectiles();
        self.refresh_nearby_prompt();
        self.update_camera();
        self.render();
    }

    fn update_enemies(&mut self) {
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        for i in 0..self.enemies.len() {
            if self.enemies[i].hit_flash > 0 {
                self.enemies[i].hit_flash -= 1;
            }
            let size = self.enemies[i].size;
            let ec = self.enemies[i].pos.add(Vec2::new(size * 0.5, size * 0.5));
            let to_p = player_center.sub(ec);
            let dist = to_p.norm();
            let dir = if dist > 1.0 { to_p.normalize() } else { Vec2::new(0.0, 1.0) };
            let kind = self.enemies[i].kind;

            if self.enemies[i].charge_ticks == 0 && self.enemies[i].telegraph == 0 {
                self.enemies[i].dir = dir;
            }

            let move_v = if self.enemies[i].charge_ticks > 0 {
                self.enemies[i].charge_ticks -= 1;
                self.enemies[i].charge_dir.scale(3.4)
            } else if self.enemies[i].telegraph > 0 {
                self.enemies[i].telegraph -= 1;
                if self.enemies[i].telegraph == 0 && kind == EnemyKind::Charger {
                    self.enemies[i].charge_ticks = 22;
                    self.enemies[i].charge_dir = dir;
                }
                Vec2::new(0.0, 0.0)
            } else {
                let speed = match kind {
                    EnemyKind::Melee => if dist < 190.0 { 0.90 } else { 0.0 },
                    EnemyKind::ShieldKnight => if dist < 180.0 { 0.65 } else { 0.0 },
                    EnemyKind::Charger => if dist < 190.0 && dist > 105.0 { 0.70 } else { 0.0 },
                    EnemyKind::Ranged => if dist < 210.0 && dist > 95.0 { 0.45 } else { 0.0 },
                    EnemyKind::MiniBoss1 => if dist < 270.0 { 0.80 } else { 0.0 },
                    EnemyKind::MiniBoss2 => if dist < 270.0 && dist > 110.0 { 0.55 } else { 0.0 },
                };
                dir.scale(speed)
            };

            let total_v = move_v.add(self.enemies[i].vel);
            self.enemies[i].vel = self.enemies[i].vel.scale(0.8);
            let mut next = self.enemies[i].pos.add(total_v);
            if self.hits_wall_size(next.x, self.enemies[i].pos.y, size) {
                next.x = self.enemies[i].pos.x;
                self.enemies[i].charge_ticks = 0;
            }
            if self.hits_wall_size(next.x, next.y, size) {
                next.y = self.enemies[i].pos.y;
                self.enemies[i].charge_ticks = 0;
            }
            self.enemies[i].pos = next;

            let hit_rad = size * 0.45 + 6.0;
            if dist <= hit_rad {
                let dmg = match kind {
                    EnemyKind::MiniBoss1 | EnemyKind::MiniBoss2 => 14,
                    EnemyKind::Charger if self.enemies[i].charge_ticks > 0 => 14,
                    _ => 9,
                };
                self.damage_player(dmg);
                if self.game_outcome != 0 {
                    return;
                }
            }

            if self.enemies[i].attack_cd > 0 {
                self.enemies[i].attack_cd -= 1;
            } else {
                match kind {
                    EnemyKind::Charger if dist < 170.0 && self.enemies[i].charge_ticks == 0 => {
                        self.enemies[i].telegraph = 30;
                        self.enemies[i].charge_dir = dir;
                        self.enemies[i].attack_cd = 120;
                    }
                    EnemyKind::Ranged if dist < 220.0 => {
                        self.enemies[i].attack_cd = 105;
                        self.projectiles.push(Projectile {
                            pos: ec,
                            vel: dir.scale(1.9),
                            ttl: 140,
                            color: [195, 105, 255, 255],
                            dmg: 9,
                            bounces: 0,
                        });
                    }
                    EnemyKind::MiniBoss1 if dist < 260.0 => {
                        self.enemies[i].attack_cd = 100;
                        for off in [-0.30_f32, 0.0, 0.30] {
                            let base_ang = dir.y.atan2(dir.x) + off;
                            self.projectiles.push(Projectile {
                                pos: ec,
                                vel: Vec2::new(base_ang.cos(), base_ang.sin()).scale(2.1),
                                ttl: 160,
                                color: [255, 145, 75, 255],
                                dmg: 12,
                                bounces: 1,
                            });
                        }
                    }
                    EnemyKind::MiniBoss2 if dist < 280.0 => {
                        self.enemies[i].attack_cd = 110;
                        for k in 0..5 {
                            let ang = (self.tick as f32) * 0.04 + (k as f32) * (std::f32::consts::TAU / 5.0);
                            self.projectiles.push(Projectile {
                                pos: ec,
                                vel: Vec2::new(ang.cos(), ang.sin()).scale(1.9),
                                ttl: 170,
                                color: [175, 110, 255, 255],
                                dmg: 11,
                                bounces: 1,
                            });
                        }
                        self.hazards.push(HazardZone {
                            pos: player_center,
                            radius: 22.0,
                            timer: 50,
                            max_timer: 50,
                            dmg: 14,
                        });
                    }
                    _ => {}
                }
            }
        }
    }

    fn update_boss(&mut self) {
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let boss_center = self.trainer_pos.add(Vec2::new(16.0, 16.0));
        let to_player = player_center.sub(boss_center);
        let dist = to_player.norm();
        if self.boss_charge_ticks == 0 && self.boss_telegraph_ticks == 0 && dist > 2.0 {
            self.trainer_dir = to_player.normalize();
        }

        // Only engage once player enters the Throne Room (y < 395)
        if player_center.y > 400.0 {
            let to_home = BOSS_SPAWN.sub(self.trainer_pos);
            if to_home.norm() > 4.0 {
                self.trainer_pos = self.trainer_pos.add(to_home.normalize().scale(0.8));
            }
            return;
        }

        let now_spotted = trainer_can_see(boss_center, self.trainer_dir, player_center, 130.0, 65.0);
        if now_spotted && !self.spotted {
            self.spotted_count += 1;
        }
        self.spotted = now_spotted;

        // Movement by 4-state Markov
        let move_v = if self.boss_charge_ticks > 0 {
            self.boss_charge_ticks -= 1;
            let spd = if self.boss_phase >= 3 { 4.4 } else { 3.8 };
            self.boss_charge_dir.scale(spd)
        } else if self.boss_telegraph_ticks > 0 {
            Vec2::new(0.0, 0.0)
        } else {
            let speed = match self.boss_state {
                0 => 0.90,
                1 => 0.30,
                2 => 0.45,
                _ => 0.25, // Staggered
            };
            self.trainer_dir.scale(speed)
        };

        let mut next = self.trainer_pos.add(move_v);
        if self.hits_wall_size(next.x, self.trainer_pos.y, 32.0) {
            next.x = self.trainer_pos.x;
            self.boss_charge_dir.x = -self.boss_charge_dir.x;
        }
        if self.hits_wall_size(next.x, next.y, 32.0) {
            next.y = self.trainer_pos.y;
            self.boss_charge_dir.y = -self.boss_charge_dir.y;
        }
        self.trainer_pos = next;

        let new_boss_center = self.trainer_pos.add(Vec2::new(16.0, 16.0));
        if player_center.sub(new_boss_center).norm() <= 19.0 {
            let dmg = if self.boss_charge_ticks > 0 { 16 } else { 12 };
            self.damage_player(dmg);
            if self.game_outcome != 0 {
                return;
            }
        }

        // State attacks
        self.boss_attack_ticks += 1;
        match self.boss_state {
            // State 0: CHARGE (Seruduk Abisal)
            0 => {
                if self.boss_attack_ticks == 20 && self.boss_charge_ticks == 0 && self.boss_telegraph_ticks == 0 {
                    self.boss_telegraph_ticks = 34;
                    self.boss_charge_dir = player_center.sub(new_boss_center).normalize();
                }
                if self.boss_telegraph_ticks > 0 {
                    self.boss_telegraph_ticks -= 1;
                    if self.boss_telegraph_ticks == 0 {
                        self.boss_charge_ticks = 28;
                        self.boss_attack_ticks = 0;
                    }
                }
            }
            // State 1: SPIRAL BARRAGE (3 gelombang berputar)
            1 => {
                if self.boss_attack_ticks % 18 == 1 && self.boss_spiral_waves < 4 {
                    let count = if self.boss_phase >= 3 { 8 } else { 6 };
                    let spd = if self.boss_phase >= 3 { 2.2 } else { 1.9 };
                    let phase = (self.boss_spiral_waves as f32) * 0.35 + (self.tick as f32) * 0.02;
                    for k in 0..count {
                        let ang = phase + (k as f32) * (std::f32::consts::TAU / count as f32);
                        self.projectiles.push(Projectile {
                            pos: new_boss_center,
                            vel: Vec2::new(ang.cos(), ang.sin()).scale(spd),
                            ttl: 200,
                            color: [215, 105, 255, 255],
                            dmg: 11,
                            bounces: 2,
                        });
                    }
                    self.boss_spiral_waves += 1;
                }
            }
            // State 2: CURSED NOVA (Ledakan Zona di bawah pemain)
            2 => {
                let interval = if self.boss_phase >= 3 { 36 } else { 46 };
                if self.boss_attack_ticks % interval == 10 {
                    let zones = if self.boss_phase >= 3 { 4 } else { 3 };
                    for k in 0..zones {
                        let offset = if k == 0 {
                            Vec2::new(0.0, 0.0)
                        } else {
                            let ang = (k as f32) * 2.1 + (self.tick as f32) * 0.1;
                            Vec2::new(ang.cos() * 42.0, ang.sin() * 42.0)
                        };
                        let zpos = player_center.add(self.player_vel.scale(14.0)).add(offset);
                        self.hazards.push(HazardZone {
                            pos: Vec2::new(zpos.x.clamp(180.0, 710.0), zpos.y.clamp(70.0, 370.0)),
                            radius: 23.0,
                            timer: 50,
                            max_timer: 50,
                            dmg: 16,
                        });
                    }
                }
            }
            // State 3: STAGGERED (Kelelahan)
            _ => {}
        }
    }

    fn update_hazards(&mut self) {
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let mut i = 0;
        while i < self.hazards.len() {
            if self.hazards[i].timer <= 1 {
                let pos = self.hazards[i].pos;
                let rad = self.hazards[i].radius;
                let dmg = self.hazards[i].dmg;
                self.hazards.swap_remove(i);
                self.spawn_sparks(pos, [255, 110, 65, 255]);
                if player_center.sub(pos).norm() <= rad {
                    self.damage_player(dmg);
                    if self.game_outcome != 0 {
                        break;
                    }
                }
            } else {
                self.hazards[i].timer -= 1;
                i += 1;
            }
        }
    }

    fn update_projectiles(&mut self) {
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let mut i = 0;
        while i < self.projectiles.len() {
            let mut remove = false;
            let mut hit_player = false;
            let mut hit_dmg = 0;
            {
                let p = &mut self.projectiles[i];
                if p.ttl == 0 {
                    remove = true;
                } else {
                    p.ttl -= 1;
                    let nx = p.pos.x + p.vel.x;
                    let ny = p.pos.y + p.vel.y;
                    let tx_x = (nx.floor() as i32).div_euclid(16).clamp(0, (MAP_COLS - 1) as i32) as usize;
                    let ty_cur = (p.pos.y.floor() as i32).div_euclid(16).clamp(0, (MAP_ROWS - 1) as i32) as usize;
                    let tx_cur = (p.pos.x.floor() as i32).div_euclid(16).clamp(0, (MAP_COLS - 1) as i32) as usize;
                    let ty_y = (ny.floor() as i32).div_euclid(16).clamp(0, (MAP_ROWS - 1) as i32) as usize;

                    let tile_x = self.map[ty_cur][tx_x];
                    if tile_x == TILE_BUMPER && p.bounces > 0 {
                        let n = Vec2::new(1.0, 0.0);
                        p.vel = p.vel.sub(p.vel.project_onto(n).scale(2.0));
                        p.bounces -= 1;
                    } else if tile_x == TILE_WALL || tile_x == TILE_BUMPER {
                        remove = true;
                    } else {
                        p.pos.x = nx;
                    }

                    let tile_y = self.map[ty_y][tx_cur];
                    if !remove {
                        if tile_y == TILE_BUMPER && p.bounces > 0 {
                            let n = Vec2::new(0.0, 1.0);
                            p.vel = p.vel.sub(p.vel.project_onto(n).scale(2.0));
                            p.bounces -= 1;
                        } else if tile_y == TILE_WALL || tile_y == TILE_BUMPER {
                            remove = true;
                        } else {
                            p.pos.y = ny;
                        }
                    }

                    if !remove && p.pos.sub(player_center).norm() <= 9.0 {
                        hit_player = true;
                        hit_dmg = p.dmg;
                        remove = true;
                    }
                }
            }
            if hit_player {
                self.damage_player(hit_dmg);
                if self.game_outcome != 0 {
                    break;
                }
            }
            if remove {
                self.projectiles.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn update_camera(&mut self) {
        self.cam_x = (self.player_pos.x + 8.0 - WIDTH as f32 * 0.5)
            .clamp(0.0, WORLD_WIDTH - WIDTH as f32);
        self.cam_y = (self.player_pos.y + 8.0 - HEIGHT as f32 * 0.5)
            .clamp(0.0, WORLD_HEIGHT - HEIGHT as f32);
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, (MAP_COLS - 1) as i32) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, (MAP_ROWS - 1) as i32) as usize;
        self.map[ty][tx]
    }

    fn is_collapsed_1d(&self) -> bool {
        let (_, b1) = basis_vec(self.basis_first);
        let (_, b2) = basis_vec(self.basis_second);
        !basis::spans_plane(b1, b2)
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        match self.tile_at(px, py) {
            TILE_WALL | TILE_BUMPER => true,
            TILE_LASER => !self.is_collapsed_1d(),
            TILE_GATE => {
                (self.current_floor == 1 && self.floor1_levers != 0b11)
                    || (self.current_floor == 2 && !self.floor2_unlocked)
                    || (self.current_floor == 3 && !self.miniboss_defeated)
                    || (self.current_floor == 4 && !self.miniboss2_defeated)
            }
            _ => false,
        }
    }

    fn is_bumper(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == TILE_BUMPER
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        self.hits_wall_size(x, y, 16.0)
    }

    fn hits_wall_size(&self, x: f32, y: f32, size: f32) -> bool {
        let pad = if size >= 24.0 { 4.0 } else { 2.0 };
        let min_x = x + pad;
        let max_x = x + size - pad - 0.1;
        let min_y = y + pad;
        let max_y = y + size - pad - 0.1;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn hits_bumper(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_bumper(min_x, min_y)
            || self.is_bumper(max_x, min_y)
            || self.is_bumper(min_x, max_y)
            || self.is_bumper(max_x, max_y)
    }

    fn draw_pixel(&mut self, px: i32, py: i32, rgba: [u8; 4]) {
        if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
            let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
            self.buffer[idx..idx + 4].copy_from_slice(&rgba);
        }
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                self.draw_pixel(x + dx, y + dy, rgba);
            }
        }
    }

    fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rgba: [u8; 4]) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut x = x0;
        let mut y = y0;
        for _ in 0..1000 {
            self.draw_pixel(x, y, rgba);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    fn draw_circle_outline(&mut self, cx: i32, cy: i32, r: i32, rgba: [u8; 4]) {
        let steps = 28;
        for s in 0..steps {
            let a0 = (s as f32) * (std::f32::consts::TAU / steps as f32);
            let a1 = ((s + 1) as f32) * (std::f32::consts::TAU / steps as f32);
            self.draw_line(
                cx + (a0.cos() * r as f32) as i32,
                cy + (a0.sin() * r as f32) as i32,
                cx + (a1.cos() * r as f32) as i32,
                cy + (a1.sin() * r as f32) as i32,
                rgba,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sprite(
        &mut self,
        x: i32,
        y: i32,
        w: usize,
        h: usize,
        pixels: &[u8],
        flip_x: bool,
        flash_white: bool,
        emerald_altar: bool,
    ) {
        for sy in 0..h {
            for sx in 0..w {
                let src_x = if flip_x { w - 1 - sx } else { sx };
                let idx = (sy * w + src_x) * 4;
                let mut rgba = [pixels[idx], pixels[idx + 1], pixels[idx + 2], pixels[idx + 3]];
                if rgba[3] == 0 {
                    continue;
                }
                if flash_white {
                    rgba = [255, 255, 255, 255];
                } else if emerald_altar && rgba[0] > 160 && rgba[1] < 140 {
                    rgba = [65, 225, 145, 255];
                }
                self.draw_pixel(x + sx as i32, y + sy as i32, rgba);
            }
        }
    }

    fn draw_sword_swing(&mut self, fx: &SwordSwingFx, cx: i32, cy: i32) {
        let ox = fx.origin.x as i32 - cx;
        let oy = fx.origin.y as i32 - cy;
        let progress = 1.0 - (fx.timer as f32 / fx.max_timer as f32);
        let start_a = fx.aim_angle - fx.arc_half;
        let cur_a = start_a + progress * (fx.arc_half * 2.0);
        let blade_col = if fx.det >= 0.0 {
            [185, 240, 255, 255]
        } else {
            [245, 175, 255, 255]
        };
        let trail_col = if fx.det >= 0.0 {
            [75, 195, 245, 255]
        } else {
            [215, 95, 235, 255]
        };

        let steps = 16;
        let trail_start = start_a.max(cur_a - 1.35);
        for s in 0..steps {
            let a0 = trail_start + (cur_a - trail_start) * (s as f32 / steps as f32);
            let a1 = trail_start + (cur_a - trail_start) * ((s + 1) as f32 / steps as f32);
            for r_off in [fx.radius - 4.0, fx.radius - 2.0, fx.radius] {
                let col = if r_off >= fx.radius - 1.0 { [255, 255, 255, 255] } else { trail_col };
                self.draw_line(
                    ox + (a0.cos() * r_off) as i32,
                    oy + (a0.sin() * r_off) as i32,
                    ox + (a1.cos() * r_off) as i32,
                    oy + (a1.sin() * r_off) as i32,
                    col,
                );
            }
        }
        let bx = ox + (cur_a.cos() * (fx.radius + 2.0)) as i32;
        let by = oy + (cur_a.sin() * (fx.radius + 2.0)) as i32;
        let hx = ox + (cur_a.cos() * 7.0) as i32;
        let hy = oy + (cur_a.sin() * 7.0) as i32;
        self.draw_line(hx, hy, bx, by, [255, 255, 255, 255]);
        self.draw_line(hx, hy + 1, bx, by + 1, blade_col);
        self.draw_rect(hx - 1, hy - 1, 3, 3, [235, 190, 75, 255]);
    }

    fn current_torches(&self) -> &'static [(f32, f32)] {
        match self.current_floor {
            0 => &TORCHES_FLOOR0,
            1 => &TORCHES_FLOOR1,
            2 => &TORCHES_FLOOR2,
            3 => &TORCHES_FLOOR3,
            4 => &TORCHES_FLOOR4,
            _ => &TORCHES_FLOOR5,
        }
    }

    fn compute_lightmap(&mut self) {
        let flicker = ((self.tick / 7).wrapping_mul(2654435761) % 7) as f32 - 3.0;
        let hero_cx = self.player_pos.x + 8.0;
        let hero_cy = self.player_pos.y + 8.0;
        let boss_cx = self.trainer_pos.x + 16.0;
        let boss_cy = self.trainer_pos.y + 16.0;

        let (amb_r, amb_g, amb_b) = match self.current_floor {
            0 => (0.78, 0.75, 0.70),
            4 | 5 => (0.46, 0.36, 0.38),
            _ => (0.44, 0.43, 0.49),
        };

        for ly in 0..LIGHT_H {
            let wy = self.cam_y + (ly as f32) * 8.0 + 4.0;
            for lx in 0..LIGHT_W {
                let wx = self.cam_x + (lx as f32) * 8.0 + 4.0;
                let mut lr = amb_r;
                let mut lg = amb_g;
                let mut lb = amb_b;

                let hd = ((wx - hero_cx).powi(2) + (wy - hero_cy).powi(2)).sqrt();
                if hd < 140.0 {
                    let f = (1.0 - hd / 140.0).powf(1.35) * 0.65;
                    lr += f * 1.0;
                    lg += f * 0.90;
                    lb += f * 0.72;
                }

                for &(tx, ty) in self.current_torches() {
                    let dx = wx - tx;
                    let dy = wy - ty;
                    if dx.abs() < 84.0 && dy.abs() < 84.0 {
                        let d = (dx * dx + dy * dy).sqrt();
                        let rad = 80.0 + flicker;
                        if d < rad {
                            let f = (1.0 - d / rad).powf(1.5) * 0.60;
                            lr += f * 1.0;
                            lg += f * 0.62;
                            lb += f * 0.28;
                        }
                    }
                }

                if self.current_floor == 5 {
                    let bd = ((wx - boss_cx).powi(2) + (wy - boss_cy).powi(2)).sqrt();
                    if bd < 85.0 {
                        let f = (1.0 - bd / 85.0) * 0.50;
                        lr += f * 0.92;
                        lg += f * if self.boss_state == 3 { 0.72 } else { 0.20 };
                        lb += f * 0.32;
                    }
                }

                self.lightmap[ly * LIGHT_W + lx] = [lr.min(1.12), lg.min(1.12), lb.min(1.12)];
            }
        }
    }

    fn apply_lightmap(&mut self) {
        for py in 0..HEIGHT {
            let ly = (py / 8).min(LIGHT_H - 1);
            for px in 0..WIDTH {
                let lx = (px / 8).min(LIGHT_W - 1);
                let [lr, lg, lb] = self.lightmap[ly * LIGHT_W + lx];
                let idx = (py * WIDTH + px) * 4;
                self.buffer[idx] = ((self.buffer[idx] as f32) * lr).min(255.0) as u8;
                self.buffer[idx + 1] = ((self.buffer[idx + 1] as f32) * lg).min(255.0) as u8;
                self.buffer[idx + 2] = ((self.buffer[idx + 2] as f32) * lb).min(255.0) as u8;
            }
        }
    }

    fn priority_target_world(&self) -> Vec2 {
        match self.current_floor {
            0 => stairs_down_pos(0).unwrap_or(floor_spawn(0)),
            1 => {
                if self.floor1_levers & 1 == 0 {
                    FLOOR1_LEVER_POSITIONS[0].add(Vec2::new(8.0, 8.0))
                } else if self.floor1_levers & 2 == 0 {
                    FLOOR1_LEVER_POSITIONS[1].add(Vec2::new(8.0, 8.0))
                } else {
                    stairs_down_pos(1).unwrap_or(floor_spawn(1))
                }
            }
            2 => {
                if !self.floor2_unlocked {
                    FLOOR2_LEVER_POS.add(Vec2::new(8.0, 8.0))
                } else {
                    stairs_down_pos(2).unwrap_or(floor_spawn(2))
                }
            }
            3 => {
                if let Some(m) = self.enemies.iter().find(|e| e.kind == EnemyKind::MiniBoss1) {
                    m.pos.add(Vec2::new(12.0, 12.0))
                } else {
                    stairs_down_pos(3).unwrap_or(floor_spawn(3))
                }
            }
            4 => {
                for i in 0..3 {
                    if self.orb_hp[i] > 0 {
                        return ALTAR_POSITIONS[i].add(Vec2::new(8.0, 8.0));
                    }
                }
                if let Some(m) = self.enemies.iter().find(|e| e.kind == EnemyKind::MiniBoss2) {
                    m.pos.add(Vec2::new(12.0, 12.0))
                } else {
                    stairs_down_pos(4).unwrap_or(floor_spawn(4))
                }
            }
            _ => {
                if self.regen_crystal_hp > 0 {
                    REGEN_CRYSTAL_POS.add(Vec2::new(8.0, 8.0))
                } else {
                    self.trainer_pos.add(Vec2::new(16.0, 16.0))
                }
            }
        }
    }

    fn render(&mut self) {
        let cx = self.cam_x.round() as i32;
        let cy = self.cam_y.round() as i32;
        let anim_offset = ((self.tick / 6) % 16) as i32;
        let spikes_up = (self.tick % 120) >= 75;

        let start_tx = (cx.div_euclid(16)).max(0) as usize;
        let end_tx = ((cx + WIDTH as i32) / 16 + 1).min(MAP_COLS as i32) as usize;
        let start_ty = (cy.div_euclid(16)).max(0) as usize;
        let end_ty = ((cy + HEIGHT as i32) / 16 + 1).min(MAP_ROWS as i32) as usize;

        for ty in start_ty..end_ty {
            for tx in start_tx..end_tx {
                let sx = tx as i32 * 16 - cx;
                let sy = ty as i32 * 16 - cy;
                let enrage_lava = self.current_floor == 5
                    && self.boss_phase == 3
                    && is_throne_enrage_lava_tile(tx, ty);
                let tile = if enrage_lava { TILE_LAVA } else { self.map[ty][tx] };
                let hash = (tx.wrapping_mul(73856093) ^ ty.wrapping_mul(19349663)) % 17;

                match tile {
                    TILE_WALL => {
                        let south_open = ty + 1 < MAP_ROWS && self.map[ty + 1][tx] != TILE_WALL;
                        let (top_c, front_c) = if self.current_floor >= 4 {
                            ([52, 36, 40, 255], [34, 24, 28, 255])
                        } else {
                            ([62, 58, 76, 255], [40, 36, 50, 255])
                        };
                        if south_open {
                            self.draw_rect(sx, sy, 16, 10, top_c);
                            self.draw_rect(sx, sy + 10, 16, 6, front_c);
                            self.draw_rect(sx + 1, sy + 11, 6, 4, [28, 24, 34, 255]);
                            self.draw_rect(sx + 9, sy + 11, 6, 4, [28, 24, 34, 255]);
                        } else {
                            self.draw_rect(sx, sy, 16, 16, [24, 22, 30, 255]);
                        }
                    }
                    TILE_ICE => {
                        self.draw_rect(sx, sy, 16, 16, [85, 165, 205, 255]);
                        self.draw_rect(sx + 2, sy + 3, 5, 1, [195, 238, 255, 255]);
                    }
                    TILE_WIND => {
                        self.draw_rect(sx, sy, 16, 16, [32, 62, 112, 255]);
                        let wx1 = sx + ((15 - anim_offset) % 12);
                        self.draw_rect(wx1, sy + 5, 4, 1, [145, 215, 255, 255]);
                    }
                    TILE_BUMPER => {
                        self.draw_rect(sx, sy, 16, 16, [165, 82, 24, 255]);
                        self.draw_rect(sx + 2, sy + 2, 12, 12, [235, 148, 42, 255]);
                    }
                    TILE_LASER => {
                        self.draw_rect(sx, sy, 16, 16, [28, 24, 34, 255]);
                        if !self.is_collapsed_1d() {
                            self.draw_rect(sx + 6, sy, 4, 16, [225, 45, 75, 255]);
                            self.draw_rect(sx + 7, sy, 2, 16, [255, 195, 205, 255]);
                        }
                    }
                    TILE_CARPET => {
                        self.draw_rect(sx, sy, 16, 16, [92, 30, 40, 255]);
                        if hash < 4 {
                            self.draw_rect(sx + 4, sy + 4, 2, 2, [145, 95, 42, 255]);
                        }
                    }
                    TILE_GATE => {
                        let locked = (self.current_floor == 1 && self.floor1_levers != 0b11)
                            || (self.current_floor == 2 && !self.floor2_unlocked)
                            || (self.current_floor == 3 && !self.miniboss_defeated)
                            || (self.current_floor == 4 && !self.miniboss2_defeated);
                        self.draw_rect(sx, sy, 16, 16, [38, 35, 46, 255]);
                        if locked {
                            for bx in [2, 7, 12] {
                                self.draw_rect(sx + bx, sy + 1, 2, 14, [155, 165, 185, 255]);
                            }
                            self.draw_rect(sx, sy + 6, 16, 3, [120, 75, 38, 255]);
                        }
                    }
                    TILE_STAIRS_DOWN => {
                        self.draw_rect(sx, sy, 16, 16, [20, 18, 26, 255]);
                        for step in 0..4 {
                            let c = 95 - step * 18;
                            self.draw_rect(sx + 2, sy + 2 + step * 3, 12, 2, [c as u8, c as u8, (c + 12) as u8, 255]);
                        }
                    }
                    TILE_PORTAL => {
                        self.draw_rect(sx, sy, 16, 16, [36, 34, 46, 255]);
                        let unlocked = self.current_floor != 0 || self.shortcut_unlocked || self.miniboss_defeated || self.miniboss2_defeated;
                        let pcol = if unlocked { [85, 215, 255, 255] } else { [85, 75, 95, 255] };
                        self.draw_rect(sx + 2, sy + 2, 12, 12, pcol);
                        self.draw_rect(sx + 5, sy + 5, 6, 6, [235, 250, 255, 255]);
                    }
                    TILE_SPIKES => {
                        self.draw_rect(sx, sy, 16, 16, [38, 35, 46, 255]);
                        let col = if spikes_up { [215, 225, 240, 255] } else { [65, 62, 76, 255] };
                        for ox in [3, 10] {
                            for oy in [3, 10] {
                                self.draw_rect(sx + ox, sy + oy, 3, if spikes_up { 4 } else { 2 }, col);
                            }
                        }
                    }
                    TILE_LAVA => {
                        let glow = ((self.tick / 10 + tx as u32) % 2) == 0;
                        self.draw_rect(sx, sy, 16, 16, if glow { [220, 72, 24, 255] } else { [190, 52, 18, 255] });
                        self.draw_rect(sx + 3, sy + 4, 5, 2, [255, 185, 60, 255]);
                    }
                    _ => {
                        let base = if self.current_floor >= 4 {
                            if hash < 8 { [44, 34, 38, 255] } else { [38, 30, 34, 255] }
                        } else if hash < 8 {
                            [42, 39, 50, 255]
                        } else {
                            [36, 34, 44, 255]
                        };
                        self.draw_rect(sx, sy, 16, 16, base);
                        self.draw_rect(sx, sy, 16, 1, [28, 26, 36, 255]);
                        self.draw_rect(sx, sy, 1, 16, [28, 26, 36, 255]);
                    }
                }
                if tile != TILE_WALL && ty > 0 && self.map[ty - 1][tx] == TILE_WALL {
                    self.draw_rect(sx, sy, 16, 3, [18, 16, 24, 255]);
                }
            }
        }

        // Torches
        let flame_step = (self.tick / 5) % 2;
        for &(tx, ty) in self.current_torches() {
            let sx = tx as i32 - cx;
            let sy = ty as i32 - cy;
            if sx >= -8 && sx <= WIDTH as i32 + 8 && sy >= -8 && sy <= HEIGHT as i32 + 8 {
                self.draw_rect(sx - 1, sy, 2, 5, [95, 62, 36, 255]);
                self.draw_rect(sx - 2, sy - 3 - flame_step as i32, 4, 4, [245, 135, 45, 255]);
                self.draw_rect(sx - 1, sy - 2 - flame_step as i32, 2, 2, [255, 235, 135, 255]);
            }
        }

        if let Some(cf) = campfire_pos(self.current_floor) {
            let sx = cf.x as i32 - cx;
            let sy = cf.y as i32 - cy;
            self.draw_rect(sx + 2, sy + 10, 12, 4, [95, 58, 34, 255]);
            self.draw_rect(sx + 4, sy + 4 - flame_step as i32, 8, 7, [245, 130, 42, 255]);
            self.draw_rect(sx + 6, sy + 6 - flame_step as i32, 4, 4, [255, 235, 135, 255]);
        }

        // Levers & Magnet
        if self.current_floor == 1 {
            for (i, lv) in FLOOR1_LEVER_POSITIONS.iter().enumerate() {
                let lx = lv.x as i32 - cx;
                let ly = lv.y as i32 - cy;
                self.draw_rect(lx + 4, ly + 10, 8, 4, [88, 92, 108, 255]);
                let hx = if self.floor1_levers & (1 << i) != 0 { lx + 10 } else { lx + 4 };
                self.draw_rect(hx, ly + 4, 2, 7, [235, 190, 75, 255]);
            }
        }
        if self.current_floor == 2 {
            let mx = FLOOR2_MAGNET_POS.x as i32 - cx;
            let my = FLOOR2_MAGNET_POS.y as i32 - cy;
            self.draw_rect(mx + 2, my + 2, 12, 12, [65, 35, 125, 255]);
            self.draw_rect(mx + 4, my + 4, 3, 8, [235, 65, 85, 255]);
            self.draw_rect(mx + 9, my + 4, 3, 8, [75, 145, 245, 255]);

            let lx = FLOOR2_LEVER_POS.x as i32 - cx;
            let ly = FLOOR2_LEVER_POS.y as i32 - cy;
            self.draw_rect(lx + 4, ly + 10, 8, 4, [88, 92, 108, 255]);
            let hx = if self.floor2_unlocked { lx + 10 } else { lx + 4 };
            self.draw_rect(hx, ly + 4, 2, 7, [235, 190, 75, 255]);
        }

        for npc in &NPCS {
            if npc.floor == self.current_floor {
                self.draw_sprite(npc.pos.x as i32 - cx, npc.pos.y as i32 - cy, 16, 16, SMITH_SPRITE, false, false, false);
            }
        }

        for ch in &CHESTS {
            if ch.floor == self.current_floor {
                let sx = ch.pos.x as i32 - cx;
                let sy = ch.pos.y as i32 - cy;
                let opened = self.opened_chests_mask & (1 << ch.id) != 0;
                if opened {
                    self.draw_rect(sx + 2, sy + 6, 12, 8, [88, 56, 32, 255]);
                } else {
                    self.draw_sprite(sx, sy, 16, 16, CHEST_SPRITE, false, false, false);
                    if ch.relic_id.is_some() {
                        let bob = ((self.tick / 12) % 2) as i32;
                        self.draw_sprite(sx + 2, sy - 11 - bob, 12, 12, RELIC_SPRITE, false, false, false);
                    }
                }
            }
        }

        for mu in &MURALS {
            if mu.floor == self.current_floor {
                let sx = mu.pos.x as i32 - cx;
                let sy = mu.pos.y as i32 - cy;
                self.draw_rect(sx + 2, sy + 2, 12, 13, [75, 72, 88, 255]);
                self.draw_rect(sx + 4, sy + 4, 8, 3, [145, 215, 255, 255]);
            }
        }

        if self.current_floor == 4 {
            for (i, pos) in ALTAR_POSITIONS.iter().enumerate() {
                let sx = pos.x as i32 - cx;
                let sy = pos.y as i32 - cy;
                let hacked = self.orb_hp[i] == 0;
                let flash = self.orb_hit_flash[i] > 0;
                self.draw_sprite(sx, sy, 16, 16, ALTAR_SPRITE, false, flash, hacked);
                if !hacked {
                    let bar_w = (self.orb_hp[i] * 14 / 30).clamp(1, 14);
                    self.draw_rect(sx + 1, sy - 4, 14, 2, [16, 14, 22, 255]);
                    self.draw_rect(sx + 1, sy - 4, bar_w, 2, [245, 85, 105, 255]);
                }
            }
        }

        // Enemies & Mini-Bosses
        for i in 0..self.enemies.len() {
            let ex = self.enemies[i].pos.x as i32 - cx;
            let ey = self.enemies[i].pos.y as i32 - cy;
            let flash = self.enemies[i].hit_flash > 0;
            let kind = self.enemies[i].kind;
            let hp = self.enemies[i].hp;
            let max_hp = self.enemies[i].max_hp;
            let size = self.enemies[i].size as i32;
            let flip = self.enemies[i].dir.x < -0.1;
            let tel = self.enemies[i].telegraph;
            let cdir = self.enemies[i].charge_dir;
            if tel > 0 && kind == EnemyKind::Charger {
                self.draw_line(
                    ex + 8,
                    ey + 8,
                    ex + 8 + (cdir.x * 90.0) as i32,
                    ey + 8 + (cdir.y * 90.0) as i32,
                    [255, 75, 85, 255],
                );
            }
            match kind {
                EnemyKind::Melee => self.draw_sprite(ex, ey, 16, 16, GOBLIN_SPRITE, flip, flash, false),
                EnemyKind::Ranged => self.draw_sprite(ex, ey, 16, 16, MAGE_SPRITE, flip, flash, false),
                EnemyKind::Charger => self.draw_sprite(ex, ey, 16, 16, CHARGER_SPRITE, flip, flash, false),
                EnemyKind::ShieldKnight => self.draw_sprite(ex, ey, 16, 16, SHIELD_SPRITE, flip, flash, false),
                EnemyKind::MiniBoss1 => self.draw_sprite(ex, ey, 24, 24, MINIBOSS1_SPRITE, flip, flash, false),
                EnemyKind::MiniBoss2 => self.draw_sprite(ex, ey, 24, 24, MINIBOSS2_SPRITE, flip, flash, false),
            }
            let bar_w = (hp * size / max_hp).clamp(1, size);
            self.draw_rect(ex, ey - 4, size, 2, [16, 14, 22, 255]);
            self.draw_rect(ex, ey - 4, bar_w, 2, [235, 75, 95, 255]);
        }

        // Hero
        if self.player_invuln == 0 || (self.player_invuln / 4) % 2 == 0 {
            let sx = self.player_pos.x as i32 - cx;
            let sy = self.player_pos.y as i32 - cy;
            self.draw_rect(sx + 3, sy + 14, 10, 2, [14, 12, 20, 255]);
            let bob = if self.player_vel.norm() > 0.1 && ((self.tick / 6) % 2) == 0 { -1 } else { 0 };
            self.draw_sprite(sx, sy + bob, 16, 16, HERO_SPRITE, self.player_facing_left, self.dash_ticks > 0, false);
        }

        self.compute_lightmap();
        self.apply_lightmap();

        // Emissive overlays
        let pcx = (self.player_pos.x + 8.0) as i32 - cx;
        let pcy = (self.player_pos.y + 8.0) as i32 - cy;
        let (_, b1) = basis_vec(self.basis_first);
        let (_, b2) = basis_vec(self.basis_second);
        if !basis::spans_plane(b1, b2) {
            let axis = math_to_screen(b1).normalize();
            let a = if axis.norm() < 1e-6 { Vec2::new(1.0, 0.0) } else { axis };
            self.draw_line(
                pcx - (a.x * 280.0) as i32,
                pcy - (a.y * 280.0) as i32,
                pcx + (a.x * 280.0) as i32,
                pcy + (a.y * 280.0) as i32,
                [245, 200, 75, 255],
            );
        } else if self.basis_shift {
            let v1 = math_to_screen(b1).scale(16.0);
            let v2 = math_to_screen(b2).scale(16.0);
            self.draw_line(pcx, pcy, pcx + v1.x as i32, pcy + v1.y as i32, [95, 225, 255, 255]);
            self.draw_line(pcx, pcy, pcx + v2.x as i32, pcy + v2.y as i32, [140, 235, 125, 255]);
        }

        // Cursed Nova Hazard Zones
        for i in 0..self.hazards.len() {
            let hx = self.hazards[i].pos.x as i32 - cx;
            let hy = self.hazards[i].pos.y as i32 - cy;
            let rad = self.hazards[i].radius as i32;
            let frac = 1.0 - (self.hazards[i].timer as f32 / self.hazards[i].max_timer as f32);
            let inner = (rad as f32 * frac) as i32;
            self.draw_circle_outline(hx, hy, rad, [255, 75, 95, 255]);
            if inner > 2 {
                self.draw_circle_outline(hx, hy, inner, [255, 210, 95, 255]);
            }
        }

        if let Some(fx) = self.sword_fx.take() {
            self.draw_sword_swing(&fx, cx, cy);
            self.sword_fx = Some(fx);
        }
        if let Some(fx) = &self.rail_fx {
            let ox = fx.origin.x as i32 - cx;
            let oy = fx.origin.y as i32 - cy;
            let ex = fx.axis_px.x as i32;
            let ey = fx.axis_px.y as i32;
            self.draw_line(ox - ex, oy - ey, ox + ex, oy + ey, [255, 225, 95, 255]);
        }
        if let Some(fx) = &self.beam_fx {
            let ox = fx.origin.x as i32 - cx;
            let oy = fx.origin.y as i32 - cy;
            let mx = fx.mid.x as i32 - cx;
            let my = fx.mid.y as i32 - cy;
            let ex = fx.end.x as i32 - cx;
            let ey = fx.end.y as i32 - cy;
            self.draw_line(ox, oy, mx, my, [110, 220, 255, 255]);
            self.draw_line(mx, my, ex, ey, [255, 200, 95, 255]);
            self.draw_rect(ex - 2, ey - 2, 5, 5, [255, 245, 180, 255]);
        }
        for i in 0..self.hit_sparks.len() {
            let sx = self.hit_sparks[i].pos.x as i32 - cx;
            let sy = self.hit_sparks[i].pos.y as i32 - cy;
            let col = self.hit_sparks[i].color;
            self.draw_rect(sx, sy, 2, 2, col);
        }
        for i in 0..self.projectiles.len() {
            let px = self.projectiles[i].pos.x as i32 - cx;
            let py = self.projectiles[i].pos.y as i32 - cy;
            let color = self.projectiles[i].color;
            self.draw_rect(px - 2, py - 2, 4, 4, color);
            self.draw_rect(px - 1, py - 1, 2, 2, [255, 255, 255, 255]);
        }

        // Floor 5 Boss & Regen Crystal
        if self.current_floor == 5 {
            let bx = self.trainer_pos.x as i32 - cx;
            let by = self.trainer_pos.y as i32 - cy;

            if self.regen_crystal_hp > 0 {
                let rcx = REGEN_CRYSTAL_POS.x as i32 - cx;
                let rcy = REGEN_CRYSTAL_POS.y as i32 - cy;
                self.draw_line(rcx + 8, rcy + 8, bx + 16, by + 16, [255, 75, 130, 255]);
                self.draw_sprite(rcx, rcy, 16, 16, ALTAR_SPRITE, false, self.crystal_hit_flash > 0, false);
                let bw = (self.regen_crystal_hp * 16 / REGEN_CRYSTAL_MAX_HP).clamp(1, 16);
                self.draw_rect(rcx, rcy - 4, 16, 2, [16, 14, 22, 255]);
                self.draw_rect(rcx, rcy - 4, bw, 2, [255, 95, 155, 255]);
            }

            if self.boss_telegraph_ticks > 0 {
                self.draw_line(
                    bx + 16,
                    by + 16,
                    bx + 16 + (self.boss_charge_dir.x * 160.0) as i32,
                    by + 16 + (self.boss_charge_dir.y * 160.0) as i32,
                    [255, 65, 85, 255],
                );
            }

            let flash = self.warden_hit_flash > 0 || (self.boss_state == 3 && (self.tick / 6) % 2 == 0);
            self.draw_sprite(bx, by, 32, 32, BOSS_SPRITE, false, flash, false);
            if self.boss_shield_pct() > 0 && self.boss_state != 3 {
                let scol = [125, 215, 255, 255];
                self.draw_rect(bx - 2, by + 4, 2, 24, scol);
                self.draw_rect(bx + 32, by + 4, 2, 24, scol);
            }
            let bar_w = (self.boss_hp * 32 / BOSS_MAX_HP).clamp(0, 32);
            self.draw_rect(bx, by - 6, 32, 3, [14, 12, 18, 255]);
            if bar_w > 0 {
                self.draw_rect(bx, by - 6, bar_w, 3, [235, 65, 90, 255]);
            }
        }

        // Priority target pointer arrow
        let target = self.priority_target_world();
        let tsx = target.x as i32 - cx;
        let tsy = target.y as i32 - cy;
        if tsx < 12 || tsx > WIDTH as i32 - 12 || tsy < 12 || tsy > HEIGHT as i32 - 12 {
            let ax = tsx.clamp(12, WIDTH as i32 - 12);
            let ay = tsy.clamp(12, HEIGHT as i32 - 12);
            let arrow_col = if (self.tick / 10) % 2 == 0 {
                [255, 220, 90, 255]
            } else {
                [255, 140, 75, 255]
            };
            self.draw_rect(ax - 3, ay - 3, 6, 6, arrow_col);
            self.draw_rect(ax - 1, ay - 1, 2, 2, [255, 255, 255, 255]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_test_engine(floor: u8) -> GameEngine {
        let sp = floor_spawn(floor);
        GameEngine::new(
            sp.x, sp.y, 0, 0, 0, 1, 42, 0, 0, 0, floor, 120, 1, 1, 1, 1, 1, false, 0, 0, false,
            false, false,
        )
    }

    #[test]
    fn boss_4x4_matrices_are_column_stochastic_and_shift_with_seals() {
        for phase in 1..=3 {
            for seals in 0..=3 {
                let m = boss_transition_matrix(seals, phase);
                for col in 0..4 {
                    let s = m[0][col] + m[1][col] + m[2][col] + m[3][col];
                    assert!((s - 1.0).abs() < 1e-12, "phase={phase} seals={seals} col={col} sum={s}");
                }
            }
        }
        let s0 = stationary(boss_transition_matrix(0, 1));
        let s3 = stationary(boss_transition_matrix(3, 1));
        assert!(s0[3] < 0.10);
        assert!(s3[3] > 0.55);
    }

    #[test]
    fn shield_knight_blocks_front_sword_but_takes_backstab_and_phase_beam() {
        let mut engine = new_test_engine(2);
        let sk_idx = engine.enemies.iter().position(|e| e.kind == EnemyKind::ShieldKnight).unwrap();
        let sk_pos = engine.enemies[sk_idx].pos;
        engine.enemies[sk_idx].dir = Vec2::new(-1.0, 0.0); // menghadap kiri
        // Serang dari depan (kiri)
        engine.player_pos = sk_pos.sub(Vec2::new(18.0, 0.0));
        engine.player_dir = Vec2::new(1.0, 0.0);
        let hp0 = engine.enemies[sk_idx].hp;
        engine.trigger_sword_dir();
        assert_eq!(hp0 - engine.enemies[sk_idx].hp, 2); // diblokir!

        // Serang dari belakang (kanan)
        engine.cooldown_sword = 0;
        engine.player_pos = sk_pos.add(Vec2::new(18.0, 0.0));
        engine.player_dir = Vec2::new(-1.0, 0.0);
        let hp1 = engine.enemies[sk_idx].hp;
        engine.trigger_sword_dir();
        assert!(hp1 - engine.enemies[sk_idx].hp >= 10);
    }

    #[test]
    fn mana_spent_on_beam_and_refilled_by_sword_hits() {
        let mut engine = new_test_engine(1);
        let m0 = engine.mana;
        engine.trigger_phase_beam_auto();
        assert_eq!(engine.mana, m0 - PHASE_BEAM_MANA_COST);

        let target = engine.enemies[0].pos;
        engine.player_pos = target.sub(Vec2::new(18.0, 0.0));
        engine.player_dir = Vec2::new(1.0, 0.0);
        engine.trigger_sword_dir();
        assert!(engine.mana > m0 - PHASE_BEAM_MANA_COST);
    }

    #[test]
    fn dash_grants_invulnerability_frames() {
        let mut engine = new_test_engine(1);
        assert!(engine.trigger_dash());
        assert!(engine.player_invuln >= 14);
        assert!(engine.dash_cd > 0);
    }

    #[test]
    fn boss_phase2_spawns_regen_crystal_and_phase3_enrages_arena() {
        let mut engine = new_test_engine(5);
        engine.hacked_orbs_mask = 0b111;
        engine.boss_hp = (BOSS_MAX_HP * 65 / 100) + 2;
        engine.player_pos = BOSS_SPAWN.sub(Vec2::new(22.0, 0.0));
        engine.player_dir = Vec2::new(1.0, 0.0);
        engine.trigger_sword_dir();
        assert_eq!(engine.boss_phase, 2);
        assert_eq!(engine.regen_crystal_hp, REGEN_CRYSTAL_MAX_HP);
        assert_eq!(engine.enemies.len(), 2);

        engine.cooldown_sword = 0;
        engine.regen_crystal_hp = 0;
        engine.boss_hp = (BOSS_MAX_HP * 30 / 100) + 2;
        engine.trigger_sword_dir();
        assert_eq!(engine.boss_phase, 3);
    }

    #[test]
    fn projectile_lethal_hit_sets_defeated_without_panicking() {
        let mut engine = new_test_engine(1);
        engine.player_hp = 5;
        engine.projectiles.push(Projectile {
            pos: engine.player_pos.add(Vec2::new(8.0, 8.0)),
            vel: Vec2::new(0.0, 0.0),
            ttl: 30,
            color: [255, 85, 105, 255],
            dmg: 10,
            bounces: 0,
        });
        engine.update();
        assert_eq!(engine.game_outcome(), 2);
        assert_eq!(engine.player_hp, 0);
    }
}
