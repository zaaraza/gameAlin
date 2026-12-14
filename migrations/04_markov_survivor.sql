ALTER TABLE player_saves ADD COLUMN arena_flux INTEGER NOT NULL DEFAULT 0;
ALTER TABLE player_saves ADD COLUMN boss_state INTEGER NOT NULL DEFAULT 0;
ALTER TABLE player_saves ADD COLUMN victories INTEGER NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS markov_logs (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    run_id TEXT NOT NULL CHECK (length(run_id) > 0),
    cycle_no INTEGER NOT NULL CHECK (cycle_no > 0),
    entity TEXT NOT NULL CHECK (entity IN ('boss', 'flux')),
    from_state INTEGER NOT NULL CHECK (from_state BETWEEN 0 AND 2),
    to_state INTEGER NOT NULL CHECK (to_state BETWEEN 0 AND 2),
    prob_overheat REAL NOT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (user_id, run_id, cycle_no, entity)
);

CREATE INDEX IF NOT EXISTS markov_logs_user_order ON markov_logs (user_id, id);
