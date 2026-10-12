---
description: Adopt an existing plan document into the stepnotch structure
---

Adopt an existing plan document (its path is given below) into this stepnotch project.

1. Read the plan file in full.
2. Translate it into the stepnotch structure, following `.stepnotch/CLAUDE.md` exactly:
   - Break it into **features → units**. Keep each unit small in SCOPE and independently
     reviewable — but never thin in description.
   - Write `.stepnotch/features/NN-slug/feature.md` (`status: pending`) per feature.
   - Write `units/NN-slug/unit.md` per unit (`status: pending`, `current_iteration: 0`,
     `unit_base: null`, `git_base: null`) with a concrete `acceptance` checklist.
   - **TRANSFER the plan's detail into the unit bodies.** The plan document is NOT shown
     to the agent that later executes a unit — the unit body is the only carrier. Every
     requirement, constraint, decision, name, path and example the plan gives for a piece
     of work must end up in the body of the unit that covers it, not summarized away.
   - Write each unit body as a complete, self-contained brief with the sections
     `## Context`, `## What to do`, `## Details`, `## Out of scope` (see the unit.md
     section of `.stepnotch/CLAUDE.md`). A one-or-two-sentence body is a planning failure.
   - Preserve the intent and ordering of the source plan. Do NOT invent scope beyond it.
   - If features already exist, ADD using the next free `NN` — never overwrite or renumber.
3. Self-check: re-read EVERY unit body you just wrote — all four sections present and
   filled, every relevant detail from the plan document carried over, nothing left as
   "see the plan". Rewrite any body that fails the check.
4. Update `.stepnotch/plan.md` counters (`total_features`, `total_units`,
   `completed_units: 0`, `updated_at`).
5. Set `.stepnotch/project.md` `status` to `in_progress` and **STOP** — do not implement
   anything yet. The human will review the plan in the viewer and trigger the first unit.

Plan document to adopt:
$ARGUMENTS
