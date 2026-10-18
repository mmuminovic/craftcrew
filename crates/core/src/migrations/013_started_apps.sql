-- Migration 13: the app processes CraftCrew started itself (not the user, not ones it only attached
-- to), so it can quit just those (`apps.stop_started`). A row is good only while that pid still
-- runs the app's executable; stale rows are dropped when read.
CREATE TABLE started_apps (
    app        TEXT PRIMARY KEY,
    pid        INTEGER NOT NULL,
    port       INTEGER,
    started_at INTEGER NOT NULL
);
