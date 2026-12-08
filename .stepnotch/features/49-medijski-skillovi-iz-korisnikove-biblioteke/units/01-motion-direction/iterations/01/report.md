---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skill motion-direction (SKILL.md and reference.md); promo-video, spec-ad, ai-commercial, ugc-video and broll-cutaways bring it as a companion; commit 9d0ff60 on crew/ext-skills-media
created_at: 2026-12-08T01:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - The new video skills of this feature (talking-head-edit, shorts-cutdowns and the wave-2 ones) add themselves to COMPANIONS in their own units
  - Other video skills written by other areas (video-editing) should add "motion-direction" to their COMPANIONS entry after the merge
---

## What was done

- `skills/motion-direction/SKILL.md`: ten steps (one motion character, hero / support / texture, ease by role,
  duration by the size of the move, stagger and overlap, land then hold with reading time = words ÷ 3 + 0.5 s,
  transitions with a cause, depth and one camera move per beat, rhythm on a computed beat grid, looking at
  frames), the EffectCraft and FilmCraft commands for eases and transitions, the "looks generated" list, a
  checklist and what to say in the summary. Description 270 characters, trigger first. It is a companion, so it
  has no `## Phases` table.
- `skills/motion-direction/reference.md`: motion characters, durations (ms and frames), ease by role with the
  `keys.setEase` and `effects.setInterpolation` values, stagger, reading time and holds, title entrances,
  transitions with a cause, depth and camera, the beat grid table (30, 25 and 24 fps), rhythm, the slide-deck
  test, the numbers to check on the render, and "when the user says".
- `crates/core/src/skills.rs`: `motion-direction` in `BUILTIN` right after `broll-cutaways` (with
  `reference.md` and `NOTICE.md`); `COMPANIONS` of `promo-video`, `spec-ad`, `ugc-video`, `broll-cutaways` and
  `ai-commercial` gain `"motion-direction"`; new test `a_video_skill_brings_motion_direction`; the test
  `a_visual_skill_brings_typography` now uses `graphic-design` as its subject (its exact lists assumed that
  `promo-video` brings only `typography`).
- `promo-video` and `spec-ad` point to `motion-direction` instead of repeating numbers: the 4–8 frame text
  entrance, the cut lengths in the edit grammar, the transition list, the tempo table of the beat grid and the
  reading-time formula now refer to it; both checklists and review passes name its list.
- `skills/NOTICE.md`: a new last section "Media skills from the user's library" with motionmaxxing (Apache 2.0,
  its NOTICE lines), HyperFrames (Apache 2.0), cinetic and bang-motion (MIT, copyright lines) and what was taken
  from each. From the unlicensed sources (animation-principles, motion-art-direction, shot-composition) only
  numbers and ideas were used, in new words.
- Docs: one bullet and the license sentence in `docs/GUIDE.md`, the companions paragraph in
  `docs/ARCHITECTURE.md`, one clause in `skills/README.md`.

Where the brief and the sources disagree: motionmaxxing caps the end hold at 1.4 s, the existing skills ask for
an end card of at least 2 s. The skill keeps both: the end card lasts 1.5–2.5 s, and within it a completely
frozen picture at most 1.4 s.

## Files

- `skills/motion-direction/SKILL.md`, `skills/motion-direction/reference.md` (new)
- `crates/core/src/skills.rs`
- `skills/promo-video/SKILL.md`, `skills/spec-ad/SKILL.md`, `skills/NOTICE.md`, `skills/README.md`
- `docs/GUIDE.md`, `docs/ARCHITECTURE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 144 unit tests and 5 policy tests pass, among them
  `every_built_in_skill_is_valid`, `a_video_skill_brings_motion_direction`, `a_visual_skill_brings_typography`.
- `cargo test -p craftcrew --test skills`: 3 pass (the daemon still gives `typography` with `promo-video`).
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- Every EffectCraft and FilmCraft command the skill names (`keys.setEase`, `keys.easyEase`,
  `keys.interpolation`, `layer.addTextAnimator`, `layer.applyTextPreset`, `layer.sequence`, `layer.setSwitch`,
  `comp.saveFrameAs`, `effects.setParam`, `effects.setInterpolation`, `effects.setKeyframe`, `effects.list`,
  `sequence.applyVideoTransition`, `file.exportFrame`) was checked by name and parameters against the command
  lists CraftCrew stored for the installed EffectCraft 0.25.1 and FilmCraft 0.20.1.

## Not done

- The skill was not tried with a real agent or in the apps (that would spend the subscription); the ease values
  in the reference are from the sources and from the commands' parameter lists, not from a render.
- `storyboard` and `product-scenes` do not bring `motion-direction`: the brief names five skills.
