---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skills talking-head-edit and captions for FilmCraft, registered with phases and companions; commit 48f9f04 on crew/ext-skills-media
created_at: 2026-12-08T01:45:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - When the hub's `transcribe` tool lands (wave 2), check its result shape against the one sentence that describes it in both skills
  - talking-head-edit names the skill `video-editing` (written by the video area); if that skill gets another name, change the pointer
---

## What was done

- `skills/talking-head-edit/SKILL.md`: the recording is never changed (a locked `raw` sequence; the edit is a
  new `cut` sequence built with `timeline.place` from `sourceIn` and `duration`); the whole recording is
  transcribed (FilmCraft's `transcript.generate`, the hub's `transcribe` tool when it is in the tool list, or
  the user's `.srt`); a take table and a cut list in `cuts.md` are shown to the user before anything is cut;
  rules for choosing a take, where the cut goes (in = first word − 0.10–0.15 s, out = last word + 0.20–0.30 s,
  a breath of 0.2 s, which pauses stay), an audit by transcribing the rough cut again, hiding jump cuts by a
  change of shot size (at most three accent punch-ins), the three treatments (speaker, overlay, cover) with
  their rhythm and per-element timing, voice leveling and ducking, captions last, a held last frame for
  loops. Phases `cut-list`, `rough-cut`, `picture`, `finals`.
- `skills/captions/SKILL.md`: three kinds (subtitles, short pages, active word) and two deliveries (burned
  in, side file); words from FilmCraft's transcript, the hub's `transcribe` tool or an `.srt`; reading and
  correcting the text first; page sizes per kind for `transcript.createCaptions`; timing rules; style with
  `captions.setStyle`; placement per format as `anchor` and `margin` values that clear the safe zones of
  `social-formats`; the active word built from graphic text clips (`graphics.newText`,
  `graphics.setCharStyle`) because a caption track has one style; check frames per format; delivery with
  `burnCaptions` or `captions.export`. Phases `text`, `preview`, `finals`.
- `crates/core/src/skills.rs`: both in `BUILTIN` after `motion-direction`; `COMPANIONS`:
  `talking-head-edit` brings `typography`, `motion-direction` and `captions`, `captions` brings `typography`;
  both in `WITH_PHASES`; new test `the_editing_skills_show_the_plan_first` (the first phase of
  `talking-head-edit` is `cut-list` with "nothing cut"; `captions` names the three commands).
- Short pointers to `captions` in `promo-video`, `ugc-video` and `broll-cutaways`, and to
  `talking-head-edit` in `ugc-video` and `broll-cutaways`.
- `skills/NOTICE.md`: ghost-editor (MIT, kurbaitaev; upstream MIT, mariagorskikh) and the HyperFrames
  caption reference (Apache 2.0). From `yt-edit`, `talking-head-b-roll` and `caption-animation` (no license)
  only the method and numbers, in new words. `docs/GUIDE.md`: two bullets and the license sentence.

Differences from the brief: neither skill names `app_wait`; both say the hub follows the export itself and
neither sends `wait: true`. The audit's proposal used `transcript.search` for cut points; the skill uses
`transcript.inspect` (it returns every word with its times, which the cut list needs).

## Files

- `skills/talking-head-edit/SKILL.md`, `skills/captions/SKILL.md` (new)
- `crates/core/src/skills.rs`
- `skills/promo-video/SKILL.md`, `skills/ugc-video/SKILL.md`, `skills/broll-cutaways/SKILL.md`, `skills/NOTICE.md`
- `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 145 unit tests and 5 policy tests pass (`every_built_in_skill_is_valid`
  checks both frontmatters, phase tables and tool names; `the_editing_skills_show_the_plan_first`).
- `cargo test -p craftcrew --test skills`: 3 pass. `cargo xtask layers` and `cargo xtask no-api`: OK.
- Descriptions: 295 and 264 characters, trigger first.
- Every FilmCraft command either skill names was checked by name and parameters against the command list
  CraftCrew stored for the installed FilmCraft 0.20.1, among them `transcript.createCaptions`
  (`maxChars`, `lines`, `minSeconds`, `maxSeconds`, `gapFrames`), `captions.setStyle` (`anchor`, `margin`
  0–0.45), `captions.export` (`srt`, `vtt`), `timeline.place` (`sourceIn`, `duration`),
  `sequence.transcribe`, `transcript.removePauses`, `graphics.setCharStyle`, `file.exportFrame` (`import`).

## Not done

- Not tried in FilmCraft or with an agent. Two things in the skills rest on the parameter lists only: that
  `transcript.removePauses` and `transcript.removeFillers` act on the open sequence, and that one graphic
  clip per word is practical for a one-minute video.
- The hub's `transcribe` tool does not exist in this branch; the skills describe it in one sentence and name
  FilmCraft's own transcript as the route that works today.
