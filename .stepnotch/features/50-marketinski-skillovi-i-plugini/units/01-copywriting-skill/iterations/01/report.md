---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skill `copywriting` (SKILL.md, tells.md, pages.md), brought along as a companion by the ten skills that write text; `ad-creative/copy.md` points to it; NOTICE has the sources. Commit 250e92c on crew/ext-skills-marketing.
created_at: 2026-12-08T00:27:19Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "COMPANIONS: ten existing lines were changed from `&[\"typography\"]` to `&[\"typography\", \"copywriting\"]` (ad-variants, ad-creative, app-store-assets, campaign-pack, graphic-design, carousel, ui-screens, creative-review, pitch-deck, business-documents). `companions_of` takes the first entry of a name, so a second entry would not work; another branch that edits one of these lines will conflict on it and both companions must be kept."
  - "The video skills that write scripts and on-screen text (promo-video, spec-ad, ai-commercial, ugc-video, storyboard) do not bring `copywriting`: their COMPANIONS lines belong to media-skills in this wave. Adding it there is one word per line and one name in the test's WRITE_COPY list."
  - "The 300-character limit for a description is a rule of the brief, not of a test (the test allows 1024). `copywriting` is 298."
---

## What was done

- **`skills/copywriting/SKILL.md`**: 13 steps. What was given (blank, a draft with a voice, a point edit) and how
  much may change; three answers before any line (who reads it, what they believe now with the awareness stage and
  where they come from, the one action); the language of the request, written in it and never translated; facts
  first with `[NEED: …]` and the evidence that would unlock a claim; two complete versions on two different
  frameworks with one recommendation (options instead for a point edit or one line); drafting by units with three
  questions per line (picture it, prove it, the competitor test); the CTA rules; the seven sweeps as an editing
  table (clarity, voice, so what, prove it, specificity, emotion, zero risk); the self-check of tells; fitting the
  limits; the format of `copy.md` (later versions `copy-v2.md`); a checklist and what to say at the end. It names
  no CraftCrew tool, no app command and no program; it refers to other skills only by name.
- **`skills/copywriting/tells.md`**: 13 sentence shapes marked never or rare, each with what it looks like and what
  to write instead; openers and closers; stock phrases; words; hedges, puffery and tone; layout of text; the tells
  left after a cleanup; building a writer; six rewrite rules; a six-step self-check. It says the shapes hold in
  every language.
- **`skills/copywriting/pages.md`**: ten frameworks (order and where each fits) and how to choose the pair;
  headline shapes with two tests; the hero in three beats; orders for eight kinds of page; what each section does;
  other pieces (ad, caption, store listing, screen, slide) with the skill that owns their limits.
- **Companion.** `copywriting` is a companion of `ad-creative`, `ad-variants`, `app-store-assets`,
  `business-documents`, `campaign-pack`, `carousel`, `creative-review`, `graphic-design`, `pitch-deck` and
  `ui-screens`. Each of them got one sentence in the step where it writes text, naming the skill.
- **`skills/ad-creative/copy.md`** › Words that read as generated: the list is now a pointer to `copywriting`'s
  tells.md, a one-sentence summary of the five worst patterns and the three items that belong to ads alone. The
  heading is unchanged, because `ad-creative/SKILL.md`, `creative-review` and template `09-static-social/02`
  point to it by name. `creative-review/reference.md` (Copy row) now points to `copywriting`.
- **`skills/NOTICE.md`**: a new section at the end, "Copywriting, web images, conversion and launch (MIT)", with
  marketingskills (`copywriting`, `copy-editing`), founder-skills (`brand-copywriter`, Copyright (c) 2026 Ognjen
  Gatalo) and Profound's skills-marketing-library, which the marketingskills list itself credits (Copyright (c)
  2026 Profound). The copyright lines were read from the LICENSE files of the public repositories.
- **Docs.** One bullet and one attribution sentence in `docs/GUIDE.md`; one sentence in `docs/ARCHITECTURE.md` ›
  Companions.
- **Code.** `crates/core/src/skills.rs`: the `copywriting` entry in `BUILTIN` right after `ad-creative`; the ten
  `COMPANIONS` lines; the doc comment of `COMPANIONS`; a new test `a_skill_that_writes_copy_brings_copywriting`.

## Decisions

- The brief says "the visual skills that write copy" without a list. I took the ten whose steps write headlines,
  captions, slide, screen or document text, and added `creative-review`, because its Copy row needs the list it
  points to (before, it pointed to a list in `ad-creative`, a skill it does not bring).
- "The skill names no tool or program" is taken strictly: the three files contain no tool of the hub and no
  `<app>__…` tool, and the new test fails if one is added.

## Files

- `skills/copywriting/SKILL.md`, `skills/copywriting/tells.md`, `skills/copywriting/pages.md` (new)
- `crates/core/src/skills.rs`
- `skills/NOTICE.md`, `skills/ad-creative/copy.md`, `skills/ad-creative/SKILL.md`, `skills/creative-review/reference.md`,
  `skills/creative-review/SKILL.md`
- one sentence each: `skills/ad-variants/SKILL.md`, `skills/app-store-assets/SKILL.md`,
  `skills/business-documents/SKILL.md`, `skills/campaign-pack/SKILL.md`, `skills/carousel/SKILL.md`,
  `skills/graphic-design/SKILL.md`, `skills/pitch-deck/SKILL.md`, `skills/ui-screens/SKILL.md`
- `docs/GUIDE.md`, `docs/ARCHITECTURE.md`

## How it was verified

All in the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: no warnings.
- `cargo test -p craftcrew-core`: 144 unit tests and 5 policy tests passed, 0 failed. Among them
  `every_built_in_skill_is_valid` (frontmatter, linked files, only hub tools that exist),
  `a_visual_skill_brings_typography` (unchanged) and the new `a_skill_that_writes_copy_brings_copywriting`: every
  one of the ten brings `copywriting` and names it in its `SKILL.md`, no other skill brings it, it is added once
  and after `typography`, not when disabled, Codex's index lists it, and no backticked word in the three files is
  a hub tool or an app tool.
- `cargo xtask layers`: OK, 14 crates, no layer violations. `cargo xtask no-api`: OK, 513 packages, no API
  dependencies.
- Only `craftcrew-core` was touched; no public type changed. I searched the other crates for tests that depend on
  the list of built-in skills or on a companion list and found none (the UI crate uses its demo data).

## Not done

- The full `cargo xtask ci` was not run (the manager runs it after the merge).
- No agent was run with the skill: that would spend the subscription. What is checked is the text and the lists.
