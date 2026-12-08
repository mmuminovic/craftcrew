---
name: video-editing
description: For footage, a podcast, a talking-head take, a screen recording or a finished video to edit, shorten, caption, reformat, clean, grade or check - in FilmCraft, with the mechanical jobs (a lossless cut, joining, loudness) and every check of a file by CraftCrew's media tools. Not for making an ad.
---

# Video editing

The user already has the footage. Your job is to make it shorter, clearer and right for where it
goes, without changing what was said or shown. Three rules hold for every job here:

- **The source is never changed.** Every file the user gave stays as it is: you import it, cut it
  in a project of your own and export new files into the results folder (`workspace_info`).
- **Show the cut before you make it.** What goes and what stays is a table the user can read
  (`cut-list.md`), with times and the words at each cut, before anything is removed.
- **Measure, do not trust.** A finished file is right when a measurement says so (its size, rate,
  length, loudness), not when the export settings said so.

Narrower jobs have their own skills; when the session has one of them, follow it for that part
and come back here for the rest: `talking-head-edit` (choosing takes of a person speaking to the
camera), `captions` (caption pages, emphasis and placement), `shorts-cutdowns` (many short posts
from one long video), `broll-cutaways` (covering a cut with another shot), `voice-over` (a narrator
CraftCrew speaks), `music-for-video` (music made for the cut), `social-formats` (each platform's
sizes and safe areas).

## 1. Look before you cut

1. **What the files are.** `media_tools` lists CraftCrew's media tools with their arguments; run
   the one named `probe` on every source with `media_run`: frame size, frame rate, length, codecs,
   sound channels. A phone video is often stored on its side, a screen recording has a variable
   frame rate, a podcast has two speakers on two channels: you need to know before the sequence
   exists. The tool `look` gives you frames or a contact sheet of a file, to see what is in it
   without opening it.
2. **What the user wants**, in `edit-plan.md`: the sources (a row each: file, length, size, rate,
   sound), the goal (who watches, where, how long), the deliveries (a row each from
   [reference.md](reference.md) › Platforms), and what you will do in which order. An unknown that
   changes the work (the length, the platform, whether captions are burned in) is an ASSUMPTION
   line the user can correct.
3. **The project.** In FilmCraft (check every command and its parameters with `app_commands` for
   the installed version first; run them with `app_execute`): `file.newProject` with `name`,
   `file.import` with `paths`, then `media.status` (every file online) and `media.colorInfo` with
   `item` (HDR or log footage needs its input transform before any grade, › Grade). A sequence
   from the main source keeps its size and rate: `file.newSequence` with `name` and `fromItem`.
   A delivery of another shape gets its own sequence later (› Another format).
4. **Heavy sources** (4K, long recordings, high bit rates): `media.createProxies` with `items` and
   `preset: "h264_half"`; you cut on the proxies and the export uses the originals.
5. **The words.** For anything with speech: the tool `transcribe` with the recording's `path`
   (and `language` when you know it) writes an `.srt`, a `.words.json` (every word with
   `start_ms` and `end_ms`) and a `.txt` into the assets folder, with the speech model on this
   computer and without an app; read the `.txt` first. Give FilmCraft the same words:
   `transcript.set` with `item` (the clip's id in `project.inspect`) and `transcript` (the path
   of the `.words.json`; the hub sends the words in FilmCraft's ticks), then `transcript.inspect`
   shows them on the timeline and the transcript commands of › Shorten and clean work on them.
   FilmCraft's own `transcript.generate` with `items` and `language` does the same when
   `transcript.models` shows a speech model there. When `transcribe` says the speech model is
   missing, tell the user what it says (they install it in Settings › Media tools):
   `transcript.downloadModel` is a download the user decides on too. The transcript is your map:
   every cut below is found in it.

## 2. In the app or with a media tool

Judgment belongs in FilmCraft; arithmetic belongs to the media tools. A media tool does one
mechanical job on files, fast, without opening a project.

| The job | Where |
|---|---|
| Choosing takes, cutting on words, rhythm, covering a cut, captions and their style, the grade, the mix | FilmCraft |
| A trim without re-encoding (the picture is not touched), joining files of the same kind, another container | a media tool |
| A finished video into another size or shape with no shot-by-shot choice (padding, a blurred background, scaling down) | a media tool |
| The loudness of a finished file brought to a target; the sound taken out of a video | a media tool |
| A GIF, a contact sheet, single frames of a file | a media tool |
| **Every check of a finished file**: size, rate, length, codecs, loudness, true peak, black or silent stretches | a media tool (`probe`, `check`, `look`) |

Call `media_tools` once to see which tools this computer has and what each takes; a tool that is
not listed is not installed, and the answer says what the user can install. Run one with
`media_run` (`tool`, `arguments`). A media tool writes a new file into the results or assets
folder and never over its source.

## 3. Recipes

### Shorten and clean a recording

1. Read the transcript end to end and write `cut-list.md`: a row for every stretch that goes
   (from, to, the words before and after the cut, why: off-topic, a repeated take, a false start,
   a long pause). Keep the later of two takes of the same sentence unless the earlier is clearly
   better. `transcript.search` with `query` finds a phrase; `markers.add` with `name` marks a
   place you want the user to look at. **Stop here in the phase `plan`**: nothing is cut yet.
2. Pauses: `transcript.removePauses` with `minSeconds` (start at 0.6: shorter pauses are breath)
   and `keepSeconds` (0.2, so a sentence still lands). Fillers: `transcript.removeFillers` with
   `fillers` (the words this speaker really uses, in the recording's language). Both ripple: the
   timeline closes up.
3. The stretches of the cut list: `transcript.select` with `from` and `to` (word ids from
   `transcript.inspect`), then `transcript.extract` (removes them and closes the gap). On the
   timeline instead: `timeline.razor` with `time` at both ends and `edit.rippleDelete` with
   `clips`; a few frames either way with `timeline.trim` (`clip`, `edge`, `mode: "ripple"`,
   `deltaFrames`).
4. Every cut in speech lands between words: the in point 0.10–0.15 s before the first word, the
   out point 0.20–0.30 s after the last, and a short audio fade on the cut
   (`sequence.applyAudioTransition` with `clip`, `effect: "constant_power"`, `frames` 2–4) so no
   breath is chopped.
5. A cut inside one shot of a face is a jump. Choose one for each: leave it (fine for a fast,
   informal video), cover it with a cutaway (skill `broll-cutaways`), or change the frame size
   across the cut: `effects.setParam` with `clip`, `effect: "motion"`, `param: "scale"`, 110–120
   on one side. Never more than about three size changes a minute, and never a dissolve on a jump.
6. Let the sound lead where two shots meet: `timeline.roll` with `left`, `right`, `deltaFrames`
   and `followLinks: false` moves only the picture's edit, so the next voice starts under the last
   picture (a J-cut) or the last voice runs over the next picture (an L-cut). Kinds of cuts and
   when each fits: [reference.md](reference.md) › Cuts.

### Captions

1. From the transcript: `transcript.createCaptions` with `maxChars` (32 for vertical, 42 for
   horizontal), `lines` (1 or 2), `minSeconds: 1.0` and `maxSeconds: 3.5`. From a file the user
   has: `captions.import` with `path`. From several narrated clips: the tool `captions_merge`
   makes their `.srt` files one, then import that.
2. Read every caption against the sound (`captions.list`): names, numbers, the product's name.
   Fix with `captions.setText`; move an edge with `captions.setTimes`.
3. Style once per sequence: `captions.setStyle` with `track`, `font`, `size`, `color`, `outline`
   or `background`, `anchor: "bottom"` and `margin` clear of the platform's buttons (skill
   `social-formats`; the font from the skill `typography`).
4. Deliver both ways unless the user says otherwise: burned in (`burnCaptions: true` on the
   export) for feeds that play muted, and a side file for platforms that take one:
   `captions.export` with `path` and `format: "srt"`, or `captionSidecar: "srt"` on the export.

### Another format

- **No choice to make** (a 16:9 video onto a 9:16 canvas with a blurred copy behind it, a 4K
  master down to 1080p, a square from the middle): a media tool does it from the finished file.
- **The subject must stay in the frame**: a sequence of the new shape (`file.newSequence` with
  `width`, `height`, `fps`), the video placed on it (`timeline.place` with `item`), its shots
  found again when it is one flat file (`clip.sceneEditDetection` with `clips` and
  `applyCuts: true`), each shot filled (`clip.fillFrame`) and moved onto its subject
  (`effects.setParam` with `effect: "motion"`, `param: "position"`). Never stretched; text that
  was burned into the source and would be cut off means that shot gets the blurred background
  instead. Captions and titles are laid out again inside the new safe area.

### Sound

1. Say what each clip is: `essentialSound.setType` with `clips` and `type` (`"dialogue"`,
   `"music"`, `"sfx"`, `"ambience"`).
2. Speech: noise and hum only as much as needed (`essentialSound.set` with `key`
   `"repair.noise.on"` and `"repair.noise.amount"`, `"repair.humHz"`): too much sounds under
   water. Clips of one speaker to one level: `essentialSound.autoMatch` with `clips`; one clip
   that is far off: `clip.audioGain` with `mode: "normalizeMax"` and `db`.
3. Music under speech: `essentialSound.generateDucking` with the music `clips` writes the volume
   keyframes; how far it drops is `essentialSound.set` with `key: "ducking.reduceDb"` (12–18 dB
   under the voice). Between sentences the music comes back.
4. The program's loudness is set on the export: `loudnessLufs` (−14 for social and YouTube, −16
   for a podcast; [reference.md](reference.md) › Platforms). Then measure the file (› Export and check).
5. A recording that needs real repair (clipping, a room that rings, two microphones out of step)
   goes to SoundCraft: `file.import_video` with `path`, the work there, `file.bounce_mix` with
   `path`, and the bounced WAV back under the picture (`file.import`, `timeline.place` with
   `audioTrack`). Say what could not be repaired.

### Chapters

1. From the transcript, where the subject changes: `markers.addChapter` with `time` and `name`
   (two to five words, what the viewer gets, not "Part 2").
2. The first chapter is at 00:00, there are at least three, each at least 10 s.
3. `markers.exportCsv` with `path`, and `chapters.txt` in the results folder as lines of
   `MM:SS Title` (`H:MM:SS` past an hour), ready for the video's description.
4. A long recording delivered as one file per chapter: `file.exportMedia` once per chapter with
   `range: "custom"`, `startSeconds` and `endSeconds`; when nothing in the picture changes, a
   media tool cuts the finished master at those times without re-encoding instead.

### Grade

In this order, and stop as soon as it looks right: **correct** (each shot neutral and exposed),
**match** (the shots of one scene alike), **look** (one style over all of it).

1. Correct: log or HDR footage first gets its transform (`lumetri.setInputLut` with `clip` and
   `lut`; `sequence.settings` with `workingSpace` for an HDR delivery). Read `scopes.read` (the
   waveform for exposure, the vectorscope for skin) instead of judging a screenshot.
2. Match: `lumetri.applyMatch` with `clip` and `referenceTime` at a frame of the shot the others
   should follow (`faceDetection` stays on for people).
3. Look: `lumetri.applyPreset` with `name` (`lumetri.presets` lists them) or `lumetri.setLook`
   with a LUT the user gave (`lut.import`). One look for the whole video, mild: skin stays skin.
4. Compare a frame from the app (`file.exportFrame`) with the same frame of the exported file (a
   media tool): when the file is clearly lighter or darker, the color tagging is wrong, not the
   grade.

Rhythm (pacing, the beat grid, speed changes): [reference.md](reference.md) › Rhythm.

## 4. Export and check

- **A preview before the finals:** `file.exportMedia` with `path`, `format: "h264"` and
  `scale: 0.5` (and `burnCaptions: true` when there are captions). It renders several times faster
  and is what the user reviews.
- **The finals:** one `file.exportMedia` per delivery with `path`, `format`, and what its row in
  [reference.md](reference.md) › Platforms says (`width`, `height`, `fps`, `bitrateKbps`,
  `loudnessLufs`). Several at once: `export.queue.add` for each, then `export.queue.start`.
- **Send no `wait`** (never send `wait: true`). CraftCrew follows the export: the answer comes
  when the file is complete, for up to an hour. When the answer says the export is still running,
  wait for it with `app_wait` (`app: "filmcraft"` and the `job` or the `path` of the answer) and
  never start the same export a second time. A file that exists is not yet a finished file.
- **Check every finished file with the media tools**, and put the readings in the summary.
  Each is one `media_run`: the tool `probe` with `inputs` (frame size, rate, length, codecs: do
  they match the row?); the tool `check` with `input`, `platform` (the delivery's row, see
  [reference.md](reference.md) › Platforms) and `content: true` (loudness and true peak against
  the target, black, frozen and silent stretches, the first frame); the tool `look` (a frame at
  the start, the middle and the last second: no black first frame, captions inside the frame,
  nothing cut off). `check` answers with a row per reading, each PASS, WARN or FAIL with the
  value, what was expected and how to fix it: fix every FAIL and check the new file again; fix
  or explain a WARN (the `subtitles` row only says the file carries no subtitle track). When
  `media_tools` lists no tools, say that the file was not measured: never write a number nobody
  read.
- Save the project into the session's folder (`file.saveAs` with `path`): the user can open the
  cut and change it.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `plan` | `edit-plan.md` (sources as measured, goal, deliveries) and `cut-list.md` (what goes, with times and words); nothing is cut | the two files | every source is measured; every cut has its reason; the lengths add up to the target |
| `rough-cut` | the cut made in the project, a half-size preview (`scale: 0.5`) with draft captions and the rough sound, and a screenshot of the timeline | the preview MP4 | nothing said is changed in meaning; every cut lands between words; the length is within the target |
| `fixes` | the review's notes fixed; captions corrected and styled; sound cleaned, leveled and ducked; the grade; chapters | a new half-size preview of what changed | nothing from the review is open; captions match the words |
| `finals` | every delivery at full size, its side files (`.srt`, `chapters.txt`), the readings of each file, the project saved | the finished files and the table of readings | every file matches its row (size, rate, length, loudness) as measured |

## Checklist

- [ ] The sources are untouched; every result is a new file in the results folder.
- [ ] `cut-list.md` matches what was cut; no cut changes what the speaker meant.
- [ ] Every speech cut is between words, with a short audio fade; no chopped breath, no click.
- [ ] No jump cut left by accident: each is kept on purpose, covered, or resized.
- [ ] Captions match the words, stay inside the safe area and never cover a face.
- [ ] The voice is clear above the music everywhere; the music comes back between sentences.
- [ ] One look for the whole video; skin looks like skin; no shot visibly off from its neighbours.
- [ ] Each file measured with `media_run` (the media tools `probe` and `check` with its
      `platform` and `content: true`): size, rate and length as its platform's row; loudness
      within 1 LU of the target, true peak at most −1 dBTP; no black frame at the start, no
      silence at the end; no FAIL left.
- [ ] The preview was looked at, frame by frame at the cuts, before the finals were exported.

## Names

- `edit-plan.md`, `cut-list.md`, `chapters.txt` in the session's folder.
- Previews: `<name>_preview_v<n>.mp4`; finals: `<name>_<platform>_<width>x<height>.mp4`; captions
  `<name>_<language>.srt`; the project `<name>.fcproj`. A new version is a new file, never over
  an older one.

## At the end

A table: delivery, file, size, rate, length, loudness and true peak as measured; how much shorter
the cut is than the source and what went; what you assumed; what could not be fixed in the sound
or the picture and what material would fix it.
