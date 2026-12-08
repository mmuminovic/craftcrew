---
schema_version: 1
iteration: 1
intent: initial
summary: "New built-in skill video-editing (SKILL.md and reference.md) for editing footage that already exists, ten templates in templates/14-video-editing, and the half-size, loudness and ducking parameters named in five existing video skills."
created_at: 2026-12-08T02:20:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The skill names the hub tools media_tools and media_run (ffmpeg-deps, wave 1) and says an export is a job CraftCrew follows (apps-core, wave 1). Neither exists on crew/video alone; the skill is right only once those branches are merged. Their names are not checked by the skills test (it checks only words starting with app_)."
  - "The media tools probe, check and look are named as the brief names them; if ffmpeg-deps ships other names, skills/video-editing/SKILL.md sections 1, 2 and 4 need the new names."
  - "templates/README.md: I added the row for 14-video-editing right after 12-campaigns; the image agent adds 13-photo at the same place, so the merge will ask for both lines (13 first)."
  - "FilmCraft 0.20.1 lists no keyframed speed (time remapping) command; the speed ramp recipe is built from pieces with clip.speedDuration and tells the agent to look for one with app_commands."
  - "The parameter names of the Motion effect (param: scale, position) cannot be read from the command list; they are used as ugc-video and broll-cutaways already use them."
  - "By mistake I ran `cargo run -p craftcrew -- templates list` once without CRAFTCREW_HOME: it started a daemon from my debug build on the real ~/.craftcrew (pid 83672, 02:05 local). No daemon was running there before (the log shows a stale socket), nothing connected to it, and the database was not written (craftcrew.db and its WAL kept their earlier times). I stopped that one process with SIGTERM. What it left: two lines in ~/.craftcrew/logs/daemon.log, and craftcrew.lock and craftcrew.sock as stale files (the next start removes a stale socket by itself). I deleted nothing there."
---

## What was done

- **`skills/video-editing/SKILL.md`**: editing footage the user already has. Three rules (the source is
  never changed; the cut list is shown before anything is cut; a finished file is right when a
  measurement says so), then: looking at the sources and the project (`media.status`,
  `media.colorInfo`, `file.newSequence` with `fromItem`, `media.createProxies`, `transcript.models`,
  `transcript.generate`, `transcript.inspect`); a table of what belongs in FilmCraft and what a media
  tool does (trim without re-encoding, join, reformat, loudness, GIF, contact sheet, and every check
  of a finished file through `media_tools` / `media_run` with `probe`, `check`, `look`); a recipe per
  job with FilmCraft commands and parameters: shorten and clean (`transcript.removePauses`,
  `transcript.removeFillers`, `transcript.select` / `transcript.extract`, `timeline.razor`,
  `edit.rippleDelete`, `timeline.trim`, `sequence.applyAudioTransition`, `timeline.roll` for J and L
  cuts), captions (`transcript.createCaptions`, `captions.import`, `captions_merge`, `captions.setText`,
  `captions.setTimes`, `captions.setStyle`, `captions.export`), another format
  (`clip.sceneEditDetection`, `clip.fillFrame`, `effects.setParam`), sound (`essentialSound.setType`,
  `.set`, `.autoMatch`, `.generateDucking`, `clip.audioGain`, `loudnessLufs`, SoundCraft for real repair),
  chapters (`markers.addChapter`, `markers.exportCsv`), grade (`lumetri.setInputLut`, `scopes.read`,
  `lumetri.applyMatch`, `lumetri.applyPreset`, `lumetri.setLook`); export and check (`scale: 0.5`
  preview, one export per delivery or `export.queue.add` + `export.queue.start`, **never `wait: true`**);
  the phases `plan`, `rough-cut`, `fixes`, `finals`; a checklist; file names.
- **`skills/video-editing/reference.md`**: kinds of cuts and when each fits (with the FilmCraft
  command), pacing by kind of video, the arc of a cut, the beat grid (frames per beat = 60 ÷ BPM × fps,
  with a table and the rule against drift), speed changes and the speed ramp recipe, the grade order
  (correct, match, look) with scope readings and what goes wrong (log, HDR, the washed-out export),
  sound levels, the platform table (size, rate, bit rate, loudness, length for 13 deliveries) and what
  to measure on a finished file.
- It points to `talking-head-edit`, `captions`, `shorts-cutdowns` (media-skills), `broll-cutaways`,
  `voice-over`, `music-for-video` and `social-formats` by name and does not repeat them.
- **`crates/core/src/skills.rs`**: the `video-editing` entry in `BUILTIN` right after `voice-over`;
  `("video-editing", &["typography", "social-formats"])` at the end of `COMPANIONS`; `"video-editing"`
  in the test list `WITH_PHASES` after `voice-over`. No `NOTICE.md` in the skill: nothing in it is
  adapted from a licensed source (the editing knowledge of audit item 13 comes from sources without
  a license, so only ideas and numbers were taken, written in my own words).
- **`templates/14-video-editing/`** (category "Video editing"), ten templates:
  `edit-talking-head-shorten-caption`, `edit-podcast-to-shorts` (`plan_first: true`, four phases),
  `edit-reformat-finished-video`, `edit-clean-level-sound`, `edit-long-recording-chapters`,
  `edit-screen-recording-tutorial`, `edit-recap-cut-on-music`, `edit-captions-for-finished-video`,
  `edit-grade-and-match`, `edit-delivery-check-and-fix`. `templates/README.md` got the row.
- **Existing skills** (only lines that are not the `wait: true` lines apps-core removes):
  `voice-over` now names `essentialSound.setType`, `essentialSound.generateDucking`,
  `essentialSound.set` with `key: "ducking.reduceDb"`, and the half-size check export with
  `scale: 0.5` and `loudnessLufs: -14`; `promo-video` names `essentialSound.generateDucking`,
  `loudnessLufs: -14`, `scale: 0.5` and EffectCraft's `resolution: "half"`; `ugc-video` and
  `ai-commercial` name `scale: 0.5` in their preview phase; `spec-ad` names `resolution: "half"` on
  `renderQueue.add`.
- `docs/GUIDE.md`: the skill in the list of built-in skills, after `broll-cutaways`.

## Files

- New: `skills/video-editing/SKILL.md`, `skills/video-editing/reference.md`,
  `templates/14-video-editing/01…10-edit-*.md`.
- Changed: `crates/core/src/skills.rs`, `templates/README.md`, `docs/GUIDE.md`,
  `skills/{voice-over,promo-video,ugc-video,ai-commercial,spec-ad}/SKILL.md`.
- Commit `d3bfb93` on `crew/video` (the commit after
  `7f9b994`).

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/video`, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 148 + 5 passed, among them `skills::tests::every_built_in_skill_is_valid`
  (frontmatter, hub tool names, the phases table, `WITH_PHASES`, `COMPANIONS`) and the template tests
  (`every_builtin_template_is_valid_and_unique`, `every_builtin_template_is_generic_and_follows_the_shape`,
  `a_builtin_that_hands_prompts_to_an_ai_tool_says_so`).
- `cargo test -p craftcrew --test skills --test templates --test sessions`: 3 + 2 + 7 passed.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- **Criterion 2 (command ids):** a script read every backticked `word.word` id in the new skill, the
  five touched skills and the ten templates and looked each up in the command lists of the installed
  apps (FilmCraft 0.20.1: 718 commands, EffectCraft 0.25.1: 766, SoundCraft 0.20.1: 483, taken from
  the apps' own CLI in round one). 113 ids found; every id of `video-editing` and of the templates
  exists. The only ids not in those three lists are PhotoCraft commands in `ai-commercial`
  (`app.open`, `file.placeEmbedded`, `select.subject`…), which were there before and are another
  app's. The parameters named in the skill were read against each command's parameter list by hand.
- **Criterion 3 (picker):** in a temporary `CRAFTCREW_HOME` / `CRAFTCREW_WORKSPACE`,
  `craftcrew templates list` shows the category "Video editing" with the ten templates, and
  `templates list --json` gives 228 templates, 10 of them in "Video editing" (one with `plan_first`).
  The daemon that run started was stopped (`daemon --stop`).
- Not run in this unit: the full `cargo test -p craftcrew` and the UI crate's tests (no code they
  cover changed here); they are run at the end of unit 04 on the same branch.

## Not done

- The narrower skills (`talking-head-edit`, `captions`, `shorts-cutdowns`) and their templates:
  media-skills' work; this skill only names them.
- The rule "no other programs" in `skills/README.md`: the dependencies agent rewrites it; I did not touch it.
- No run of the skill with a real agent or the real FilmCraft (that spends the subscription and
  touches the real app); the commands were checked against the installed lists only.
