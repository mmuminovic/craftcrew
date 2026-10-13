-- Migration 6: folders with the material a task works from (`craftcrew run --folder`, the prompt
-- bar's folders). The agent reads them; the apps open files from them; results go to the task
-- folder. A JSON list of absolute paths.
ALTER TABLE tasks ADD COLUMN folders_json TEXT NOT NULL DEFAULT '[]';
