---
schema_version: 1
iteration: 1
intent: initial
summary: "craftcrew skills check holds every app command a skill, template or recipe names against the stored command lists of the installed versions and reports each wrong one with file and line; over the merged repo it found one real error (fixed) and one name it cannot decide."
created_at: 2026-12-08T02:45:54Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The check needs the installed apps' command lists, so it is not part of cargo xtask ci: run craftcrew skills check by hand after a batch of skills or after app updates."
  - "FigCraft 0.19.0 is installed but only the list of 0.18.1 is stored: the run below used 0.18.1; opening FigCraft through CraftCrew once reads the new list."
  - "Command names without a dot (CADCraft's line, dimlinear) are checked only as the command of a recipe's app step, not in running text."
  - "skills/product-3d/SKILL.md:42 names viewport.screenshot, which TextureCraft's headless list does not have (docs/APPS.md says it is a window command): left as it is, a note."
  - "NAMED_COMPANIONS is 5 now: a session or template that names skills gets one more companion than before (other areas' tests that count them were updated here: apps/craftcrew/tests/skills.rs)."
---

## What was done

- **`craftcrew skills check [<NAME>…] [--notes] [--json]`** (`skills.check {only?}`): reads every skill, template and recipe, built-in and the user's, and holds each app command they name against the stored command lists of the installed versions. No app is asked or started; an installed version without a stored list is named with the command that reads one. Findings are printed by skill / template / recipe with `file:line`, what is wrong and the nearest commands there are; the command ends with 1 when a finding is certain (with `--json` the report alone is on stdout).
- **What counts as a command name** (`crates/core/src/skill_check.rs`): the id a code span starts with (lowercase first, with a dot, not a file name, not a `ui.…`/`engine.…` method, not a field of `brand.json`), and the `command` of a recipe's app step.
- **Findings:** (1) a name no installed app has, while some have commands that start the same; (2) a recipe step's command its app lacks; (3) a command of other apps than every app the skill names (its files' text and its `APPS` row); (4) a command named right beside an app that lacks it ("VectorCraft with `file.import`", "`x` in EffectCraft").
- **Certain or a note:** a text cannot be tied to one app for certain. Where an app the skill names has no list here, or only one read without its window's commands, the finding is a note (`--notes`) and does not fail the command. A name whose first part no list has is only counted.
- **Run over the repo and fixed:** `skills/graphic-design/SKILL.md` said "Place it in FigCraft, PhotoCraft or VectorCraft with `file.import`"; only FigCraft has `file.import`. It now names FigCraft `file.import`, VectorCraft `file.place` and points to `craftcrew-basics` for PhotoCraft.
- **After the merge of media-studio (the coordinator's three points):**
  - `NAMED_COMPANIONS` is 5 and `ai-commercial` lists `copywriting`: a line of `COMPANIONS` whose skills do not all come is a promise the table does not keep, and the film needs all five.
  - `skills::STAPLES`: when a message's words decide nothing (short, or not in English, which is this user's usual case), each app's everyday skills rank before the narrower ones. Before, an EffectCraft message in Bosnian got `data-video`, `explainer-video`, `logo-sting`, `lower-thirds` and no `spec-ad`; an EffectCraft + FilmCraft one lost `video-editing` too. Words still come first.
  - The six new skills of the media-skills agent have their `APPS` and `COMPANIONS` rows and pass the description rule (≤ 300 characters, one line, plain YAML); the check ran over all 50 skills.
- Docs: `docs/ARCHITECTURE.md` › Skills, `docs/GUIDE.md` › 6.8, `skills/README.md`.

Decisions (no questions asked): only stored lists are used, nothing is read from an app during a check; a finding that cannot be decided is a note, not an error; the fields of `brand.json` are an explicit list held to the brand-kit example by a test; the exit code is 1 for findings and an error with no message prints nothing (a small change in `main_from`, so `--json` stays one object).

## The check over the whole repo

Run with the built CLI in a temporary home whose only "apps" are empty bundles at the versions that have a stored list, the lists copied read-only from the user's database (no real app or daemon was touched):

```
skill product-3d
  skills/product-3d/SKILL.md:42: note: `viewport.screenshot` is not a command of any installed app (not certain: TextureCraft's list was read without its window)

1087 command names in 372 files checked against the commands of VectorCraft 0.24.1 (1429), PhotoCraft 0.23.1 (1009), LightCraft 0.21.1 (604), DesignCraft 0.22.0 (768), EffectCraft 0.25.1 (766), FilmCraft 0.20.1 (718), FigCraft 0.18.1 (645), SoundCraft 0.20.1 (553), DeckCraft 0.18.1 (383), GridCraft 0.19.1 (385, without its window's), WordCraft 0.18.1 (675), PdfCraft 0.21.1 (223), CADCraft 0.20.1 (457, without its window's), SolidCraft 0.44.1 (673, without its window's), TextureCraft 0.6.1 (177, without its window's), MaterialCraft 0.4.1 (119, without its window's).
No errors; 1 name could not be decided; 4 names start like no command of an installed app (an app that is not installed, or not a command at all).
```

Before the fixes the same run ended with 1 and two findings: `skills/graphic-design/SKILL.md:166` (`file.import` named with VectorCraft: real, fixed) and `skills/logo-sting/SKILL.md:22` (`motion.logo`: a field of `brand.json`, not a command; the list of fields is complete now).

## Files

- New: `crates/core/src/skill_check.rs`
- Changed: `crates/proto/src/skills.rs`, `crates/core/src/{lib,skills,templates}.rs`, `crates/daemon/src/{commands,methods,skills}.rs`, `crates/daemon/tests/daemon.rs`, `apps/craftcrew/src/{lib,skills_cmd}.rs`, `apps/craftcrew/tests/skills.rs`, `skills/graphic-design/SKILL.md`, `docs/ARCHITECTURE.md`, `docs/GUIDE.md`, `skills/README.md`
- Commits on `crew/skills-engine`: `adeafa6` (the check), `2444517` (merge of media-studio `decccd9`; one conflict, the module list of the daemon, both kept), `88f0b4f` (fixes, companions, staples).

## How it was verified

- Criterion 1: `apps/craftcrew/tests/skills.rs::skills_check_names_an_unknown_command_with_its_file_and_line` on fake-craft: no list yet → says so and how to read one; after `apps start` a user's skill naming `shape.rectangel` is reported as `<home>/skills/badge-maker/SKILL.md:8` with "VectorCraft has `shape.rectangle`", exit 1, nothing on stderr; `--json` is one object with the same finding; a recipe's app step with `file.nwe` is reported at its line; corrected → "No errors", exit 0; an unknown name → exit 4. Eight unit tests in `skill_check` (what a command span is, notes, other apps, beside an app, recipe steps, nearest names, the brand fields against the brand-kit example).
- Criterion 2: the output above.
- Criterion 3: `skills::tests::the_descriptions_of_one_task_stay_under_the_budget` passes with 50 skills and five companions (every app alone and all together under 6,000 characters); the preview of a session that chose `ai-commercial` shows 6 skills, 1,722 characters.
- Criterion 4, on the merged tree: `cargo fmt --all -- --check`; `cargo clippy --all-targets -- -D warnings` for proto, core, daemon, craftcrew and ui-egui; `cargo test` for proto, core (279), daemon, ui-egui (24 targets) and craftcrew (the lib and all 49 test targets, in four runs): all passed, no flaky test failed; `cargo xtask layers` and `cargo xtask no-api` OK. The full `cargo xtask ci` was not run (the manager's).

## Not done

- No fallback to an older version's list when the installed version has none (it would report commands that are new as unknown).
- The second attribution rule only looks right beside a span; a command and its app named further apart are checked by the other rules.
