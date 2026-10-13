-- Migration 5: a task that works in headless sessions of the official CLIs (`<app>-cli mcp`),
-- without the apps' windows, on copies in its own folder (`craftcrew run --agent both`, recipes).
ALTER TABLE tasks ADD COLUMN headless INTEGER NOT NULL DEFAULT 0;
