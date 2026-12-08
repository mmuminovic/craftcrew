---
name: Animatic (storyboard + temp voice in rhythm)
category: Storyboard & motion
description: Plays an approved storyboard in real time before anything is generated: the panels as stills in FilmCraft at their exact durations, a temporary narration from CraftCrew's narrator, a click track, and a timing table showing which lines do not fit. Half-resolution MP4 at the final video's length and format.
skills: storyboard, voice-over, promo-video
plan_first: false
---
Make an animatic of the approved storyboard `{{STORYBOARD}}` in FilmCraft: every panel as a still, exactly as long as the table says, with a gentle camera move, a temporary narration from CraftCrew's narrator placed line by line, a click track from SoundCraft and the panel number and duration burnt into the corner. It is a working version for judging pace, not the final video, and nothing is generated. Use the storyboard skill for the table, voice-over for the narration and promo-video for the timeline work.

## Inputs

- `{{STORYBOARD}}` — the approved `storyboard.md` and its sheet PNGs or key frames (required; default: `storyboard.md` and `storyboard/` in the session folder).
- `{{LENGTH}}`, format and fps — from the storyboard (default fps: 30).
- `{{BPM}}` — the tempo of the click (optional; default: from the storyboard's music cue, else 120 BPM).
- `{{NARRATOR_VOICE}}` — the narrator voice (optional; default: chosen per the voice-over skill).
- `{{LANGUAGE}}` — of the narration (default: the storyboard's).
- `{{SLUG}}` — the short name every file starts with (default: the storyboard's).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_animatic.fcproj` (the saved FilmCraft project) and the narration WAVs with their `.srt`.
3. `{{SLUG}}_animatic_<width>x<height>.mp4` — at half the final resolution (960×540 for 1920×1080, 540×960 for 1080×1920).
4. `{{SLUG}}_click_{{BPM}}bpm.wav` and the SoundCraft session it was bounced from.
5. `timing.md` — per panel: planned duration, narration length, difference, the nearest beat to its cut and the offset in frames; every panel whose line does not fit marked OVER with a shorter line proposed.
6. `storyboard.md` updated: OVER panels flagged in their status column; nothing else changed.

## Work plan

1. Read the storyboard. Write `brief.md`. If a panel has no picture (no sheet frame, no key frame), stop and list it.
2. Record the narration with the narrator sentence by sentence (skill voice-over); measure each WAV.
3. In SoundCraft, make a click on every beat at `{{BPM}}` for the whole length and bounce it as WAV.
4. In FilmCraft: place every panel's picture for exactly its duration (frames = seconds × fps), a slow push-in or pan per panel as written in its camera column, each narration line at the start of its panel, the click on an audio track, and the panel number and duration in a corner title. Find the commands with `app_commands` first.
5. Export the half-resolution MP4; write `timing.md`; flag OVER panels in `storyboard.md`.
6. Review against **Checks**, fix, save.

## Craft rules

- A line that does not fit its panel is never sped up and the panel is never stretched: mark it OVER and propose a shorter line at about 2.5 words a second.
- The camera move on a still is gentle (a few percent of scale over the panel), one move per panel, as the storyboard says.
- Cuts are compared with the click: a cut more than 2 frames off the nearest beat is noted in `timing.md`; at 30 fps one beat is 1,800 ÷ `{{BPM}}` frames (15 at 120 BPM, 18 at 100 BPM).
- Panel numbers and durations appear only in the animatic, never in a deliverable meant for publishing.
- The animatic changes no approved decision: proposals go into `timing.md`, not into the panels.

## Checks

- The timeline's length equals the storyboard's total, to the frame; each panel's length in frames equals its seconds × fps.
- Every narration line measured and compared; every OVER panel has a proposed line.
- The click starts on frame 0 and runs the whole length at `{{BPM}}`.
- Watch frames exported at every cut: the right picture, the corner title right, no black frame between panels.
- The MP4's resolution, fps and length read back from the file.
- Every exported video read with CraftCrew's media tools, the readings in the summary: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, the summary says the file was not measured, never a guessed number.
