---
schema_version: 1
iteration: 1
intent: initial
summary: "Video and audio audit: the apps can do most editing jobs, but long exports break at 55 s, no skill edits existing footage, nothing can check a finished file, and the narrator has one real bug and several gaps."
created_at: 2026-12-07T23:55:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Read the ArtCraft sources for FilmCraft 0.20.1, EffectCraft 0.25.1 and SoundCraft 0.20.1: ~/Desktop/experiments does not exist on this computer"
  - "Measure a real long export through the control channel to confirm VID-01 in the running apps"
  - "One live Edge TTS call to check word boundaries for bs-BA voices and the 96 kbit/s format"
---

# Audit: video and audio editing from start to finish

## Summary

The three video apps are stronger than CraftCrew's skills and docs say. FilmCraft 0.20.1 already has
transcription, pause and filler removal, captions from a transcript, scene detection, proxies, noise
repair, ducking, loudness on export and GIF. All 96 command ids the video skills and templates name
exist in the installed versions. The weak points are around the apps, not in them.

- **Long exports break.** CraftCrew waits 55 s for a reply and follows jobs only for PhotoCraft. Every
  video skill and the `transfer` adapter send `wait: true`, so a longer export or render comes back as
  "may have been carried out" while it is still running.
- **No skill edits existing footage.** All nine video skills make ads. "Trim this recording, remove the
  silences, caption it, make it 9:16" has no how-to.
- **Nothing can check a finished file.** 82 of 165 video templates ask for a measured loudness and true
  peak; no tool can measure them on the exported video, nor its codec, frame rate or length.
- **The narrator** is careful code with 56 tests, but has one real bug (a stale process id is signalled),
  makes a WAV only on macOS, throws the word timings away after writing the SRT, and writes subtitles
  that can last 250 ms.
- **Transcription exists only inside FilmCraft**, and its speech model is not downloaded on this
  computer. `whisper-cli` 1.9.6 is installed and unused.
- **The window** shows a video as a coloured "MP4" tile: no poster frame, no length, no render progress.
- **`docs/APPS.md` is 8 to 9 releases behind** for all three apps.

ffmpeg would do about half of the jobs in the matrix faster or more reliably. It has to reach agents as
hub tools: Claude runs with Bash disallowed in Standard mode (`crates/agents/src/permissions.rs:111`).

## What works well

- **Command accuracy.** A script compared every backticked command id in the 9 skills and 165 templates
  with the headless lists of the installed CLIs (`filmcraft-cli` 0.20.1: 718 commands, `effectcraft-cli`
  0.25.1: 766, `soundcraft-cli` 0.20.1: 483). 96 ids belong to the video apps and all 96 exist. The other
  26 belong to PhotoCraft, FigCraft and VectorCraft (not checked here).
- **Skills already use FilmCraft's transcript** where it matters: `skills/broll-cutaways/SKILL.md:50-56`
  (words with times, cuts never mid-word) and `skills/ugc-video/SKILL.md:138-148` (fillers, pauses,
  captions). `skills/ai-commercial/SKILL.md:150-152` and `skills/ugc-video/SKILL.md:152-160` name
  `essentialSound.generateDucking` and `loudnessLufs: -14`.
- **Phases with a cheap preview before the finals** in every video skill (`skills/README.md:27-34`).
- **The narrator's key handling**: the key reaches `curl` only on stdin (`crates/tts/src/elevenlabs.rs:218-240`),
  is redacted from errors (`:263-266`) and never reaches an agent.
- **`narrate` never writes over a file** (`crates/daemon/src/narration.rs:641-649`, `create_new` at `:654-661`)
  and checks its arguments before anything is spoken (`crates/core/src/hub.rs:660-699`).
- **Errors written for the agent** say what to tell the user and what to do instead
  (`crates/daemon/src/narration.rs:112-146`).
- **Edge TTS details**: long text is split at sentence ends (`crates/tts/src/edge.rs:497-530`), a 403 is
  retried once with Microsoft's clock (`:233-251`), every turn has a deadline (`:186`, `:333-349`).
- **WAV parsing never panics** on bad input (`crates/tts/src/audio.rs:59-93`, test `bad_files_never_panic`).
- **Transport rule**: a change is never sent twice after an error (`crates/craft/src/control.rs:144-166`).

## Matrix of video jobs

"ffmpeg" marks jobs it would do faster or more reliably. Commands are from the installed versions' lists.

| Job | How today (app, command, skill) | What is missing | ffmpeg |
|---|---|---|---|
| Cut and shorten | FilmCraft `timeline.razor`, `timeline.trim`, `edit.rippleDelete`, `timeline.place {sourceIn, duration}`; only inside ad skills (`ai-commercial` step 5) | no editing skill; every trim is a re-encode through an export; long exports hit VID-01 | **yes**: a lossless trim in seconds |
| Join clips | FilmCraft `timeline.place {items: […]}` back to back | no skill; nothing about mixed sizes and frame rates | **yes** for clips of one format |
| Remove silence | FilmCraft `transcript.removePauses {minSeconds, keepSeconds}`, `transcript.removeFillers` (`ugc-video`); SoundCraft `edit.strip_silence` (sound only) | needs the speech model (not downloaded here); nothing for silence without speech | **partly**: `silencedetect` finds the ranges with no model |
| Captions from a transcript | FilmCraft `transcript.generate` → `transcript.createCaptions` → `captions.setStyle` → `burnCaptions` or `captionSidecar` (`ugc-video`, `broll-cutaways`) | model download needs an approval; `whisper-base` is weak for Bosnian; EffectCraft has no caption or transcript command (0 found); no word-by-word captions | **partly**: whisper.cpp for the words, `subtitles` for a quick burn-in |
| 16:9 → 9:16, 1:1, 4:5 | a sequence per format, `clip.fillFrame`, `effects.setParam {effect: "motion"}` shot by shot, a blurred copy behind (`promo-video` Build) | by hand per shot; no auto-reframe command (0 found); no "just reformat this video" recipe | **yes** for crop, pad and blurred fill; subject-aware reframing stays in FilmCraft |
| Speed | FilmCraft `clip.speedDuration {speed, reverse, maintainPitch, interpolation}` (`ai-commercial`) | the only speed command; no keyframed ramp found, though skills ask for speed ramps | **yes** for a constant speed |
| Colour, HDR → SDR | FilmCraft `lumetri.applyMatch`, `applyPreset`, `setLook`, `setInputLut`, `lut.import`, `media.colorInfo`, `sequence.settings {workingSpace}` | 0 skills or templates mention HDR; phone footage is often HLG | **yes**: ffprobe detects the transfer, `zscale` + `tonemap` converts |
| Clean the sound | FilmCraft `essentialSound.setType`, `essentialSound.set` (`repair.noise.*`, `repair.humHz`, `clarity.eqPreset`); SoundCraft inserts | 0 skills or templates use the repair keys; the agent cannot hear the result | **yes**: `afftdn`, `arnndn`, `deesser`, measurable before and after |
| Loudness per platform | FilmCraft `file.exportMedia {loudnessLufs}`, `essentialSound.autoMatch {target}`, `clip.audioGain`; SoundCraft's bounce reply gives LUFS and true peak | `promo-video`, `broll-cutaways`, `spec-ad` exports pass no `loudnessLufs`; one target (−14) for every platform; no measurement of the finished file (VID-03) | **yes**: two-pass `loudnorm` and `ebur128` |
| Music under speech | FilmCraft `essentialSound.generateDucking` (`ai-commercial`, `ugc-video`); SoundCraft by hand (`music-for-video` step 6) | `voice-over` and `promo-video` say "find the commands" instead of naming it; cannot be verified | **partly**: `sidechaincompress` for a final mixdown |
| Titles, lower thirds | FilmCraft `graphics.newText`, `graphics.template.list/apply/set`; EffectCraft text animators | 0 skills or templates use `graphics.template.*`; no lower-third recipe | no |
| B-roll | skill `broll-cutaways` and 15 templates | depends on the transcript model | no |
| Transitions | FilmCraft `sequence.applyVideoTransition`, `applyAudioTransition`; EffectCraft | skills say "find them with `app_commands`" | no |
| Logo, watermark | FilmCraft `graphics.newFromFile {path}` (`ai-commercial` step 5) | no recipe for a watermark over a whole video or a batch | **yes**: one `overlay` pass, batchable |
| Export per platform | FilmCraft `file.exportMedia` (`format`, `bitrateKbps`, `crf`, `h264Profile`, `fps`, `hardwareEncoding`), `export.presets.list`, `export.queue.add`; skill `social-formats` | skills pass only `format`; one generic line of specs (`skills/social-formats/reference.md:52-53`); long exports hit VID-01 | **yes**: one master, then a transcode per platform |
| Check before delivery | frames (`file.exportFrame`, `comp.saveFrameAs`), skill `creative-review` | nothing technical: codec, fps, length, audio present, loudness, black or frozen frames, file size | **yes**: the only way today |
| Proxy, cheap preview | FilmCraft `exportMedia {scale: 0.5}` (`broll-cutaways:78`), `media.createProxies`; EffectCraft `resolution: "half"` (`spec-ad/reference.md:83-85`) | `promo-video`, `ugc-video`, `ai-commercial` say "half resolution" without the parameter; 0 skills use proxies | **yes**: proxies and contact sheets |
| GIF | FilmCraft and EffectCraft `format: gif` | no skill; no control of palette and size | **yes**: `palettegen` gives far smaller files |

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| VID-01 | high | bug | `crates/craft/src/control.rs:33`, `:98`, `:147-166`, `:314-318`; `crates/craft/src/catalog.rs:251` (test `:780-781`: only PhotoCraft has `jobs`); `crates/craft/src/adapters.rs:381`, `:431` | The reply deadline is 55 s and jobs are followed only for PhotoCraft. FilmCraft, EffectCraft and SoundCraft get `MaybeApplied … no reply for 55 s … the operation may have been carried out` for any export or render that takes longer, while it keeps running. The skills ask for exactly that: `wait: true` in `skills/promo-video/SKILL.md:169`, `broll-cutaways/SKILL.md:78`, `ai-commercial/SKILL.md:152`, `ugc-video/SKILL.md:160`, `spec-ad/reference.md:85`; `jobs.list` is named in 0 skills. Followed jobs stop after 600 s (`control.rs:35`). | Follow jobs for the video apps: FilmCraft with `wait: false` and `jobs.list`, EffectCraft `renderQueue.render {wait: false}` and `renderQueue.list`; a longer job limit; progress events; fix the skills. | M |
| VID-02 | high | gap | `skills/` (9 video skills, all ad-making); `skills/README.md:15-21` | No skill edits existing footage. Counted in skills and templates: `sceneEditDetection` 0, `createProxies` 0, `captionSidecar` 0, `graphics.template` 0, `essentialSound.set` / `repair.` 0, HDR 0, `hardwareEncoding` 0. An agent asked to "cut this recording" has only `app_commands`. | A `video-editing` skill with a recipe per job of the matrix, and templates. | M |
| VID-03 | high | gap | no tool; `skills/promo-video/SKILL.md:238` ("MP4 H.264, 30 fps, AAC"); 82 templates with LUFS, 62 with true peak (e.g. `templates/01-spec-ad/16-spec-fashion-runway-looks.md:73`, `:91`) | Nothing measures a finished file. FilmCraft and EffectCraft have no loudness or probe command (search for `loud\|lufs\|meter\|probe`: FilmCraft only `essentialSound.autoMatch` and `sequence.normalizeMixTrack`, EffectCraft 0). SoundCraft reports loudness only for its own bounce. Agents report numbers nobody measured. | A read-only hub tool `media_probe` (ffprobe, `ebur128`, `blackdetect`, `freezedetect`). | M |
| VID-04 | medium | bug | `crates/daemon/src/narration.rs:749-771`; `crates/daemon/src/lib.rs:259`; `crates/agents/src/spawn.rs:98-111` | The preview's process id stays in `State.preview` after `afplay` exits (the wait thread at `:762-764` does not clear it). The next preview, `tts.preview_stop` and the daemon stopping send SIGTERM to the **process group** of that old id. After the system reuses the id for a group leader (CraftCrew starts apps and agents as group leaders), that process is terminated. Rare, but it can close an app with unsaved work. | Clear the slot when the child ends, only if it still holds that id; or keep the `Child` and `try_wait` before signalling. | S |
| VID-05 | medium | gap | `crates/tts/src/audio.rs:105-125`; `crates/daemon/src/narration.rs:606-617`, `:749-752`; `docs/ARCHITECTURE.md` › Platforms ("Voice preview, WAV … not there") | A WAV and a preview exist only on macOS. On Linux `/usr/bin/afconvert` fails, on Windows it is refused: the Edge narration stays a 48 kbit/s MP3 and its length is an estimate (`bytes / 6`). The skills and `narrate`'s description promise a WAV. | Convert with ffmpeg when it is found (any platform), then `afconvert`, then keep the MP3; play previews with `ffplay` or the system player. | S |
| VID-06 | medium | gap | `crates/daemon/src/narration.rs:619-627`; `crates/proto/src/ipc.rs:1824-1836`; `crates/core/src/hub.rs:490-496` | The word timings are dropped once the SRT is written: `Said` and `narrate`'s answer carry none. `promo-video` step 7 asks for text "word by word … on the spoken word", which needs them. For a whole cut the agent must shift and renumber every clip's SRT by hand (`skills/voice-over/SKILL.md:81-83`). | Write `<name>.words.json`; a hub tool that merges clip SRTs at given start times. | S |
| VID-07 | medium | ux | `crates/tts/src/srt.rs:30-47`, `:53`; test `sentences_end_subtitles` (`:125-133`) | A subtitle ends with its last word and has no shortest time: the test's own expected output has "Yes!" on screen from 00:00:01,800 to 00:00:02,050 (250 ms). Every subtitle is one line of 42 characters, so fast speech gives many very short ones. | A shortest time (about 1 s, or until the next one starts), a short linger, optionally two lines. | S |
| VID-08 | medium | docs | `docs/APPS.md:20-23`, § FilmCraft (`:2096`), § EffectCraft (`:1853`), § SoundCraft (`:2423`) | The doc describes FilmCraft 0.12.0 (token: 0.15.0), EffectCraft 0.16.0 and SoundCraft 0.12.1. Installed: 0.20.1, 0.25.1, 0.20.1 (`defaults read …/Info CFBundleShortVersionString`). Not in the doc: `transcript.*` as a feature, `essentialSound.*`, `media.createProxies`, `clip.sceneEditDetection`, FilmCraft's own `tts.*`, `exportMedia`'s `scale`, `loudnessLufs`, `captionSidecar`, SoundCraft `edit.strip_silence`, EffectCraft `jobs.wait`. | Refresh the three sections from the installed CLIs' lists and the release notes. | M |
| VID-09 | medium | security | `crates/core/src/policy.rs:500`, `:510-512`; `crates/craft/src/capabilities.rs:119`, `:404-432` | FilmCraft `export.queue.add {path}` and `export.quick {path}` write media files, but their last segments (`add`, `quick`) match no writing word and they are not in the documented list, so their `path` is never checked: an existing file outside `~/CraftCrew` can be written over without an approval. `file.exportMedia` is covered. Read from the code; not run. | Add both to `FILMCRAFT` as `Overwrite`; a test in `policy.rs`. | S |
| VID-10 | medium | ux | `crates/ui-egui/src/kit.rs:881`; `crates/ui-egui/src/thumbs.rs:1-2` (PNG only); `AgentEvent` in `crates/proto/src/lib.rs` (no progress event) | The window shows a video as a coloured tile labelled "MP4": no poster frame, length, size or frame rate, no way to play it, no render progress, no shot list. The tile also matches an extension `filmcraft` that no file has; the projects are `.fcproj`, `.ecproj`, `.scraft`. | Poster frames and a length badge, an Open button, a progress row for running exports, the real project extensions. | M |
| VID-11 | medium | gap | `crates/core/src/runner.rs:633-639` | `APP_NOTES` has a note for PhotoCraft only. An agent without a video skill is not told that FilmCraft opens a blocking file dialog when a path is missing (`docs/APPS.md` § FilmCraft › Notes), that times are ticks, that exports are jobs, or that SoundCraft must never use the microphone. | Notes for FilmCraft, EffectCraft and SoundCraft. | S |
| VID-12 | medium | gap | FilmCraft `transcript.*`; `crates/craft/src/capabilities.rs:430`; `~/Library/Application Support/FilmCraft/preferences.json` (`"whisperModel": "whisper-base"`, no model folder beside it) | Speech to text exists only inside FilmCraft, needs an open project, and its model is not downloaded here; the download is a risky action (`Code`). `whisper-base` is weak for Bosnian, Serbian and Croatian. EffectCraft and SoundCraft have nothing. `whisper-cli` 1.9.6 is installed (`/opt/homebrew/bin/whisper-cli`) and unused; no `ggml-*.bin` model was found in the usual folders. | A hub tool `transcribe` (see Proposed tasks, 4). | M |
| VID-13 | low | ux | `skills/voice-over/SKILL.md:52-53`, `:108-112`; `skills/broll-cutaways/SKILL.md:56` | Steps the agent cannot do: "Listen to it in the editor", "the voice is clearly above the music", "Captions match what is heard", "a pause … you can hear". It has no ears. | With `transcribe` and `media_probe`: transcribe the narration and compare it with the script; measure voice and music levels. | S |
| VID-14 | low | debt | `crates/tts/src/edge.rs:41-43`; `crates/daemon/src/narration.rs:37` | Edge speaks at 24 kHz, 48 kbit/s mono MP3: thin for an ad's voice. `MP3_BYTES_PER_MS = 6` is written in two files, so another format silently breaks the length and the word offsets. | One constant next to the format; try the 96 kbit/s format (see Not verified). | S |
| VID-15 | low | bug | `crates/tts/src/edge.rs:163-181`; `crates/tts/src/elevenlabs.rs:140-166`; `crates/core/src/config.rs:679` | No retry after a passing network error. A long Edge text that fails on a later part throws the earlier parts away. ElevenLabs gets the whole text in one request (no splitting, 180 s), while `narration.max_chars` accepts up to 100 000. | One retry for a network error; split ElevenLabs text at sentence ends or cap it per model. | S |
| VID-16 | low | docs | `skills/README.md:15-21`; `crates/agents/src/permissions.rs:111` | The skills' rules forbid "other programs (ffmpeg, …)", which this round's plan reverses. Claude runs with `--disallowedTools Bash` in Standard mode, so a skill that tells the agent to run `ffmpeg` cannot work there. | Reword the rule: other programs only through hub tools. | S |

## Gaps toward the goal

- **Editing existing video is not a product feature yet.** CraftCrew makes ads from a brief well. It has
  no path for the commonest editing requests: a recording in, a tightened, captioned, reformatted,
  loudness-correct file out. The apps can do it; the skills, templates and the picker do not offer it.
- **Long-form is unreliable.** Everything is tuned for 6 to 60 s clips. A 10-minute export or a 3D render
  at full quality passes the 55 s deadline and the 600 s job limit.
- **No technical quality gate.** The agent looks at frames, but cannot prove codec, frame rate, length,
  loudness, or that the sound is there at all. This is where ffmpeg is needed most.
- **Speech to text is not CraftCrew's own.** A `transcribe` tool would serve captions, silence removal,
  b-roll timing, and a check of the narrator's pronunciation in every app. FilmCraft's `transcript.set`
  takes words with times, so CraftCrew's transcript can drive FilmCraft's pause removal and captions
  without FilmCraft's own model.
- **The narrator stops at the clip.** No whole-cut captions, no word timings, no WAV off macOS, no check
  of what was actually said.
- **The window gives no feel for video.** What the user needs there, in order: a poster frame and length
  per video, a button that plays it, a progress row while an export runs (with Cancel), then a shot list
  (rows from `script.md` or `storyboard.md` with a frame each). A timeline belongs to FilmCraft; CraftCrew
  should not rebuild it.
- **AI video** is another auditor's area; from this side, generated clips enter as files and then need
  exactly the missing tools above (probe, loudness, reformat, captions).

## Proposed tasks

Ordered by value. Sizes: S up to half a day, M one to two days, L more.

### 1. Follow long exports and renders as jobs (VID-01, VID-11)
- **Why:** the most likely failure of any real video task; it also blocks long-form work.
- **What:** in `ControlClient`, treat FilmCraft's job commands (`file.exportMedia`, `export.queue.add`,
  `export.quick`, `media.createProxies`, `clip.sceneEditDetection`, `tts.render`) as jobs: send
  `wait: false` even when the caller sent `true`, poll `jobs.list`. EffectCraft: `renderQueue.render
  {wait: false}`, then poll `renderQueue.list`. SoundCraft's bounce: the long reply deadline. A job limit
  from the settings (default 1 h for the video apps). A progress event per poll. `APP_NOTES` for the three
  apps. Remove `wait: true` from the five skill files and both adapters.
- **Files:** `crates/craft/src/{control,catalog,adapters}.rs`, `crates/testkit` (fake-craft jobs for the
  three apps), `crates/core/src/runner.rs`, `crates/proto/src/lib.rs` (progress event),
  `skills/{promo-video,broll-cutaways,ai-commercial,ugc-video}/SKILL.md`, `skills/spec-ad/reference.md`.
- **Acceptance:** a fake FilmCraft export of 70 s returns its result, not `MaybeApplied`; the same for a
  fake EffectCraft render; a job over the limit says how to follow it; progress events arrive; `cargo
  xtask ci` passes.
- **Size:** M. **Depends on:** nothing. **Parallel with:** 2, 4, 5; touches the same skill files as 3.

### 2. `media_probe`: check a finished file (VID-03, VID-13)
- **Why:** the checklists of 82 templates cannot be met today; it is the base of "check before delivery".
- **What:** a read-only hub tool `media_probe {path, checks?, target?}` that runs `ffprobe` and, when
  asked, `ebur128`, `blackdetect`, `freezedetect` and `silencedetect`. It answers container, video codec,
  profile, size, frame rate, length, bitrate, colour transfer (HDR or not), audio codec, rate, channels,
  integrated loudness, true peak, black and frozen ranges, silence at the head and tail, file size, and
  a pass or fail per line against a platform target. Allowed in Read mode. A clear message when ffmpeg is
  missing. Then name it in the video skills' checklists.
- **Files:** new `crates/core/src/media.rs` (arguments, parsing), new `crates/daemon/src/media.rs`,
  `crates/core/src/hub.rs`, `crates/daemon/src/{hub,doctor}.rs`, the video skills' checklists.
- **Acceptance:** tests with a stand-in `ffprobe` (as `CRAFTCREW_CURL` does for curl) cover a good file,
  a file with no sound, an HDR file and a missing tool; the tool is in `tools/list`; skills name it.
- **Size:** M. **Depends on:** how unit 11 finds ffmpeg (share one lookup). **Parallel with:** 1, 3, 5.

### 3. Skill `video-editing` and its templates (VID-02, VID-16)
- **Why:** turns the apps' existing features into something a user can ask for.
- **What:** `skills/video-editing/SKILL.md` and `reference.md`: one recipe per job of the matrix with the
  FilmCraft commands and their parameters, when to use the ffmpeg tools instead, a platform table
  (size, frame rate, bitrate, loudness, length limits), phases (`plan`, `rough-cut`, `fixes`, `finals`).
  A template folder with about ten jobs: podcast to shorts, talking head tightened and captioned,
  reformat a finished video, clean and level the sound, long recording to chapters. In the existing
  skills, name `scale: 0.5`, `loudnessLufs` and `essentialSound.generateDucking` where they only describe
  them. Reword the "no other programs" rule.
- **Files:** `skills/video-editing/*`, `crates/core/src/skills.rs` (`BUILTIN`, `COMPANIONS`),
  `templates/13-video-editing/*`, `templates/README.md`, `skills/README.md`, `skills/{promo-video,voice-over}/SKILL.md`.
- **Acceptance:** the skills test passes (frontmatter, tools, phases table); every command id exists in
  the installed lists (the check script is in the scratchpad, `video/check_cmds.py`); the picker lists
  the new templates.
- **Size:** M. **Depends on:** 1 and 2 for the wording (soft). **Parallel with:** 4, 5, 6.

### 4. `transcribe`: speech to text with whisper.cpp (VID-12)
- **Why:** captions, silence removal, b-roll timing and a pronunciation check, in every app.
- **What:** a hub tool `transcribe {path, language?, name?}`. ffmpeg makes a 16 kHz mono WAV; `whisper-cli
  -m <model> -l <lang|auto> -ojf -osrt -of <stem>` runs as a job with progress. It writes `<name>.srt`,
  `<name>.words.json` (the same shape as the narrator's, task 5) and `<name>.txt` into the assets folder.
  Settings `[transcription]`: `binary`, `model`, `language`. The model (`large-v3-turbo` by default, a
  smaller one as an option) is downloaded only after the user confirms, with its size shown; `doctor`
  reports binary and model. A helper turns the words into FilmCraft's `transcript.set` (ticks), so
  `transcript.removePauses` and `transcript.createCaptions` work from CraftCrew's transcript. Refused in
  Read mode. ffmpeg 9.1 here also has a `whisper` filter, as a one-binary fallback.
- **Files:** new `crates/daemon/src/transcribe.rs`, `crates/core/src/{hub,config}.rs`,
  `crates/daemon/src/{hub,doctor}.rs`, `crates/proto/src/ipc.rs`, `skills/{broll-cutaways,ugc-video,voice-over}/SKILL.md`.
- **Acceptance:** tests with a stand-in `whisper-cli` cover success, a missing model and a missing
  binary; the three files are written and never over older ones; the audit log has a `transcribe` entry.
- **Size:** M. **Depends on:** unit 11 (installing the model and ffmpeg). **Parallel with:** 1, 3, 5.

### 5. Narrator hardening (VID-04, 05, 06, 07, 14, 15)
- **Why:** one real bug, and the narrator's output is what every voiced video is built on.
- **What:** (a) clear the preview's process id when it ends; (b) convert MP3 with ffmpeg when found,
  then `afconvert`; previews off macOS; (c) write `<name>.words.json` and return its path; (d) a hub tool
  `captions_merge {clips: [{srt, at_s}], name}` that writes one renumbered SRT for a cut; (e) subtitles
  with a shortest time and a linger; (f) one retry for a network error; one constant for the MP3 rate.
- **Files:** `crates/daemon/src/narration.rs`, `crates/tts/src/{audio,srt,edge}.rs`,
  `crates/core/src/hub.rs`, `crates/proto/src/ipc.rs`, `skills/voice-over/SKILL.md`, `docs/ARCHITECTURE.md` › Narration.
- **Acceptance:** a test shows `stop_preview` signals nothing after the player ended; an SRT test shows
  no subtitle under 1 s unless the next one starts; `narrate` returns `words`; `captions_merge` is tested
  with two clips; the stand-in tools cover the ffmpeg and `afconvert` paths.
- **Size:** M. **Depends on:** nothing ((b) shares the ffmpeg lookup with 2). **Parallel with:** all.

### 6. Video in the window (VID-10)
- **Why:** the user cannot see what was made without leaving CraftCrew.
- **What:** poster frames for `mp4`, `mov`, `webm`, `gif` (made by the daemon with ffmpeg into the cache;
  the tile stays when ffmpeg is missing), a badge with length and size, Open (system player) and Reveal,
  a progress row with Cancel for running exports (from task 1's events), the real project extensions on
  tiles. A shot list from `script.md` can follow later.
- **Files:** `crates/ui-egui/src/{thumbs,kit,sessions_screen,task_detail}.rs`, a daemon method for
  thumbnails, `crates/proto/src/ipc.rs`, `egui_kittest` tests.
- **Acceptance:** a kittest shows a video card with its poster and length; a progress row appears on a
  progress event and goes when the job ends; a screenshot through `ui.screenshot` is in the report.
- **Size:** M. **Depends on:** 1 (progress), 2 (ffmpeg lookup); agree the layout with the UI auditor.
  **Parallel with:** 3, 4, 5.

### 7. Refresh `docs/APPS.md` for the video apps and close the export gap in the policy (VID-08, VID-09)
- **Why:** the doc is the source for skills and for the risk list; the policy gap lets a file be
  written over without an approval.
- **What:** update the three sections to 0.20.1 / 0.25.1 / 0.20.1 from the CLIs' command lists and the
  release notes; add `export.queue.add` and `export.quick` to `FILMCRAFT` as `Overwrite`; check the other
  new writers.
- **Files:** `docs/APPS.md`, `crates/craft/src/capabilities.rs`, `crates/core/src/policy.rs` (test).
- **Acceptance:** a policy test: `export.queue.add {path: <existing file outside ~/CraftCrew>}` asks for
  an approval; the doc names the installed versions and the new command groups.
- **Size:** M. **Depends on:** nothing. **Parallel with:** all; agree with the apps-core auditor.

### 8. Mechanical video jobs through ffmpeg tools (matrix rows marked "yes")
- **Why:** lossless trims, joins, reformat with a blurred fill, loudness, watermark, platform
  transcodes from one master, GIF, proxies and contact sheets take seconds and never fail on a dialog.
- **What:** the tools themselves belong to unit 11. From this area: the list of presets above, the rule
  that they are hub tools (not Bash), write only into the task's folders, never over a file, and run as
  jobs with progress.
- **Files:** unit 11 decides them; from this area only the video skills that will name the tools.
- **Acceptance:** each matrix row marked "yes" has a hub tool or preset that a video skill names; none
  writes over a file or outside the task's folders.
- **Size:** L. **Depends on:** unit 11, task 2. **Parallel with:** 3 to 7.

## Not verified

- **The ArtCraft sources.** `~/Desktop/experiments` does not exist on this computer (`ls` → "No such file
  or directory"). The control channels were judged from `docs/APPS.md` and from the headless command lists
  of the installed CLIs (`~/.craftcrew/bin/<app>/current/<app>-cli commands --json`), not from the code.
- **VID-01 in the running apps.** No app was started. The 55 s deadline and the missing job following
  are read from CraftCrew's code; that a `wait: true` export blocks past it comes from `docs/APPS.md`
  (§ FilmCraft › Connection limits, § EffectCraft › Risky actions › Other). The shape of `jobs.list` in
  FilmCraft 0.20.1 was not seen.
- **VID-09** is read from `write_targets` and the classifier; `cargo` was not run, so no test confirms it.
- **Edge TTS live.** No call was made. Not checked: whether bs-BA voices send word boundaries (without
  them there is no SRT), whether the service accepts `audio-24khz-96kbitrate-mono-mp3`, and whether the
  configured client version is still accepted.
- **ElevenLabs' character limits per model** (VID-15) are from memory, not from its documentation.
- **Where FilmCraft keeps its speech model.** The data folder has no model; the search for `ggml-*.bin`
  covered `~/Library`, `~/.cache`, `~/Documents` and Homebrew to depth 5 (a full-disk search was stopped).
- **Whether `file.exportMedia {loudnessLufs}` reports the measured loudness** in its result.
- **Real tasks' failure rates.** `~/.craftcrew/craftcrew.db` could not be opened read-only from here;
  `daemon.log` has no reply-timeout lines, but errors returned to agents are not logged there.
- **Linux and Windows.** The narrator's behaviour there is read from the code, not run.
- **What was run:** `<app>-cli --version` and `commands --json` for the three apps (headless, from
  `~/.craftcrew/bin`), `whisper-cli --help`, `ffmpeg -version`, `-filters`, `-encoders`, and once
  `/Applications/FilmCraft.app/Contents/MacOS/FilmCraft --version`, which printed `filmcraft 0.20.1` and
  exited without a window. Nothing else in `/Applications` was started; nothing was written outside the
  scratchpad (`/private/tmp/claude-501/s/181451958278/scratchpad/video/`).
