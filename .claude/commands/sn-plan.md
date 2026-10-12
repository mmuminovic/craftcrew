---
description: Turn the project description into a stepnotch plan (features → units)
---

Read `.stepnotch/CLAUDE.md` and `.stepnotch/project.md`, then plan this project by
breaking it into **features → units**.

Write, following the schemas in `.stepnotch/CLAUDE.md` exactly:

- `.stepnotch/plan.md` — the rendered plan plus counters in frontmatter
  (`total_features`, `total_units`, `completed_units: 0`, `updated_at`).
- `.stepnotch/features/NN-slug/feature.md` for each feature (`status: pending`).
- `.stepnotch/features/NN-slug/units/NN-slug/unit.md` for each unit
  (`status: pending`, `current_iteration: 0`, `unit_base: null`, `git_base: null`).
  Give each unit an `acceptance` list (concrete, checkable criteria) in its
  frontmatter.

Every unit body must be a **complete, self-contained brief** with the sections
`## Context`, `## What to do`, `## Details`, `## Out of scope` (see the unit.md section
of `.stepnotch/CLAUDE.md`). The agent that later executes a unit sees ONLY the unit
body and acceptance list — never the plan or the other units — so every relevant
requirement, constraint, name, path and example must live in the body. A
one-or-two-sentence body is a planning failure.

Keep units small in SCOPE and independently reviewable — never thin in description.

Before finishing, self-check: re-read every unit body you just wrote — all four
sections present and filled, no relevant detail missing. Rewrite any body that fails.

Then set `project.md` `status` to
`in_progress` and **STOP** — do not start implementing any unit. The human will
review the plan in the viewer and trigger the first unit.

$ARGUMENTS
