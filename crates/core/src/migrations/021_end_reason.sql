-- Migration 21: why a task's last run ended when it did not simply finish (`out_of_turns`,
-- `limit`, `interrupted`, `cancelled`, `error`, `timed_out`; NULL: it ended well, or has not run),
-- and how many times CraftCrew sent it back to go on by itself since the user last started it
-- (a part of a session's message that ran out of turns: `sessions.auto_continue`).
ALTER TABLE tasks ADD COLUMN end_reason TEXT;
ALTER TABLE tasks ADD COLUMN auto_continued INTEGER NOT NULL DEFAULT 0;
