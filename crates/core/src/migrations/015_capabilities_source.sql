-- Migration 15: where a stored command list came from. `app`: `engine.commands` of the app
-- running with its channel (complete); `cli`: read headless from the release's `<app>-cli` right
-- after installing (without the commands only the window has), replaced by the app's own list
-- at the first connection.
ALTER TABLE capabilities ADD COLUMN source TEXT NOT NULL DEFAULT 'app';
