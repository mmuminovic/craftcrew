---
schema_version: 1
iteration: 1
intent: initial
summary: "delivery-handoff is the one packaging skill (campaign-pack merged into it and removed, 10 campaign templates renamed), the native formats are .vectorcraft and .designcraft everywhere, and the Recipes docs, model comments and recipes/schema.json say what the code does"
created_at: 2026-12-08T02:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "A session that chose `campaign-pack`, a user's template that names it, or `skills.disabled = campaign-pack` now names a skill that does not exist: the name is ignored without a word (runner::selected_skills filters). No alias was added (the brief asks for one skill); if wanted, map the old name to delivery-handoff in one place for a release"
  - "The image agent adds a versions part to craftcrew-basics this wave: its two format lines (rows VectorCraft and DesignCraft of 'Which app for what') changed here, expect a trivial merge"
  - "crates/craft/src/manage.rs: a test's window title said `logo.vcraft`; changed to `logo.vectorcraft` so 'nowhere' holds (one string in a test of another area)"
---

## What was done

- **Formats (SKL-11).** `skills/craftcrew-basics/SKILL.md` (only the two table rows: VectorCraft `.vectorcraft`,
  DesignCraft `.designcraft`), `skills/storyboard/SKILL.md` (`.vectorcraft`), `skills/delivery-handoff/SKILL.md` (rewritten,
  below) and the fixture string in `crates/craft/src/manage.rs`. The real names are from `docs/APPS.md:815` and `:1847`.
- **One packaging skill (SKL-12).** `delivery-handoff` is kept (it is the name `creative-review` already points to) and now
  covers a campaign too; `skills/campaign-pack/` is removed. The two contradicting rule sets became one:
  - one layout: `deliverables/<group>/`, `source/`, `review/`, `README.md`, `contact-sheet.pdf` in the session's folder —
    the layout the ten campaign templates already ask for in their deliverables lists; the group is a platform or channel
    for a campaign and a use (`print/`, `presentation/`, …) for other jobs, or what the brief names (`reference.md` › Groups);
    the old `01_source … 04_preview` scheme is gone;
  - one name rule: the name the making skill gave (`<project>_<item>_<size>.<ext>`), a version stays `-v<N>` as every other
    skill writes it (the old `_v<N>` and "no version in the final name" are both gone), nothing written over;
  - steps of both (inventory in `delivery.md`, fonts once for the job, folders, finals, names, source, posters, contact
    sheet by FigCraft / DesignCraft / PdfCraft / DeckCraft, README, check), one checklist of eight items, the `## Phases`
    table of `campaign-pack` (inventory, fonts, exports, finals);
  - description 299 characters, trigger first (unit 04 asks for at most 300).
- `crates/core/src/skills.rs`: the `campaign-pack` entry of `BUILTIN` removed (33 built-in skills now); in `COMPANIONS` and
  in the test list `WITH_PHASES` the entry `campaign-pack` became `delivery-handoff` in the same place. Nothing else moved.
- `templates/12-campaigns/01…10`: `campaign-pack` → `delivery-handoff` in the `skills:` line and in the sentence "…
  creative-review and delivery-handoff at the end"; nothing else in them changed.
- **Docs and schema (SKL-19).** `docs/ARCHITECTURE.md` › Recipes: `fail_message`, `foreach` over values with `{{item}}`,
  agent `agent` (`claude`, `codex` or `gemini`), `headless`, `input`, and the templates `{{item}}` and `{{workspace}}`.
  `docs/GUIDE.md` › 8 the same in user's words, and the skill list (one entry instead of two). `crates/recipes/src/model.rs`:
  three doc comments (`agent`, `foreach`, the step's templates); `recipes/schema.json` written by `cargo xtask
  recipe-schema` (three description lines differ, nothing else). Line 22 of `agent.md` was corrected in unit 02.

## Files

- `skills/delivery-handoff/SKILL.md`, `skills/delivery-handoff/reference.md`; `skills/campaign-pack/SKILL.md` (deleted)
- `skills/craftcrew-basics/SKILL.md`, `skills/storyboard/SKILL.md`
- `crates/core/src/skills.rs`
- `templates/12-campaigns/*.md` (10 files)
- `crates/recipes/src/model.rs`, `recipes/schema.json`
- `crates/craft/src/manage.rs` (a test string)
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`

## How it was verified

- Criterion 1: `grep -rnE "\.(vcraft|dcraft)\b" . --exclude-dir=target --exclude-dir=.git --exclude-dir=.stepnotch` → no
  line (the plan's own unit and audit texts under `.stepnotch` still quote the old names).
- Criterion 2: `grep -rn campaign-pack` outside `.stepnotch` → no line. `cargo test -p craftcrew-core` → 151 + 5 passed
  (`every_built_in_skill_is_valid`: the skill parses, its `(reference.md)` link is one of its files, its Phases table is
  valid, companions are built-in skills; the template tests: every built-in template names skills that exist).
  `cargo test -p craftcrew --test templates` (2), `--test crew` (10), `--test skills` (4) passed.
- Criterion 3: `cargo xtask recipe-schema` → "written: …/recipes/schema.json"; `cargo test -p craftcrew-recipes` → 11 + 12
  passed, among them the test that compares the file with `schema_json()`; `cargo test -p craftcrew --test recipes` → 11.
- `cargo fmt --all -- --check` clean; `cargo clippy -p craftcrew-core -p craftcrew-recipes -p craftcrew-craft
  -p craftcrew-daemon -p craftcrew --all-targets -- -D warnings` clean; `cargo test -p craftcrew-craft` → 63 + 2 + 14;
  `cargo test -p craftcrew-daemon` → 29 + 8; `cargo xtask layers`, `cargo xtask no-api` → OK.
- That `{{item}}` is the app's name in a `foreach` over apps was read in `crates/recipes/src/resolve.rs:198` before it was
  written into the docs.

## Not done

- No agent ran the merged skill (no subscription use): its steps are the two old skills' steps put in one order, and the
  commands it names are the ones both already named.
- The native formats are not yet a test table shared with `docs/APPS.md` (the audit's suggestion; not in the brief).
