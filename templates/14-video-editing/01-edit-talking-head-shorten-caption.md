---
name: Talking head shortened and captioned
category: Video editing
description: One person talking to the camera, recorded in one or several takes: shortens it in FilmCraft from its transcript (pauses, fillers, repeated takes, off-topic stretches), levels the voice, captions it and delivers it for one platform, with a cut list of what went and the finished file measured.
skills: video-editing, typography, social-formats
plan_first: false
---
Edit the recording `{{SOURCE_VIDEO}}` of `{{SPEAKER}}` talking to the camera into a tight video of about `{{TARGET_LENGTH}}` for `{{PLATFORM}}`, in FilmCraft: cut from the transcript, never changing what was meant, with the voice leveled and captions in `{{LANGUAGE}}`. Use the video-editing skill for the method and the checks, typography for the captions font and social-formats for the safe area.

## Inputs

- `{{SOURCE_VIDEO}}` — the recording, one file or several takes in order (required). Its size, frame rate and length are measured from the file.
- `{{SPEAKER}}` — who speaks, as the name is written (optional; used for captions and file names).
- `{{TARGET_LENGTH}}` — the length wanted (optional; default: what is left when pauses, fillers, repeats and off-topic stretches are gone).
- `{{PLATFORM}}` — where it is published (default: YouTube at the source's size).
- `{{LANGUAGE}}` — of the speech and the captions (default: detected from the recording).
- `{{KEY_MESSAGE}}` — the one thing the viewer must keep (optional; default: from the transcript). It decides what is off-topic.
- `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}` — the captions font and color (default: from `brand/`, else a plain sans-serif in white with an outline).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (fonts, colors, a logo), `music/` (a track the user has the rights to, optional).

## Deliverables

1. `edit-plan.md` — the source as measured, the goal, the delivery's row (size, rate, bit rate, loudness), ASSUMPTION and MISSING lines.
2. `cut-list.md` — every stretch removed: from, to, the words before and after the cut, the reason; the length before and after.
3. `{{SLUG}}_<platform>_<width>x<height>.mp4` with captions burned in, and `{{SLUG}}_<language>.srt`.
4. `{{SLUG}}_preview_v1.mp4` at half size, a screenshot of the timeline, and the saved FilmCraft project.
5. `review.md` — the checks below with the measured readings.

## Work plan

1. Measure the source with the media tools and write `edit-plan.md`. If the recording has no usable sound, or the speech cannot be transcribed (no speech model installed), stop here and say what is needed.
2. Project, import, a sequence from the source, proxies when the file is heavy; transcribe.
3. Read the whole transcript and write `cut-list.md`: repeated takes (keep the better one), false starts, off-topic stretches against `{{KEY_MESSAGE}}`, then pauses and fillers. Whole thoughts go before single words do.
4. Make the cuts as the skill's recipe does: pauses, fillers, then the listed stretches; every cut between words with a short audio fade.
5. Treat each jump cut on purpose: leave it, or change the frame size across it; no dissolves.
6. Sound: the voice as dialogue, noise and hum reduced only as needed, the clips matched in level; music, when given, ducked 12–18 dB under the voice.
7. Captions from the transcript, read against the sound and corrected (names, numbers), styled once inside the safe area.
8. Export the half-size preview, watch every cut in it, fix; then the final at the delivery's row, the `.srt`, and save the project.
9. Measure the final with the media tools, review against **Checks**, write `review.md`.

## Craft rules

- The meaning never changes: no cut joins two halves of different sentences into a claim the speaker did not make.
- The first sentence is the strongest one the recording has; a greeting and a warm-up are the first things to go.
- Keep a breath: a recording with every pause removed sounds like a machine. Pauses under 0.6 s stay.
- Captions are what was said, word for word, in short phrases; they never cover the face.
- The source's frame rate is kept.

## Checks

- `cut-list.md` matches the timeline: every listed stretch is gone, nothing else is.
- Every cut between words; no click and no chopped breath (listen to each, 1 s either side).
- The final's size, rate and codecs equal the delivery's row, measured; its length equals the timeline's to the frame.
- Loudness within 1 LU of the row's target, true peak at most −1 dBTP, measured.
- Frames at the start, the middle and the last second: a picture on the first frame, captions inside the frame, no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: reading, target, measured; and the length before and after.
