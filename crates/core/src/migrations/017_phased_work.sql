-- Migration 17: work in phases ("Plan first"). A session's message with `plan_first` makes a
-- project: the agent writes a plan (`task_id`: the task of its latest version) without working in
-- the apps, the user approves, improves or declines it, then each phase runs as a message of its
-- own and waits for the user's decision. `plan_json`: the plan once it was valid
-- (`craftcrew_proto::phases::Plan`); `brief_json`: what the phases need of the message (its apps,
-- permission mode, model, folders); `plan_tries`: answers of the plan's current version that were
-- not valid (the second fails the project, with `error`).
CREATE TABLE projects (
    id           TEXT PRIMARY KEY,
    session_id   TEXT NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    task_id      TEXT,
    state        TEXT NOT NULL CHECK (state IN ('planning', 'plan_review', 'running', 'phase_review', 'done', 'declined', 'cancelled', 'failed')),
    auto_accept  INTEGER NOT NULL DEFAULT 0,
    auto_next    INTEGER NOT NULL DEFAULT 0,
    plan_json    TEXT,
    plan_version INTEGER NOT NULL DEFAULT 1,
    plan_tries   INTEGER NOT NULL DEFAULT 0,
    brief_json   TEXT,
    error        TEXT,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL
);
CREATE INDEX projects_session ON projects (session_id, created_at);

-- One row per phase of the plan, `n` from 1 in the plan's order. `iteration`: how many times it
-- ran (0: not yet); `task_id`: its latest run's task; `report_json`: that run's report
-- (`craftcrew_proto::phases::PhaseReport`); `locked_json`: once approved, the SHA-256 of every
-- file of that run, by its path relative to the session's folder.
CREATE TABLE phases (
    project_id  TEXT NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    n           INTEGER NOT NULL,
    phase_id    TEXT NOT NULL,
    state       TEXT NOT NULL CHECK (state IN ('pending', 'running', 'review', 'approved', 'declined', 'failed', 'stale')),
    iteration   INTEGER NOT NULL DEFAULT 0,
    task_id     TEXT,
    report_json TEXT,
    locked_json TEXT,
    updated_at  INTEGER NOT NULL,
    PRIMARY KEY (project_id, n)
);
CREATE INDEX phases_task ON phases (task_id);
