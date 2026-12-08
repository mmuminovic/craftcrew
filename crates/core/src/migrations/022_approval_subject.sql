-- Migration 22: an approval is about an app or about a hub tool that works without one
-- (`media_run`, `narrate`, `fetch_file`, …). `app` may now be NULL and `tool` names the hub
-- tool; exactly one of the two is set. SQLite cannot drop NOT NULL from a column, so the table
-- is made anew and the rows copied; the request numbers are kept, also the last one given.
CREATE TABLE approvals_new (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id     TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    app         TEXT,
    tool        TEXT,
    action      TEXT NOT NULL,
    params_json TEXT NOT NULL,
    reason      TEXT,
    decision    TEXT,
    created_at  INTEGER NOT NULL,
    decided_at  INTEGER,
    CHECK ((app IS NULL) <> (tool IS NULL))
);
INSERT INTO approvals_new (id, task_id, app, action, params_json, reason, decision, created_at, decided_at)
    SELECT id, task_id, app, action, params_json, reason, decision, created_at, decided_at FROM approvals;
-- A number is never given twice, also when the newest requests were deleted with their task.
UPDATE sqlite_sequence SET seq = MAX(seq, COALESCE((SELECT seq FROM sqlite_sequence WHERE name = 'approvals'), 0))
    WHERE name = 'approvals_new';
INSERT INTO sqlite_sequence (name, seq)
    SELECT 'approvals_new', seq FROM sqlite_sequence
    WHERE name = 'approvals' AND NOT EXISTS (SELECT 1 FROM sqlite_sequence WHERE name = 'approvals_new');
DROP TABLE approvals;
ALTER TABLE approvals_new RENAME TO approvals;
CREATE INDEX approvals_by_task ON approvals (task_id);
CREATE INDEX approvals_pending ON approvals (id) WHERE decision IS NULL;
