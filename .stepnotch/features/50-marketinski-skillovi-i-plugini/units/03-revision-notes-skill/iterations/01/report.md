---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skill `revision-notes` with the `revisions.md` format, the eleven creative brief answers in `business-documents/reference.md`, and one line in `craftcrew-basics`. Commit 24466bb on crew/ext-skills-marketing.
created_at: 2026-12-08T00:37:17Z
criteria_met: [1, 2, 3]
follow_ups:
  - "`skills/craftcrew-basics/SKILL.md`: my change is one line of text plus the blank line that makes it a paragraph, placed between `## When something is refused` and `## At the end`. Two other agents change this file in this wave; if they touch the same spot, keep the line as it is."
  - "The skill is chosen by its description when a feedback message arrives; nothing in the daemon detects that a message is feedback and forces the skill. That would be a change in the sessions area, not asked for here."
  - "`business-documents/reference.md` points to `revision-notes` for starting pairs, but that skill is not its companion; the paragraph is written so that it works without it."
---

## What was done

- **`skills/revision-notes/SKILL.md`** (one file, 11 steps). Do not open the file yet and split the message into
  single notes in the user's words; find the delivered version and what was agreed; classify every note as
  **revision** (a change to something in the agreed piece), **new request** (adds to, replaces or reverses what was
  agreed) or **vague** (a feeling with no place and no change), with one deciding question and a table; a vague
  note becomes a choice between two concrete changes, asked in the quick quiz when the message may ask, otherwise
  the likelier one is made and marked "assumed"; a new request is named, with what it touches, and done as its own
  version or file; conflicting notes are named, not averaged; the order of work; change only what the notes ask,
  on a new version; check each note against the result; the other formats; log the round. A table of ten vague
  notes with two readings each. A checklist and the summary.
- **The `revisions.md` format (criterion 1)** is defined in the skill with a full example and the meaning of each
  field: round (one feedback message, numbered, with the file it was given on), note (the user's words), class,
  change, where, version (the file that carries it), status (`done`, `assumed <which>`, `asked`, `not done:
  <why>`), plus the lines "Also changed to fit", "Other formats" and "Open". Rounds are added, never rewritten.
- **`skills/business-documents/reference.md`**: a new section "The creative brief: eleven answers" (goal, audience,
  single message, tone with a "but not", mandatories, deliverables, placements, references, timeline, budget,
  measure of success), each with a usable answer and what is not one, and what to do with a concrete, vague, blank
  or contradictory answer. The row of the creative brief in the structures table points to it.
- **`skills/craftcrew-basics/SKILL.md`**: the one line, "Feedback on a file you delivered (…): use the skill
  `revision-notes` before you change anything."
- `crates/core/src/skills.rs`: the `revision-notes` entry in `BUILTIN` (after `web-images`, in my block after
  `ad-creative`). `docs/GUIDE.md`: one bullet.

## Decisions

- The sources (`client-revisions`, `creative-brief`) have no licence, so only the method was taken and everything
  is written in my own words: no template, table or sentence of theirs is copied, there is no entry in
  `skills/NOTICE.md`, and the skill does not carry the NOTICE file.
- The sources are about a contractor and a client: round caps, contract wording, change orders with a price. That
  is out of scope here (quotes and prices), and in CraftCrew the user owns the work. So a new request is not
  refused or priced: it is named as new work, with what it touches, and done apart from the agreed piece.
- CraftCrew agents may not always ask. The skill covers both cases, as the other skills do: a `choice` question
  when the message may ask, otherwise the likelier reading made and the other described.

## Files

- `skills/revision-notes/SKILL.md` (new)
- `skills/business-documents/reference.md`, `skills/craftcrew-basics/SKILL.md`
- `crates/core/src/skills.rs`, `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: no warnings.
- `cargo test -p craftcrew-core`: 144 unit tests and 5 policy tests passed, among them
  `every_built_in_skill_is_valid`, which checks the new skill's frontmatter and that the only tools it names
  (`workspace_info`, `app_screenshot`) exist.
- `cargo xtask layers`: OK. `cargo xtask no-api`: OK.
- The description is 297 characters, the trigger first.
- `git diff` of `craftcrew-basics/SKILL.md` shows only the added line and its blank line.

## Not done

- No agent was run with the skill (that would spend the subscription).
- The full `cargo xtask ci` was not run (the manager runs it after the merge).
