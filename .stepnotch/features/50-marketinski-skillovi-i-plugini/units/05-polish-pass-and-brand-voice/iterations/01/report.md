---
schema_version: 1
iteration: 1
intent: initial
summary: "Signs of a generated look and a nine-pass polish (from unslop, CC BY 4.0), a tone read from the brand's real texts, a brand voice check by severity, and a ready-to-publish check with publish.md; commit 132b8fe"
created_at: 2026-12-08T02:01:01Z
criteria_met: [1, 2, 4]
follow_ups:
  - "After ffmpeg-deps is merged: make the test strict (drop the two contract names `media_tools` and `media_run` from the allowed list in `the_polish_pass_the_voice_and_the_publishing_check_are_in_their_skills`) and confirm criterion 3 against the hub's real tool list."
  - "skills-engine: `ux-review` and `ui-screens` now name each other in backticks, so each is a text companion of the other; `social-formats` names `copywriting`, `youtube-package` and `web-images`."
  - "The text limits in `skills/social-formats/publishing.md` come from two sources that disagree for TikTok (2,200 and 4,000 characters); 4,000 is used and the file says the upload form is the truth. Worth one look at the platforms' own pages before a release."
---

## What was done

1. **Against a generated look** (source: unslop by Damir Sokolovsky, CC BY 4.0; its scripts, its story video and its picture generation are not taken).
   - `skills/ux-review/signs.md` (new): the signs in eleven groups (surfaces and color, type, icons, spacing, copy, components, landing pages and heroes, pictures, motion, right-to-left screens, the template look), each paired with its fix, and the three levels (heavy, light, none) with "Never change a good screen to make it different". `ux-review/SKILL.md` has a new step 5 that lists the signs and states the level; `reference.md` has criterion 13 "Own character" and a "Generated look" block in the review template.
   - `skills/ui-screens/polish.md` (new): the audit and the level, the direction in five lines (product, character, world, moments, signature), the nine passes in order (spacing, color, icons, copy, type, layout, details, pictures, motion) with their starting values, a "Never" list and checks. `ui-screens/SKILL.md` has it as step 6 (the later steps renumbered), in the `screens` phase row and in the checklist.
   - `skills/graphic-design/SKILL.md`: the rule "One bright element, quiet chrome" and a checklist line.
2. **The brand's voice.**
   - `skills/brand-kit/SKILL.md` step 5: the tone is read from texts the brand really published (which texts, how many, what to do with too few or none); `reference.md` has a new section "Tone" (what to read for, the pairs a voice sits between, the keys) and the `brand.json` example gained `means`, `rules`, `samples`, `channels` and `source` in `tone`. `voice`, `use`, `avoid` and `cta` are unchanged, so an older `brand.json` stays valid.
   - `skills/creative-review/reference.md`: a new section "Brand voice check" (the order of the check, High / Medium / Low with what each costs in the scores, a before / after table, the claims listed apart) and a "Brand voice" block in the review template; `SKILL.md` step 4 points to it. The video part written by the media-skills agent is untouched.
3. **Before publishing.** `skills/social-formats/publishing.md` (new): each file measured against its platform (`media_run` with the tools `probe` and `check` for video, `image_info` for images, and a look by eye), what to do with a fail and a warn, a title and text per platform with character counts, the five choices that stay with the user, the format of `publish.md`, and checks. It says in bold that CraftCrew never publishes. `social-formats/SKILL.md` has it as step 8 and in the checklist; its description now ends with the check (281 characters).
4. `skills/NOTICE.md`: a new last section with unslop (author, both addresses, CC BY 4.0 with the license address, the changes made, no endorsement, no warranties), ECC by Affaan Mustafa (MIT, copyright line) and Anthropic's knowledge-work-plugins (Apache 2.0).
5. `crates/core/src/skills.rs`: the three new files in `BUILTIN`, `NOTICE.md` added to `brand-kit` and `ux-review`; the test `a_reference_file_is_linked_from_its_skill` covers the new files; a new test `the_polish_pass_the_voice_and_the_publishing_check_are_in_their_skills`.
6. `docs/GUIDE.md`: the bullets of the six skills and the attribution paragraph.

Decisions I made (nobody was asked):
- The nine passes went into their own file `ui-screens/polish.md` instead of into `SKILL.md`, which is read on every screens task; `SKILL.md` has one step that points to it.
- `polish.md` says what each pass removes, so it works when `ux-review` (which holds the full list of signs) did not come along with the task.
- The right-to-left group of the source is kept in a shortened form (what shows in a design, no code).
- The voice check does not add a criterion to the review's table (the video tests of the media-skills agent count the rows); a High finding caps the Copy and Brand rows at 2.
- Founder-skills `founder-brand`, named in the audit as a possible source, was not used and is not credited.
- For a picture that must be generated, `polish.md` points to the prompt method of `ad-creative`; it names no generation tool.

## Files

- New: `skills/ux-review/signs.md`, `skills/ui-screens/polish.md`, `skills/social-formats/publishing.md`
- Changed: `skills/ux-review/{SKILL.md,reference.md}`, `skills/ui-screens/SKILL.md`, `skills/graphic-design/SKILL.md`, `skills/brand-kit/{SKILL.md,reference.md}`, `skills/creative-review/{SKILL.md,reference.md}`, `skills/social-formats/SKILL.md`, `skills/NOTICE.md`, `crates/core/src/skills.rs`, `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: no warnings.
- `cargo test -p craftcrew-core`: 218 passed in the library (31 of them the skills tests, the new one among them), 5 and 3 in the two integration files; 0 failed.
- `cargo test -p craftcrew --test skills`: 5 passed (the companions of the changed skills still give the lists that test expects).
- `cargo xtask layers`: 14 crates, no violations. `cargo xtask no-api`: no API dependencies.
- Every app command named in the touched files was looked up in the stored command lists of the installed apps (FigCraft 0.18.1, VectorCraft 0.24.1, FilmCraft and the others): all found except `app.open`, which was already in `social-formats/SKILL.md` and is documented in `docs/APPS.md`.
- The `brand.json` example in `brand-kit/reference.md` parses as JSON.
- The names `probe` and `check`, their arguments (`inputs`, `input`, `platform`, `max_duration`, `max_mb`, `content`) and the platform names were read from the user's copy of the tool pack (read only, nothing run) and from `docs/ARCHITECTURE.md` on the branch `crew/ffmpeg-deps`.

## Not done

- **Criterion 3 is not claimed.** `image_info` is a hub tool in this tree and the test checks it. `media_tools` and `media_run` are on the branch `crew/ffmpeg-deps`, which was not merged into `media-studio` when this unit was committed, so in this tree the test accepts those two names by the contract instead of by the hub's list. No call to either tool was made.
- No agent was run with the new skills (that would spend the subscription); the texts were checked by the tests and by reading.
- The platform text limits were not looked up on the web again; they are the sources' numbers, dated 2026-12 in the file.
