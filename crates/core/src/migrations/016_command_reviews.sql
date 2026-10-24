-- Migration 16: what each version brought, and the user's reviews of new commands.
-- `diff_json`: `CommandsSummary` against the previous version (ids only), written when the
-- version's list is stored; NULL before.
ALTER TABLE capabilities ADD COLUMN diff_json TEXT;
-- The user's verdict on a command, for every version of the app from then on.
CREATE TABLE command_reviews (
    app TEXT NOT NULL,
    command TEXT NOT NULL,
    verdict TEXT NOT NULL CHECK (verdict IN ('edit', 'risky')),
    reviewed_at INTEGER NOT NULL,
    PRIMARY KEY (app, command)
);
