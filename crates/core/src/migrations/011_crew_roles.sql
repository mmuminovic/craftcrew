-- Migration 11: a message of a session with an agent per app that names several apps (or none) is
-- done by a crew: the coordinator plans it (`coordinator`), the apps' agents do its steps
-- (`step`, `crew_step` = the step's id in the plan) and the coordinator answers (`merge`). All the
-- tasks of the message share `batch_id` = the coordinator's task id. `crew_json` (on the
-- coordinator): what the steps need of the message — the apps it may use, its permission mode
-- and model.
ALTER TABLE tasks ADD COLUMN crew_role TEXT;
ALTER TABLE tasks ADD COLUMN crew_step TEXT;
ALTER TABLE tasks ADD COLUMN crew_json TEXT;
