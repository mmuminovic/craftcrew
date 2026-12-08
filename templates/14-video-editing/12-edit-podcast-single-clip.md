---
name: One podcast moment as a clip (9:16 and 1:1)
category: Video editing
description: One moment the user has chosen from a podcast or interview recording, by its time or its words: snapped to whole sentences, tightened, framed on who speaks for 9:16 and 1:1, with a new first line on screen, a name strap, captions and the show's mark, cut in FilmCraft without touching the episode.
skills: shorts-cutdowns, captions, lower-thirds, social-formats
plan_first: false
---
Cut the moment `{{MOMENT}}` out of the episode `{{SOURCE_VIDEO}}` of `{{SHOW}}` as one clip in 9:16 and 1:1, in FilmCraft. Use the shorts-cutdowns skill for where the clip starts and ends, the first line and the reframing, captions for the captions, lower-thirds for the speaker's strap and social-formats for the safe areas. The episode itself is never changed.

## Inputs

- `{{SOURCE_VIDEO}}` — the episode's video, one file or one per camera (required). Measured from the file.
- `{{MOMENT}}` — the moment: its start and end time, or its first and last words (required).
- `{{SHOW}}` — the show's name as it is written (required).
- `{{SPEAKER}}` — who speaks in the moment, name and role as they are written (optional; without them no strap).
- `{{HOOK_LINE}}` — the new first line on screen (optional; default: proposed from the clip's own content and marked ASSUMPTION).
- `{{PLATFORM}}` — where the clip runs (default: Reels, Shorts and TikTok in one 9:16 file, and 1:1 for feeds).
- `{{LANGUAGE}}` — of the speech and captions (default: detected).
- `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/`.
- `{{SLUG}}` — the short name every file starts with (default: from the show's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (the show's logo, fonts, colors), `consent.txt` (the guest's agreement to clips, when the speaker is a guest).

## Deliverables

1. `clip.md` — the moment as asked and as cut (in, out, the difference and why), the first and last sentences quoted, the first line on screen, what was tightened.
2. `{{SLUG}}_clip_1080x1920.mp4` and `{{SLUG}}_clip_1080x1080.mp4` with captions burned in, `{{SLUG}}_clip_<language>.srt`, and a cover frame per shape.
3. Half-size previews, and the saved FilmCraft project with the episode's sequence untouched and one sequence per shape.
4. `post.md` — a title, a one-line description and the time in the episode the clip comes from; `review.md`.

## Work plan

1. Import the episode, make a locked sequence of it, measure it, transcribe the stretch around the moment (a minute before and after). If the speaker is a guest and there is no `consent.txt`, stop and say so.
2. Snap the moment to whole sentences from the word times: the first word's start minus 0.10–0.15 s, the last word's end plus about 0.3 s. If the first sentence needs what came before it, start one sentence later or list the problem and stop.
3. Build the 9:16 sequence from that piece; frame it on who speaks (the eyes in the upper third); for two speakers cut between a framing of each at the changes of speaker.
4. Tighten only where it drags: pauses over about a second and fillers, every cut between words.
5. The first line as text on screen for the first 2–3 s, the speaker's strap at their first sentence, captions as short pages, the show's mark small in a corner.
6. Build the 1:1 sequence from the same piece, framed and laid out again.
7. Export half-size previews with frames at 0.0, 1.0 and 3.0 s and the last frame; fix; export the finals; write `clip.md`, `post.md` and `review.md`.

## Craft rules

- The clip is one complete thought: it opens on a sentence that stands alone and ends on a line, never mid-sentence and never on a question answered only in the episode.
- The first line on screen says what the viewer gets, in other words than the speaker's, and promises only what the clip delivers.
- No words are put in the speaker's mouth and nothing said is reordered to mean something else.
- Nothing is stretched; where the speaker cannot be framed, the whole shot sits on a blurred, enlarged copy of itself.
- The first frame is a face mid-thought, not black and not a pause; the clip ends on the last word plus a breath, with no fade to black.
- The strap, the captions and the first line never share a band of the frame.

## Checks

- The clip's captions read alone, without sound and without the episode: it is understood.
- The in and out points opened in FilmCraft: both between words, both at sentence boundaries (the quoted sentences in `clip.md`).
- A frame every 5 s in both shapes: the speaker inside the frame, nothing important under the platform's buttons.
- Frames at 0.0, 1.0 and 3.0 s: a face on the first frame, the first line readable and inside the safe area.
- Names spelled as in `{{SPEAKER}}` and `{{SHOW}}`; captions read against the sound.
- Each final measured: its size, the source's frame rate, a length of 15–60 s, about −14 LUFS, true peak at most −1 dBTP.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
