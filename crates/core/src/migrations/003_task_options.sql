-- Migration 3: what an agent task asked for besides the prompt, so a queued task keeps it across
-- a daemon restart. NULL: the CLI's own model, the config's `max_turns`.
ALTER TABLE tasks ADD COLUMN model TEXT;
ALTER TABLE tasks ADD COLUMN max_turns INTEGER;
