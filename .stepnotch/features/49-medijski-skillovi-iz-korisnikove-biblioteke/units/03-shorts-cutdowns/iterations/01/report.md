---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skill shorts-cutdowns (candidates scored from the transcript, the user picks, then cut, reframe to 9:16 and captions in FilmCraft); commit 7bce77a on crew/ext-skills-media
created_at: 2026-12-08T02:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - The parameter names of FilmCraft's motion effect (position, scale) are left to app_commands; add them to the skill once someone has run it in the app
---

## What was done

- `skills/shorts-cutdowns/SKILL.md`: the long video is never changed (a locked `full` sequence; each short
  is its own 1080 × 1920 sequence built with `timeline.place` from `sourceIn` and `duration`); the whole
  video is transcribed; 8–12 candidates of 15–55 s are found by three conditions (opens on a complete
  thought, something turns, ends on a line) and scored on five dimensions with the weights from the brief
  (hook 0.30, stands alone 0.25, emotion 0.20, value 0.15, payoff 0.10); the candidate table in `shorts.md`
  carries each range from the transcript's word times with the first and last words quoted, and the ranges
  are marked on the sequence with `markers.addRange`; the user picks before anything is cut; then snapping
  to sentence ends, reframing by kind of picture (a person, a screen recording, two people, slides), a new
  first line as text on screen, the loop, a change every 2–4 s, captions with the skill `captions`, and one
  export that serves Shorts, Reels and TikTok inside the common safe band. Phases `candidates`, `previews`,
  `finals`. It says twice that nothing is posted.
- `crates/core/src/skills.rs`: in `BUILTIN` after `captions`; `COMPANIONS` (`typography`,
  `motion-direction`, `captions`); `WITH_PHASES`; the test `the_editing_skills_show_the_plan_first` now
  also checks that the first phase is `candidates`, names the time range from the transcript, cuts nothing
  and ends when the user has picked; `a_video_skill_brings_motion_direction` covers it too.
- `skills/NOTICE.md`: claude-shorts by Daniel Agrici (MIT) with its copyright line. From `yt-shorts` and
  `short-form-video` (no license) only the method, in new words. `docs/GUIDE.md`: one bullet and the
  license sentence.

## Files

- `skills/shorts-cutdowns/SKILL.md` (new)
- `crates/core/src/skills.rs`, `skills/NOTICE.md`, `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 145 unit tests and 5 policy tests pass.
- `cargo test -p craftcrew --test skills`: 3 pass. `cargo xtask layers` and `cargo xtask no-api`: OK.
- Description: 283 characters, trigger first.
- The FilmCraft commands it names (`markers.addRange`, `timeline.place`, `file.newSequence`,
  `clip.fillFrame`, `effects.setParam`, `transcript.removePauses`, `transcript.removeFillers`,
  `graphics.newText`, `file.exportMedia` with `scale` and `burnCaptions`, `file.exportFrame`) are in the
  command list CraftCrew stored for the installed FilmCraft 0.20.1.

## Not done

- Not tried in FilmCraft or with an agent.
- Reframing follows a moving speaker by hand (a new framing at a cut, or two eased keys); FilmCraft's list
  has no automatic reframe command, so the skill does not promise one.
- Platform-specific encodes (the source skill makes three files per clip) are left out on purpose: one file
  inside the common safe band, with the export settings of `social-formats`.
