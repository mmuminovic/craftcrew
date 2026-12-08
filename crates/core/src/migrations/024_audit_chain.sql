-- Migration 24: the audit shows when it was tampered with. Every new row carries the hash of
-- the row before it (`prev_hash`) and its own (`hash`, of that and its content), and
-- `audit_head` says where the audit ends; `craftcrew audit --verify` follows the chain
-- (`repo::verify_audit`). Rows from before this have neither: they are read as before, and the
-- first new row's `prev_hash` covers all of them. The triggers say in English why a change is
-- refused.
DROP TRIGGER audit_no_update;
DROP TRIGGER audit_no_delete;
ALTER TABLE audit ADD COLUMN prev_hash TEXT;
ALTER TABLE audit ADD COLUMN hash TEXT;
CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit
BEGIN
    SELECT RAISE(ABORT, 'the audit is append-only: a row cannot be changed');
END;
CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit
BEGIN
    SELECT RAISE(ABORT, 'the audit is append-only: a row cannot be deleted');
END;

-- The newest row and its hash: without it, removing the last rows would leave a chain that
-- still holds. One row, written with every audit row.
CREATE TABLE audit_head (
    one     INTEGER PRIMARY KEY CHECK (one = 1),
    last_id INTEGER NOT NULL,
    hash    TEXT NOT NULL
);
