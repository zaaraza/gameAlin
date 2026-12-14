ALTER TABLE player_saves ADD COLUMN mana_level INTEGER NOT NULL DEFAULT 1;
ALTER TABLE player_saves ADD COLUMN dash_level INTEGER NOT NULL DEFAULT 1;
ALTER TABLE player_saves ADD COLUMN miniboss2_defeated INTEGER NOT NULL DEFAULT 0;
ALTER TABLE player_saves ADD COLUMN floor1_levers INTEGER NOT NULL DEFAULT 0;
ALTER TABLE player_saves ADD COLUMN floor2_unlocked INTEGER NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS markov_logs_new (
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

INSERT OR IGNORE INTO markov_logs_new (id, user_id, run_id, cycle_no, entity, from_state, to_state, prob_overheat, created_at)
SELECT id, user_id, run_id, cycle_no, entity, from_state, to_state, prob_overheat, created_at FROM markov_logs;

DROP TABLE markov_logs;
ALTER TABLE markov_logs_new RENAME TO markov_logs;
CREATE INDEX IF NOT EXISTS markov_logs_user_order ON markov_logs (user_id, id);
