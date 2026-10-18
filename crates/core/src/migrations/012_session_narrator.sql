-- Migration 12: the narrator a session's messages speak with (`narrate`): a JSON `Narrator`
-- {provider, voice, language}; NULL: the one of the settings (`[narration]`).
ALTER TABLE sessions ADD COLUMN narrator_json TEXT;
