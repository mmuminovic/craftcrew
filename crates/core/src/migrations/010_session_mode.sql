-- Migration 10: how a session's messages are given to agents: `single` (one agent for every app,
-- as before) or `per_app` (an agent per app, each with its own conversation; the journal `crew.md`
-- is what they share).
ALTER TABLE sessions ADD COLUMN mode TEXT NOT NULL DEFAULT 'single';
