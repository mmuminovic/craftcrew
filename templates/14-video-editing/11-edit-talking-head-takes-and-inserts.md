---
name: Talking head from several takes, with inserts
category: Video editing
description: A raw recording of someone talking to the camera, with repeated takes: the best take chosen per sentence from the transcript, the cut list approved before anything is cut, jump cuts hidden by a change of shot size, then keywords, full-frame graphics and cutaways where a line needs a picture, a name strap, captions and a leveled voice, in FilmCraft.
skills: talking-head-edit, broll-cutaways, captions, lower-thirds
plan_first: true
---
Edit the raw recording `{{SOURCE_VIDEO}}` of `{{SPEAKER}}` into a finished video of about `{{TARGET_LENGTH}}` for `{{PLATFORM}}`, in FilmCraft. Use the talking-head-edit skill for choosing takes, where the cuts go, the jump cuts and the choice between speaker, overlay and cover; broll-cutaways for the cutaways; lower-thirds for the name strap; captions for the captions. The recording itself is never changed, and nothing the speaker did not say is put on screen.

## Inputs

- `{{SOURCE_VIDEO}}` — the raw recording, one file or several (required). Measured from the file.
- `{{SPEAKER}}` — the name and role as they are written, for the strap (optional; without them no strap).
- `{{SCRIPT}}` — the script or the points the speaker worked from (optional; default: the sentences are numbered from the transcript).
- `{{KEY_MESSAGE}}` — the one thing the viewer must keep (optional; default: from the transcript).
- `{{TARGET_LENGTH}}` — the length wanted (default: what the chosen takes give).
- `{{PLATFORM}}` — where it is published (default: the source's shape and size).
- `{{LANGUAGE}}` — of the speech and the captions (default: detected).
- `{{BODY_FONT}}`, `{{HEADLINE_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — the user's own cutaway footage, screenshots and pictures (optional; without it covers are graphics built from the speaker's words).
  - `facts.txt` — names and numbers that may be shown on screen (optional).
  - `brand/` — fonts, colors, the logo; `music/` — a track the user has the rights to (optional).

## Deliverables

1. `cuts.md` — the recording as measured, the take table (every sentence, every take of it, the one chosen and why), the cut list (in, out, the quoted first and last words, lengths), and the treatment table (speaker, overlay or cover per line, with the source of each picture).
2. `{{SLUG}}_edit_<length>s_<width>x<height>.mp4` with captions burned in, `{{SLUG}}_<language>.srt` and a poster frame.
3. Half-size previews of the rough cut and of the picture pass; a frame on each side of every join.
4. The saved FilmCraft project with the untouched `raw` sequence and the `cut` sequence; `review.md`.

## Phases

1. **Cut list** — the recording measured and transcribed, `cuts.md` with the take table and the cut list; nothing cut; review: the chosen takes and what is left out.
2. **Rough cut** — the cut built from the approved list, a half-size preview and a frame on each side of every join; review: the preview and the cut's transcript.
3. **Picture** — the joins hidden, the treatment table, overlays, covers and cutaways placed, the strap, the voice leveled; review: one frame per change of treatment and a new preview.
4. **Finals** — captions, music when given, the full-size export, the poster frame, `review.md`; review: the finished file.

## Craft rules

- One chosen take per sentence; a run of sentences said in one breath stays one piece. Later takes win over earlier ones, all else equal.
- Every cut falls between words, with a breath of about 0.2 s left between sentences; pauses under half a second are the speaker's rhythm and stay.
- A jump cut is hidden by a change of shot size or by a cutaway over the join; almost every cut is a plain hard cut.
- It opens on the speaker and closes on the speaker; no stretch of speaker alone longer than about 8 s, and the speaker returns for at least 2 s between covers.
- Words on screen are words the speaker says, or names and numbers from `facts.txt`; never an invented figure, claim or quote.
- Overlays stay off the face; one idea on screen at a time.
- The meaning never changes: no cut joins halves of different sentences into a claim that was not made.

## Checks

- The cut's transcript read from start to end: no phrase twice, no clipped word, every sentence of the cut list present in order.
- A frame on each side of every join: the eyes on the same line, no flash frame; each join listened to 1 s either side.
- The treatment table against the timeline: it opens and closes on the speaker; covers and cutaways together are 20–35 % of the length.
- Every word and number on screen found in the transcript or `facts.txt`.
- The strap: spelled as `{{SPEAKER}}`, clear of the captions, on screen at the first sentence.
- The final measured: the planned size, the source's frame rate, the cut's length to the frame, about −14 LUFS, true peak at most −1 dBTP; captions read against the sound.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
