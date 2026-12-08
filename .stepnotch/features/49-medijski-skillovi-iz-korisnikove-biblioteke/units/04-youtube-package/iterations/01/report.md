---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skill youtube-package (titles, thumbnail, chapters, description, end plate and sting, handed over as youtube.md); the YouTube thumbnail template uses it; commit 395bca4 on crew/ext-skills-media
created_at: 2026-12-08T02:40:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - The end-screen element sizes in the skill are approximate (a 16:9 box about a third of the frame wide, a circle of about 300 px); check them in YouTube Studio once
  - The wave-2 template category 15-youtube can build on this skill (package, intro and end plate, chapters from a transcript)
---

## What was done

- `skills/youtube-package/SKILL.md`: title and thumbnail as one unit; the promise in one sentence with its
  time in the video; ten titles checked in a table against the title rules (at most 60 characters, the
  subject and the hook inside the first 40, at most two words in capitals, a true number, name or date) with
  two kept; the thumbnail's words (at most three, none of them a word of the title) and its brief; chapters
  from the transcript with the three rules (first at 00:00, at least three, each at least 10 s) and FilmCraft's
  `markers.addChapter`; the description (the first two lines, the link, chapters, credits), tags and
  hashtags; the query test; the thumbnail built with `graphic-design` in PhotoCraft and FigCraft in two or
  three variants and looked at 320 px wide and in grayscale before the final; the end plate with empty areas
  for YouTube's elements; a sting of 2–4 s after the hook; a short section for the script before the shoot.
  Phases `package-plan`, `thumbnail`, `finals`. It hands over `youtube.md` and the thumbnail files and says
  that nothing is uploaded.
- The Python linters of the source pack became rules: the title table, the chapter rules and the checklist.
- `crates/core/src/skills.rs`: in `BUILTIN` after `shorts-cutdowns`; `COMPANIONS` (`typography`);
  `WITH_PHASES`; the test `the_editing_skills_show_the_plan_first` now also checks that the checklist holds
  the 60 and 40 rule, the three words, no repeated word and the three chapter rules.
- `templates/09-static-social/07-social-youtube-thumbnail.md`: `youtube-package` added to `skills` and to the
  opening line; its "3–5 words" became "at most three words, none of them a word of the title", and it now
  checks the thumbnail at 320 px wide as well as at 168 × 94.
- `skills/graphic-design/reference.md`: the thumbnail row says "at most 3 words" and points to the skill
  (one cell; otherwise two skills would give two different counts).
- `skills/NOTICE.md`: a sentence that `youtube-package` is written from scratch (the yt pack has no license;
  only the method was used). `docs/GUIDE.md`: one bullet.

## Files

- `skills/youtube-package/SKILL.md` (new)
- `crates/core/src/skills.rs`, `skills/graphic-design/reference.md`, `skills/NOTICE.md`
- `templates/09-static-social/07-social-youtube-thumbnail.md`, `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 145 unit tests pass, among them `every_built_in_skill_is_valid`,
  `every_builtin_template_is_valid_and_unique` (the template names only skills that exist) and
  `the_editing_skills_show_the_plan_first`.
- `cargo test -p craftcrew --test skills` and `--test templates`: pass. `cargo xtask layers`,
  `cargo xtask no-api`: OK.
- Description: 299 characters, trigger first.
- `markers.addChapter`, `markers.exportCsv`, `transcript.inspect` (`paragraphGapSeconds`) are in the stored
  command list of FilmCraft 0.20.1; `file.export` with `scale` in FigCraft 0.18.1.

## Not done

- Not tried with an agent or in the apps.
- No command computes the character counts or compares the thumbnail's words with the title: the skill makes
  the agent write the counts into `youtube.md` and compare word by word. A small checker in the hub would make
  that certain; it is not part of this unit.
- Comment replies, the upload schedule, channel audits and analytics (the other skills of the source pack)
  are out of scope, as the brief says.
