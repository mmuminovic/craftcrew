---
name: Caption style for short videos (short pages, the spoken word marked)
category: Overlays & titles
description: A caption style for a channel's short vertical videos, built once and applied to one video as the sample: short pages of a few words inside the platforms' safe band, the word being spoken marked, names and numbers corrected by hand, burned in and as a subtitle file. The style's settings are written down so every later video gets the same.
skills: captions, typography, social-formats, video-editing
plan_first: false
---
Design the caption style of `{{BRAND}}` for short vertical videos and apply it to `{{SOURCE_VIDEO}}` in FilmCraft: short pages timed to the words, the spoken word marked, inside the safe band of `{{PLATFORM}}`. Use the captions skill for the page sizes, the placement, the marked word and the checks, typography for the font and sizes, social-formats for the safe areas and video-editing for the export.

## Inputs

- `{{SOURCE_VIDEO}}` — the finished video the style is tried on (required). Its size and frame rate are measured from the file.
- `{{BRAND}}` — whose style it is (required).
- `{{PLATFORM}}` — where the videos run (default: Reels, Shorts and TikTok, 1080 × 1920).
- `{{ENERGY}}` — energetic, conversational or calm; it decides the page size (default: conversational).
- `{{LANGUAGE}}` — of the speech (default: detected).
- `{{NAMES}}` — names, product names and terms as they are spelled (optional; they are the first thing checked).
- `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` (default: a heavy sans-serif in white with an outline, the accent for the marked word).
- `{{SLUG}}` — the short name every file starts with (default: from the source's file name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (fonts, colors), `transcript/` (an `.srt` or a text of what is said, optional: it saves the transcription).

## Deliverables

1. `captions.md` — the style: font, size, colors, outline or band, anchor and margin, page size (characters, lines, seconds), how the spoken word is marked; and every correction made by hand.
2. `{{SLUG}}_captions_1080x1920.mp4` with the captions burned in, and `{{SLUG}}_<language>.srt`.
3. Check frames: the longest caption, a caption over the brightest and over the darkest shot, a caption beside any other text on screen.
4. A half-size preview, the saved FilmCraft project with the style on its caption track, and `review.md`.

## Work plan

1. Measure the source. Get the words and their times: the given transcript, or a transcription with the `transcribe` tool as the captions skill describes. Without speech, stop and say so.
2. Correct the text against the sound: `{{NAMES}}` first, then numbers, then anything misheard.
3. Make the pages at the size for `{{ENERGY}}`; breaks fall at phrases, never inside a name or between a number and its unit.
4. Style the caption track once: the font and size, the outline or band, the anchor and margin for the format; mark the spoken word when the installed version can.
5. Export the check frames; fix the size or the page length until the longest caption fits the safe band.
6. Export the half-size preview, watch it through, fix; then the final with burned-in captions and the `.srt`.
7. Write `captions.md` so the style can be repeated, review against **Checks**, write `review.md`.

## Craft rules

- Captions say what was said, word for word; they are corrected, never rewritten.
- A page appears with its first word and leaves with its last; never before the words are said.
- Fast speech gets shorter pages, not smaller type.
- One place for the whole video, above the platform's bottom band; captions never cover a mouth or the thing being shown, and never share a line with another text.
- The marked word differs in one thing (color, or weight); nothing bounces, spins or changes size on every word.
- The burned-in file and the `.srt` carry the same text.

## Checks

- Every caption read against the sound from start to end; every entry of `{{NAMES}}` spelled as given.
- The longest caption's frame: it fits the safe band's width at the planned size, on the planned number of lines.
- Frames over the brightest and the darkest shot: every word reads.
- The captions' lower edge measured: above the platform's bottom band for the whole video.
- Ten pages sampled: each appears within 2 frames of its first word.
- The final measured: the source's size and frame rate, the same length to the frame, the sound unchanged; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
