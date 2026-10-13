-- Migration 1: the first schema. Times are unix milliseconds; enum columns hold the names
-- from craftcrew-proto (`vectorcraft`, `waiting_approval`, ...); *_json columns hold JSON.

-- Official ArtCraft apps found on this Mac.
CREATE TABLE apps (
    name         TEXT PRIMARY KEY,
    path         TEXT NOT NULL,
    version      TEXT,
    cli_version  TEXT,
    control_port INTEGER,
    last_seen    INTEGER NOT NULL
);

-- What each app version can do: `engine.commands` and the official MCP's `tools/list`.
CREATE TABLE capabilities (
    app           TEXT NOT NULL,
    version       TEXT NOT NULL,
    commands_json TEXT NOT NULL,
    tools_json    TEXT,
    fetched_at    INTEGER NOT NULL,
    PRIMARY KEY (app, version)
);

CREATE TABLE tasks (
    id                TEXT PRIMARY KEY,
    batch_id          TEXT,
    kind              TEXT NOT NULL CHECK (kind IN ('agent', 'app_command', 'transfer', 'recipe_step')),
    mode              TEXT,
    apps_json         TEXT NOT NULL,
    agent             TEXT,
    permission        TEXT NOT NULL,
    permission_source TEXT,
    prompt            TEXT NOT NULL,
    state             TEXT NOT NULL,
    session_id        TEXT,
    workdir           TEXT,
    parent_task_id    TEXT REFERENCES tasks (id) ON DELETE SET NULL,
    created_at        INTEGER NOT NULL,
    started_at        INTEGER,
    finished_at       INTEGER,
    final_text        TEXT,
    error             TEXT,
    usage_json        TEXT
);
CREATE INDEX tasks_by_created ON tasks (created_at);
CREATE INDEX tasks_by_state ON tasks (state);
CREATE INDEX tasks_by_batch ON tasks (batch_id);
CREATE INDEX tasks_by_parent ON tasks (parent_task_id);

-- Everything an agent reported, in order.
CREATE TABLE events (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id      TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    ts           INTEGER NOT NULL,
    type         TEXT NOT NULL,
    payload_json TEXT NOT NULL
);
CREATE INDEX events_by_task ON events (task_id, id);

-- Risky actions waiting for (or given) the user's decision; `decision` is NULL while waiting.
CREATE TABLE approvals (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id     TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    app         TEXT NOT NULL,
    action      TEXT NOT NULL,
    params_json TEXT NOT NULL,
    reason      TEXT,
    decision    TEXT,
    created_at  INTEGER NOT NULL,
    decided_at  INTEGER
);
CREATE INDEX approvals_by_task ON approvals (task_id);
CREATE INDEX approvals_pending ON approvals (id) WHERE decision IS NULL;

-- Append-only record of what matters (dangerous runs, installs, approvals). `task_id` has no
-- foreign key: the record outlives the task.
CREATE TABLE audit (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    ts           INTEGER NOT NULL,
    action       TEXT NOT NULL,
    task_id      TEXT,
    details_json TEXT NOT NULL
);
CREATE INDEX audit_by_action ON audit (action, id);
CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit
BEGIN
    SELECT RAISE(ABORT, 'audit se ne menja, samo dopisuje');
END;
CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit
BEGIN
    SELECT RAISE(ABORT, 'audit se ne briše');
END;

-- Installs, updates and rollbacks of official app releases.
CREATE TABLE updates (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    app          TEXT NOT NULL,
    from_version TEXT,
    to_version   TEXT NOT NULL,
    ts           INTEGER NOT NULL,
    result       TEXT NOT NULL,
    details_json TEXT NOT NULL
);
CREATE INDEX updates_by_app ON updates (app, id);
