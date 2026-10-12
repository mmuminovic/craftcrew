---
description: Add new features / units to an existing stepnotch project
---

Add NEW work to this EXISTING stepnotch project. Do NOT re-plan, rename, reorder, or
edit any existing feature or unit.

Read `.stepnotch/CLAUDE.md` and the existing `.stepnotch/features/**` first so you use
the next free 2-digit `NN` order numbers and keep the layout consistent.

Then, following the schemas in `.stepnotch/CLAUDE.md` exactly:

- To add a **new feature**: create `.stepnotch/features/NN-slug/feature.md`
  (`status: pending`, `order` matching `NN`) and one or more units beneath it.
- To add **units to an existing feature**: create new `units/NN-slug/unit.md` folders
  using the next free `NN` in that feature.
- Every new `unit.md`: `status: pending`, `current_iteration: 0`, `unit_base: null`,
  `git_base: null`, with a concrete `acceptance` checklist.
- The body of every new unit must be a **complete, self-contained brief** with the
  sections `## Context`, `## What to do`, `## Details`, `## Out of scope` (see the
  unit.md section of `.stepnotch/CLAUDE.md`). The executing agent sees ONLY the unit
  body and acceptance list — put every relevant detail in there; a one-or-two-sentence
  body is a planning failure.
- Keep every existing `id` stable; give each new feature/unit a fresh stable id.

Before finishing, self-check: re-read every unit body you just wrote — all four
sections present and filled, no relevant detail missing. Rewrite any body that fails.

Finally, update `.stepnotch/plan.md` counters (`total_features`, `total_units`,
`updated_at`) to the new totals and **STOP** — do not implement anything. The human will
review the additions in the viewer and run the new units.

What to add:
$ARGUMENTS
