-- Migration 2: the latest official release of each app as last checked, so checks can be cached
-- (`updates.check_every_hours`; GitHub allows 60 requests an hour without signing in) and a failed
-- check still shows the last release known.
CREATE TABLE releases (
    app          TEXT PRIMARY KEY,
    -- The URL the release was read from (`updates.release_url` for the app).
    source       TEXT NOT NULL,
    -- `craftcrew_proto::ipc::Release`; NULL until a check succeeds.
    release_json TEXT,
    -- The last successful check.
    checked_at   INTEGER,
    -- The last check, successful or not.
    attempted_at INTEGER NOT NULL,
    -- Why the last check failed; NULL when it succeeded.
    error        TEXT
);
