---
description: Draft a plan into .stepnotch/drafts/ for the human to review before it becomes work
---

Draft a plan for **human review**. Do NOT create any feature or unit — nothing you write
here is real work yet.

Read `.stepnotch/CLAUDE.md` and the existing `.stepnotch/features/**` first, so you
never duplicate or re-plan work that already exists.

Then write ONE file: `.stepnotch/drafts/draft-<8 random hex chars>.md`

Its YAML frontmatter holds the whole proposal:

```yaml
---
schema_version: 1
id: <the same id as the filename, without .md>
title: <short name for this batch of work>
created_at: <iso-8601>
source: claude
notes: <one paragraph on your reasoning, trade-offs, anything you were unsure about>
features:
  - title: <feature title>
    body: <one paragraph of context>
    include: true
    units:
      - title: <unit title>
        body: |
          ## Context
          <why this unit exists and the relevant background from the plan>

          ## What to do
          <concrete, step-by-step description of the work>

          ## Details
          <technical specifics: files/modules to touch, naming, data shapes, edge cases>

          ## Out of scope
          <what neighbouring units cover, so this one stays bounded>
        acceptance:
          - <concrete, checkable criterion>
          - <another>
        priority: normal      # low | normal | high | urgent
        tags: []
        estimate: null
        include: true
---
```

The body below the frontmatter is free prose explaining the plan to the human.

To add units to an **existing** feature rather than creating a new one, set
`targetFeatureDir: <the NN-slug directory name>` on that feature entry.

Applying this draft creates a **plan** named after its `title`, grouping everything it
produced beside whatever was planned before. Pick a title that names the batch of work
("Billing & invoicing"), not the act of planning. Do **not** create anything under
`.stepnotch/plans/` yourself — the tool does that on apply.

Each unit `body` MUST be a multi-line block scalar (`|`) with those sections filled
in — never a single sentence. The agent that later executes a unit sees ONLY the unit
body and acceptance list — never this draft, the plan, or the other units — so every
relevant requirement, constraint, name, path and example must live in the body.

Keep units small in SCOPE and independently reviewable — never thin in description.
Be honest in `notes` about anything you guessed at — the human reads it before deciding.

Before finishing, self-check: re-read every unit body you just wrote — all four
sections present and filled, no relevant detail missing. Rewrite any body that fails.

Then **STOP**. The human opens the draft in the viewer, edits titles and acceptance
criteria, unticks whatever they did not want, and applies the rest. Only then does it
become work.

What to plan:
$ARGUMENTS
