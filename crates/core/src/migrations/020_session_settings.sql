-- Migration 20: what a session's messages are sent with until a message changes it
-- (`sessions.send`): a JSON `SessionSettings` {agent, model, effort, permission, apps, template,
-- talk, plan_first, auto_accept, auto_next}; NULL: nothing chosen yet.
ALTER TABLE sessions ADD COLUMN settings_json TEXT;
