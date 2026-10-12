# .stepnotch format guide (read me before writing any `.stepnotch/` file)

This repo is driven by **stepnotch** — a human-in-the-loop tool wrapped around this
interactive Claude Code session.

You (Claude) write every file under `.stepnotch/` **except `changes.md`, `review.md`
and `checks.md`**, which only the tool writes. Never write or edit those three.

The human can also create and edit `feature.md` / `unit.md` from the viewer or the CLI
(`stepnotch task add`). So a task you did not write may appear at any time — treat it
exactly like one you wrote. Never renumber, rename, or "tidy" work you did not create.

You never call any API. You do the work right here in this session.

## schema_version

Every Markdown file carries `schema_version: 1` in its YAML frontmatter.

## Directory layout

```
.stepnotch/
  project.md
  plan.md
  features/NN-slug/feature.md
  features/NN-slug/units/NN-slug/unit.md
  features/NN-slug/units/NN-slug/iterations/NN/report.md
  features/NN-slug/units/NN-slug/iterations/NN/changes.md   # tool writes
  features/NN-slug/units/NN-slug/iterations/NN/review.md     # TOOL ONLY
  features/NN-slug/units/NN-slug/iterations/NN/checks.md     # TOOL ONLY (optional)
```

`NN` = zero-padded 2-digit order (01, 02, …). `slug` = kebab-case.

## Frontmatter schemas

`plan.md`
```yaml
---
schema_version: 1
total_features: <int>
total_units: <int>
completed_units: 0
updated_at: <iso-8601>
---
```

`features/NN-slug/feature.md`
```yaml
---
schema_version: 1
id: <stable-id>      # never changes once set
slug: <kebab>
title: <string>
order: <int>         # matches NN
status: pending
plan: null           # optional: the plans/NN-slug this feature belongs to
---
```

`plans/NN-slug.md` — **a plan is one round of planning**, grouping the features it
produced. A project may have several; a new plan is added beside the old ones, never on
top of them. Only create one when a `/sn-plan` or `/sn-draft` prompt asks you to.
```yaml
---
schema_version: 1
id: <stable-id>
slug: <kebab>
title: <string>
order: <int>
status: planning     # planning | active | done | archived — the tool recomputes this
created_at: <iso-8601>
goal: <one line on what this batch of work is for>
---
```

`features/NN-slug/units/NN-slug/unit.md`
```yaml
---
schema_version: 1
id: <stable-id>      # never changes
slug: <kebab>
title: <string>
order: <int>
status: pending
current_iteration: 0
unit_base: null      # tool-owned — leave as written, do not touch
git_base: null       # tool-owned — leave as written, do not touch
acceptance:          # concrete, checkable criteria (the reviewer's checklist)
  - Login form validates the email field
  - Wrong credentials show an inline error
priority: normal     # low | normal | high | urgent — optional, defaults to normal
tags: []             # optional labels used for board grouping / filtering
estimate: null       # optional rough size (number) or null
depends_on: []       # optional list of unit `id`s that must be done first
checks: []           # optional per-unit override of config.checks
---
```
Body = a **complete, self-contained brief** for the unit. When the unit is executed,
the agent sees ONLY the feature title and body, the unit title, this body, and the
`acceptance` list — never the source plan or the other units. Any detail missing from
the body is lost. Structure it with these sections:

```markdown
## Context
Why this unit exists and how it fits the wider plan.

## What to do
Concrete, step-by-step description of the work.

## Details
Technical specifics: files/modules to touch, naming, data shapes, commands, edge cases.

## Out of scope
What neighbouring units cover, so this one stays bounded.
```

A body of one or two sentences is a planning failure — "small unit" means small in
SCOPE, never small in description. Put the checkable criteria in `acceptance`
(a YAML list) — their 1-based order is their id, referenced from report.md.

The five optional fields all default sensibly, so omitting them is fine. Set
`priority` when something is genuinely more urgent than its position implies, and
`depends_on` when a unit truly cannot start before another finishes — the run queue
honours both.

**Status values.** Besides `pending`, `in_progress`, `in_review` and `done`, a unit may
be `backlog` (planned but deliberately out of the run queue) or `archived` (kept for the
record, hidden from the board). Both are set by the human only — always create new units
as `pending`.

**Ordering.** The `NN` in a directory name records the order at creation time; live
ordering lives in the `order` field. Never rename a directory to reorder work — change
`order` instead, and only when explicitly asked to.

`iterations/NN/report.md` (write this at the END of each unit iteration)
```yaml
---
schema_version: 1
iteration: <int>     # the iteration number from your prompt
intent: initial      # initial | improve | redo — from your prompt
summary: <one line>
created_at: <iso-8601>
criteria_met: []     # 1-based numbers from the unit's acceptance list you truly finished
follow_ups: []       # anything left undone: known gaps, TODOs, deferred work
---
```
Body = what you did, decisions, and details. **Be honest**: only list a criterion
in `criteria_met` if it is genuinely done; put everything unfinished in `follow_ups`
so the reviewer can see exactly what remains.

## Rules

- Never edit `unit_base`, `git_base`, `current_iteration`, or any `status` field
  that the tool manages — set them to the initial values above and leave them.
- Never create or edit `changes.md`, `review.md`, or `checks.md` — the tool owns those.
- Work on exactly ONE unit per prompt. After finishing, write `report.md` and stop.
- Keep `id` values stable forever.
- Never touch anything under `.stepnotch/drafts/` unless a `/sn-draft` prompt asked you
  to, and never touch `.stepnotch/prompts/` or `.stepnotch/templates/` — those are the
  human's configuration.

## Growing the plan later

The plan is not frozen after `/sn-plan`. To extend an existing project:

- `/sn-plan` — first-time planning of the whole project.
- `/sn-draft` — propose new work as a **reviewable draft** in `.stepnotch/drafts/`.
  Nothing becomes real until the human applies it, and applying it groups the result
  under a new plan. Prefer this when the scope is uncertain or large enough that the
  human will want to cut some of it.
- `/sn-add` — append NEW features/units directly, without touching existing ones. Use
  the next free `NN` order number; keep every existing `id` stable; update `plan.md`
  counters.
- `/sn-adopt <path>` — read an existing plan document (e.g. `docs/plan.md`) and turn it
  into features → units in this same structure.

In all of them you only lay out `pending` work and then STOP — the human reviews and runs
each unit from the viewer.

## Prompt overrides

If `.stepnotch/prompts/*.md` exists, those files are the templates the tool injects into
this terminal, written by the human for this project. They are configuration, not work —
read them if you want to understand your brief, but never edit them.
