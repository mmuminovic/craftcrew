-- Migration 8: the skills a session's agent gets (a JSON list of names); NULL: the default ones
-- (every skill but `[skills] disabled`).
ALTER TABLE sessions ADD COLUMN skills_json TEXT;
