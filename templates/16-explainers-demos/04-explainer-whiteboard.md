---
name: Whiteboard explainer (drawn as it is told)
category: Explainers & demos
description: A lesson, a concept or a process explained in the whiteboard style: simple line drawings and handwriting that draw themselves in the order the voice names things, on one board that fills and is never wiped mid-idea, in EffectCraft with narration and captions. The script and the finished board are approved before anything is drawn on.
skills: explainer-video, voice-over, captions, typography
plan_first: true
---
Explain `{{TOPIC}}` to `{{AUDIENCE}}` as a whiteboard film of about `{{TARGET_LENGTH}}`: line drawings and written words that draw on as the narration reaches them, built in EffectCraft from vector drawings made in VectorCraft. Use the explainer-video skill (the script, the timing from the narration and its whiteboard part), voice-over for the narration, captions for the caption file and typography for the lettering.

## Inputs

- `{{TOPIC}}` — what is explained (required).
- `{{AUDIENCE}}` — who watches and what they already know (required).
- `{{KEY_MESSAGE}}` — what the viewer can say afterwards (optional; default: proposed in the first phase).
- `{{TARGET_LENGTH}}` — the length wanted (default: 90 s).
- `{{LANGUAGE}}` — of the narration, the written words and the captions (required).
- `{{PLATFORM}}` — where it is published (default: 16:9 at 1920 × 1080).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — the ink and the one highlight (default: near-black ink, one accent from the brand).
- `{{HEADLINE_FONT}}` — the handwriting font (default: an installed handwriting font, named in the plan).
- `{{SLUG}}` — the short name every file starts with (default: from the topic).
- Material in `{{MATERIAL_FOLDER}}`: `source/` (the text or notes the lesson comes from; required), `brand/` (logo, colors), `hand/` (a picture of a hand holding a pen on a transparent ground, optional: without it no hand is shown).

## Deliverables

1. `script.md` — the idea in one line and the scene table, each scene with the drawing it adds and the word that names it.
2. The narration, one clip per scene, and `timing.md` from the clips' files.
3. `{{SLUG}}_board_1920x1080.png` — the finished board, and the VectorCraft file with one named group per drawing.
4. `{{SLUG}}_whiteboard_<length>s_1920x1080.mp4`, `{{SLUG}}_<language>.srt`, a half-size draft and the saved EffectCraft project.
5. `review.md` — the checks below with their results.

## Phases

1. **Script** — `script.md` with every drawing named and placed on a sketch of the board; review: the lines and what is drawn for each.
2. **Board and narration** — the finished board as a still, the narration clips and `timing.md`; review: the board and the voice.
3. **Draft** — the film at half size with frames at the start, the middle and the end of several strokes; review: the draft.
4. **Finals** — full size, captions, `review.md`; review: the finished files.

## Craft rules

- One board for one idea: it fills from the upper left to the lower right in reading order and is never wiped in the middle of a thought. A new chapter may start a clean board.
- Every stroke draws on at a steady speed, as a hand would, in the order the voice names things; nothing fades in and nothing appears whole.
- Drawings are simple: one line weight, no shading, a few strokes per object. A drawing that needs a label gets it in the same handwriting.
- Written words are few: the word the voice is stressing, a number, a name. The board is not the script.
- One accent color, used for the part that is the point, at most once per scene.
- No hand unless its picture is in `hand/`; with it, the pen's tip sits on the end of the stroke for the whole stroke.

## Checks

- Every scene's length in `timing.md` comes from its narration clip; the lengths add up to the film's measured length.
- A frame at each drawing's word: the stroke has begun; a frame at the end of the line: the drawing is complete.
- The last frame equals the finished board that was approved.
- Every written word read against `script.md` for spelling; the handwriting font is the planned one, no fallback.
- The captions read against the narration; they never cover a drawing that is being made.
- The final measured: size, frame rate, about −14 LUFS, true peak at most −1 dBTP.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
