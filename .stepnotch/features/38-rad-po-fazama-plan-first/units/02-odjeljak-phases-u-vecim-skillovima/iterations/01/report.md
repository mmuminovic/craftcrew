---
schema_version: 1
iteration: 1
intent: initial
summary: A standard ## Phases table in 15 larger built-in skills, described in skills/README.md and docs/GUIDE.md and checked by the skills test
created_at: 2026-11-14T14:29:25Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - The skills test reuses craftcrew_proto::phases::is_valid_id from unit 01, so this unit needs unit 01 merged first.
---

## What was done

- **`skills/README.md`**: a new "Phases" bullet. It covers:
  - where the section goes: after `## Plan` or `## Steps`, before the checklist;
  - the header `| Phase | Deliverable | The user reviews | Done when |` and 3–6 rows;
  - `Phase` is a short kebab-case id;
  - examples of what the user reviews: a contact sheet, a half-resolution preview, a PNG per
    slide;
  - the first phase is always the brief or plan, with no app work or only a little; the last is
    the finals and the delivery;
  - video skills deliver a cheap preview before the finals;
  - one sentence: when a session works in phases, the agent builds `plan.md` from the table.

  The "a test checks…" line now also mentions the table.
- **15 skills** got `## Phases`: a one-line intro plus the table. Each sits right after the Steps
  or Plan block and before the checklist (or before `## Names` / `## Using it` when those come
  first). Every table starts with `brief` (or `script` / `inventory`) and ends with `finals`
  (or `placed` for `voice-over`).

  | Skill | Phases |
  |---|---|
  | `promo-video` | `brief`, `material`, `voice`, `preview`, `fixes`, `finals` |
  | `music-for-video` | `brief`, `sketch`, `sound-design`, `finals` |
  | `voice-over` | `script`, `one-line`, `all-lines`, `placed` |
  | `brand-kit` | `brief`, `logo-colors`, `fonts`, `finals` |
  | `campaign-plan` | `brief`, `grid`, `channels`, `finals` |
  | `campaign-pack` | `inventory`, `fonts`, `exports`, `finals` |
  | `pitch-deck` | `brief`, `storyline`, `slides`, `finals` |
  | `ui-screens` | `brief`, `wireframes`, `screens`, `states-sizes`, `finals` |
  | `ui-design-system` | `brief`, `foundations`, `components`, `finals` |
  | `product-photo` | `brief`, `match`, `retouch`, `finals` |
  | `product-3d` | `brief`, `model`, `look`, `renders`, `finals` |
  | `carousel` | `brief`, `template`, `slides`, `finals` |
  | `ad-creative` | `brief`, `ideas`, `concepts`, `finals` |
  | `business-documents` | `brief`, `outline`, `draft`, `finals` |
  | `data-report` | `brief`, `data`, `charts`, `finals` |

  Notes on individual skills:
  - `promo-video` follows the unit's example. `voice` applies only when a voice-over was asked
    for. `preview` is a half-resolution render plus the frames at 0.0/0.5/1.0/1.5/2.0/3.0 s.
    `fixes` includes the music for the locked cut.
  - In `music-for-video`, `sketch` is a quick bounce played under the video, before the final
    mixes.
- **The test** in `crates/core/src/skills.rs`:
  - `check_phases(text)`: if `SKILL.md` has `## Phases`, the first table in that section must
    have exactly that header, a separator row and 3–6 rows. Each row needs four filled cells, the
    phase must be a kebab-case id (with `craftcrew_proto::phases::is_valid_id`, minus backticks),
    and the section may hold only one such table.
  - `every_built_in_skill_is_valid` calls `check_phases` on every built-in skill. It also checks
    that the 15 skills (`WITH_PHASES`) have the section.
  - A new test, `a_phases_table_is_checked`, covers good and bad examples: 2 and 7 rows, a wrong
    header, a missing table, a bad id, an empty cell.
- **`docs/GUIDE.md`** §6.8 Skills: one bullet saying that a larger skill has a `## Phases` table
  and the agent builds its plan from it in phase mode.

No `description` in any frontmatter was changed.

## Checks

`cargo test -p craftcrew-core skills`: 9/9 pass. `cargo xtask ci`: "ci: all checks passed".
