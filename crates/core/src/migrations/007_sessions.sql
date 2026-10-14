-- Migration 7: sessions. A session is a conversation in one folder (`~/CraftCrew/sessions/<id>/`):
-- each message is an agent task in that folder, and the next message resumes the agent's own
-- session, so it knows what was said and done before. Deleting a session keeps its tasks and files.
CREATE TABLE sessions (
    id         TEXT PRIMARY KEY,
    title      TEXT NOT NULL,
    workdir    TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

ALTER TABLE tasks ADD COLUMN crew_session_id TEXT REFERENCES sessions (id) ON DELETE SET NULL;
CREATE INDEX tasks_crew_session ON tasks (crew_session_id, created_at);
