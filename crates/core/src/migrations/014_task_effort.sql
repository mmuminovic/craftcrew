-- Migration 14: the effort an agent task asked for (`--effort`), beside its model. NULL:
-- `[agents.<agent>] effort`, then the CLI's own.
ALTER TABLE tasks ADD COLUMN effort TEXT;
