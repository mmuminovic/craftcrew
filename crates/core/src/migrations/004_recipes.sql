-- Migration 4: recipe runs and their steps. A run keeps the recipe it ran (its TOML) and the
-- variables, so `recipes.resume` runs the same thing again; a step keeps its tasks, its output and
-- files (what later steps' templates read).
CREATE TABLE recipe_runs (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    source      TEXT NOT NULL,
    path        TEXT,
    vars_json   TEXT NOT NULL,
    permission  TEXT,
    state       TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    started_at  INTEGER,
    finished_at INTEGER,
    error       TEXT
);
CREATE INDEX recipe_runs_by_created ON recipe_runs (created_at);

CREATE TABLE recipe_steps (
    run_id        TEXT NOT NULL REFERENCES recipe_runs (id) ON DELETE CASCADE,
    step_id       TEXT NOT NULL,
    position      INTEGER NOT NULL,
    kind          TEXT NOT NULL,
    state         TEXT NOT NULL,
    apps_json     TEXT NOT NULL DEFAULT '[]',
    tasks_json    TEXT NOT NULL DEFAULT '[]',
    output        TEXT,
    files_json    TEXT NOT NULL DEFAULT '[]',
    error         TEXT,
    started_at    INTEGER,
    finished_at   INTEGER,
    PRIMARY KEY (run_id, step_id)
);
