-- Migration 18: Auto-accept and Auto-next for work in phases. `auto_approved`: CraftCrew approved
-- the phase by itself (Auto-accept), so the user still has it to review. `stopped_reason`: why an
-- automatic run stopped and waits for the user (a phase failed, asked, changed a locked file, or
-- did not report).
ALTER TABLE phases ADD COLUMN auto_approved INTEGER NOT NULL DEFAULT 0;
ALTER TABLE projects ADD COLUMN stopped_reason TEXT;
