-- Migration 9: why a message of a session started a fresh agent conversation instead of resuming
-- the one before: NULL (it resumed, or had nothing to resume), `context` (the last one's context
-- had grown past `sessions.fresh_after_tokens`) or `user` (the user asked for it).
ALTER TABLE tasks ADD COLUMN fresh_reason TEXT;
