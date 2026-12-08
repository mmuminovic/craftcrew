---
schema_version: 1
iteration: 1
intent: initial
summary: "Refreshed ad-creative from marketingskills 2.12.1 with three new references; promo-video, spec-ad, ugc-video and storyboard now bring copywriting (ai-commercial names it in its text, its line is full); a test keeps the skills folder and BUILTIN the same; commits c0a4f9e, bbd12ae (merge), a7635a4"
created_at: 2026-12-08T02:12:15Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Manager or skills-engine: `ai-commercial` could not get `copywriting` in its `COMPANIONS` line. The line already has four (`typography`, `storyboard`, `video-prompts`, `motion-direction`) and a test of the skills engine allows at most `NAMED_COMPANIONS` (4), so that every listed one comes with a skill a session chose. I did not change that constant (it is the skills engine's). `ai-commercial` names `copywriting` in its text instead. To list it: raise `NAMED_COMPANIONS` to 5, add it to the line, and move `ai-commercial` from `NAMES_IT` to `WRITE_COPY` in the test `a_skill_that_writes_copy_brings_copywriting` (the test says so when the line gets room)."
  - "skills-engine: a session that chose only `promo-video` now gets `copywriting` in place of its fourth named companion (`social-formats` in a VectorCraft task); the expected lists in `a_visual_skill_brings_typography` (core) and `skills_reach_the_session_folder_and_both_agents` (`apps/craftcrew/tests/skills.rs`) were changed to that."
  - "`craftcrew skills check` does not exist yet (not on `media-studio`, not on `crew/skills-engine`): run it over `copywriting`, `web-images`, `revision-notes`, `ad-creative`, `ux-review`, `ui-screens`, `social-formats`, `brand-kit` and `creative-review` once it is merged."
  - "ai-generation: `ad-creative/SKILL.md` step 13 still says a picture is generated outside CraftCrew; when `generate_image` is merged that paragraph should name it."
---

## What was done

1. **`ad-creative` refreshed once** from the `ad-creative` skill of marketingskills 2.12.1 (MIT). Three new reference files, each linked from `SKILL.md`:
   - `skills/ad-creative/formats.md`: which ad format to make next. The one question (does a format open new audiences or convert people who know the product), a ranking in six tiers with the effort, when to use or skip each, and the template or skill that builds it; how to use it in a batch.
   - `skills/ad-creative/message-ads.md`: the chat that reveals the product. When it fits, the honesty rules (a dramatization whose facts are true, never shown as a real conversation, a neutral skin instead of a copy of a platform's interface or sounds), six angles, the order and timing of the bubbles, the script rules, a script table for `concepts.md`, the order of tests and checks.
   - `skills/ad-creative/creative-plan.md`: which ads to make and in what order. Three signals, concepts ranked by evidence, the two states of an account, the `roadmap.md` file with three costs and a capacity rule, iterating from results, the monthly look back, how to show a slate to someone who has to choose, and what goes wrong.
   - `SKILL.md`: a "Planning mode" paragraph, step 9 now chooses the format before the template, a `Format` line in the concept block, two checklist lines, the description (282 characters) and the attribution with the version.
2. **`skills/NOTICE.md`**: a section "The refresh of `ad-creative` (MIT)" with the upstream version 2.12.1, what was taken from which reference, whom upstream credits (Dara Denney's tier list, Shiv Sakhuja and the Gooseworks team), the changes, and what was left out.
3. **`copywriting` as a companion of the video skills** (the manager's decision): added to the `COMPANIONS` lines of `promo-video`, `spec-ad`, `ugc-video` and `storyboard` (`motion-direction` kept), one sentence naming the skill in each of their `SKILL.md` and in `ai-commercial/SKILL.md`, and the four added to `WRITE_COPY` in the test. See the first follow-up for `ai-commercial`.
4. **The count of skills.** No file in `docs/` or `skills/README.md` states a number of built-in skills any more (the skills engine removed it in wave 1); the wrong number of the audit lives only in the audit's own briefs, which I may not edit. What I found and fixed of the same kind: `docs/ARCHITECTURE.md` said "the ten that write the words of theirs"; it now lists the skills without a count. A new test, `every_file_of_the_skills_folder_is_built_in`, compares the `skills/` folder with `BUILTIN`, skill by skill and file by file (44 folders, 44 entries), so the list and the folder cannot drift apart again.
5. **Merged `media-studio`** (a6a5a54, with the ffmpeg-deps work) into the branch, as the wave message asks: one conflict, in `skills/NOTICE.md`, where both sides appended a section; both are kept. After it the test of unit 05 checks `media_tools` and `media_run` against the hub's own tool list, and `publishing.md` says what to do when a media program is missing (commit a7635a4).
6. `docs/GUIDE.md` (the `ad-creative` and `copywriting` bullets, the attribution) and `docs/ARCHITECTURE.md` (which skills bring `copywriting`; what a session that chose `promo-video` gets).

Decisions I made (nobody was asked):
- Seven upstream references were missing. Four were used (Meta creative formats, chat-reveal video ads, the creative roadmap, the creative review page). Three were not: generative tools (it names outside services, which a skill here never does), motion video ads and short-form video specifications (their subject is the video skills' area).
- The chat format is described with a neutral skin in the brand's colors. Upstream copies a phone maker's interface and sounds and warns about it itself; the same source ranks screens that imitate a phone's own app in its last tier.
- Upstream's approval web page became a short section (two to four concepts, frames labelled by their job, one line on what is real) made as PNGs or a deck; no HTML page with script.
- The reference is named `creative-plan.md` so it is not confused with its deliverable `roadmap.md` or with a session's `plan.md`.
- `ai-commercial`: named in the text instead of listed, rather than dropping `storyboard` or `video-prompts` from its line or changing the engine's limit.
- I merged `media-studio` when I saw the ffmpeg-deps merge on it, without waiting for a message. apps-core was not merged yet.

## Files

- New: `skills/ad-creative/{formats.md,message-ads.md,creative-plan.md}`
- Changed: `skills/ad-creative/SKILL.md`, `skills/{promo-video,spec-ad,ugc-video,storyboard,ai-commercial}/SKILL.md`, `skills/social-formats/publishing.md`, `skills/NOTICE.md`, `crates/core/src/skills.rs`, `apps/craftcrew/tests/skills.rs`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, after the merge:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-core -p craftcrew --all-targets -- -D warnings`: no warnings.
- `cargo test -p craftcrew-core`: 245 passed in the library (32 skills tests), 5 and 3 in the integration files; 0 failed.
- `cargo test -p craftcrew --test skills --test templates`: 5 and 2 passed.
- `cargo xtask layers`: 14 crates, no violations. `cargo xtask no-api`: 516 packages and 422 code files, no API dependencies.
- The app commands named in the touched files were looked up in the stored command lists of the installed apps: nothing new is missing.
- The new files name no program, service or key (searched for the names upstream uses).

## Not done

- `craftcrew skills check` was not run: the command does not exist yet.
- `ai-commercial` is not in a `COMPANIONS` line with `copywriting` (first follow-up).
- The briefs of the audit that repeat a wrong number of skills were not corrected: they are other units' files.
- No agent was run with the refreshed skill (that would spend the subscription).
- The ranking of formats is the source's, dated 2026-12 in the file; it was not checked against any ad account.
