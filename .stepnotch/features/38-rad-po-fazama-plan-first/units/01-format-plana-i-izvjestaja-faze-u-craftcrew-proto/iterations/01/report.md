---
schema_version: 1
iteration: 1
intent: initial
summary: New craftcrew_proto::phases module with the plan and phase report formats, parsing, validation, dependents and plain text
created_at: 2026-11-14T14:05:51Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups: []
---

## What was done

New module `crates/proto/src/phases.rs`, exported from `lib.rs` (`pub mod phases;`).

- **Types**: `Plan { brief, phases, missing, assumptions }`,
  `PhaseSpec { id, title, deliverable, review, done, apps, needs, preview }`,
  `PhaseReport { summary, done, not_done, files, previews, notes }`. All are
  `#[serde(default)]`, so missing fields come out empty and unknown fields are ignored. They are
  also `Serialize`, so the daemon can store them.
- **Constants**: `PLAN_FENCE = "craftcrew-plan"`, `REPORT_FENCE = "craftcrew-phase"`,
  `MAX_PHASES = 8`, `MIN_PHASES = 1`, plus `MAX_ID_LEN = 32`.
- **Parsing**: `parse_plan` and `parse_report` read the **last** block of their fence. An
  unclosed block is read to the end of the text, as in `questions`. A longer info string such as
  `craftcrew-planner` does not count as the fence. The errors are "no ```craftcrew-plan block
  found" and "the ```craftcrew-plan block is not valid JSON: …". An unknown app name is a JSON
  error that names the value. Text is trimmed, blank list entries are dropped and repeated apps
  are removed.
- **`validate_plan(&Plan, allowed)`** rejects:
  - fewer than 1 or more than 8 phases;
  - an empty, duplicate or non-kebab-case `id` (`[a-z0-9-]`, ≤ 32 characters, no leading or
    trailing `-`);
  - an empty `title`, `deliverable` or `review`;
  - a `done` list with no criterion;
  - an app that is not in `allowed`;
  - a `needs` entry that names the phase itself, a later phase or a phase not in the plan.

  Each error names the phase and the field, for example "phase `voice`: needs `preview`, which
  comes later".
- **`dependents(&Plan, id)`** returns, in plan order, every phase that depends on `id` through
  any chain of phases. An empty `needs` means the phase depends on the one before it. The search
  repeats until nothing changes, so a plan that was never validated is still safe. There is also
  `needs_of(&Plan, id)` for direct dependencies and `is_valid_id`. These helpers will be useful
  to the daemon and UI units.
- **`plain_text_plan` / `plain_text_report`** produce readable terminal text. The plan shows
  numbered phases with Deliverable, Review, "Done when", Apps, After and Preview, then the
  Missing and Assumptions lists. The report always prints "Not done", even when nothing is left
  ("Not done: nothing").
- The module doc comment describes both blocks with examples: the 5-phase promo video plan
  (brief, material, voice, preview, finals) with `needs`, and a phase report.
- 9 unit tests cover valid and invalid examples for every rule, reading the last block,
  unclosed and missing blocks, bad JSON, dependents and both plain text outputs.

## Decisions

- `apps` stays `Vec<CraftApp>`. A plan that names an app this build does not know fails to
  parse with a clear error, instead of the app being dropped silently.
- `brief` is not required by `validate_plan`. The unit does not ask for it.

## Checks

`cargo test -p craftcrew-proto phases`: 9/9 pass. `cargo xtask ci` passes (see the
hand-off).
