---
name: How it works (60–90 s explainer, narration first)
category: Explainers & demos
description: One idea, process or service explained for someone new to it: a script measured in seconds, the narration recorded first, every scene timed from the narration's own files, and one diagram that grows part by part as each is named, in EffectCraft with captions. The script and the styleframes are approved before anything moves.
skills: explainer-video, voice-over, captions, motion-direction
plan_first: true
---
Explain `{{TOPIC}}` to `{{AUDIENCE}}` in a narrated film of about `{{TARGET_LENGTH}}`, built in EffectCraft. Use the explainer-video skill for the script, the timing from the narration and the build, voice-over for the narration, captions for the caption file and motion-direction for the movement. Everything stated comes from the user's material.

## Inputs

- `{{TOPIC}}` — the idea, process or service to explain (required).
- `{{AUDIENCE}}` — who watches and what they already know (required).
- `{{KEY_MESSAGE}}` — what the viewer can say afterwards, in one line (optional; default: proposed in the first phase).
- `{{TARGET_LENGTH}}` — the length wanted (default: 60–90 s).
- `{{LANGUAGE}}` — of the narration, the labels and the captions (required).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PLATFORM}}` — where it is published (default: 16:9 at 1920 × 1080).
- `{{BRAND}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the topic).
- Material in `{{MATERIAL_FOLDER}}`: `source/` (the document, page or notes that describe the topic; required: the film states nothing that is not there), `brand/` (logo, fonts, colors), `screens/` (real screenshots, when the topic is a product; optional).

## Deliverables

1. `script.md` — the idea in one line, the situation the film starts in, and the scene table (the voice's line, what is new on screen, its shape, words, seconds).
2. The narration: one clip per scene with its `.srt` and word times; `timing.md` with every scene's start and length and every reveal's word and time.
3. Styleframes: the finished state of each scene as a PNG.
4. `{{SLUG}}_explainer_<length>s_1920x1080.mp4`, `{{SLUG}}_<language>.srt` and a poster frame.
5. A half-size draft, the saved EffectCraft project, and `review.md` with the checks below.

## Phases

1. **Script** — `script.md`, every claim marked with where in `source/` it comes from; nothing recorded; review: the idea, the order and each line.
2. **Narration** — a sample of the first line, then one clip per scene, and `timing.md` computed from the clips; review: the voice and the film's length.
3. **Styleframes** — the finished state of every scene as a still; review: the look and whether each picture explains its line.
4. **Draft** — the film at half size and a frame at every reveal's time; review: the draft.
5. **Finals** — full size, captions, the poster frame, `review.md`; review: the finished files.

## Craft rules

- The film starts where the viewer already is (a situation they know and the question they would ask) and returns there with the answer. It does not open on the diagram.
- One new part per scene, at most about 19 spoken words a scene.
- The voice is the clock: a scene is as long as its narration clip plus 0.3–0.5 s, and every part appears on the word that names it.
- No diagram appears whole. The part being talked about is at full strength, the rest dimmed.
- The narrator never reads out the words on screen; labels sit on the parts they name; no legend and no bullet list.
- Every claim, number and step is in `source/`; an illustration that is not a fact is labelled so.

## Checks

- Every scene's length in `timing.md` equals the time of its clip's last word plus 0.3–0.5 s; the lengths add up to the film's measured length.
- A frame exported at each reveal's time: the part is there, at most 3 frames before its word and never after.
- `script.md` read against `source/`: every claim has its place in the source.
- The captions read against the narration, names and numbers first.
- The final measured: the planned size and frame rate, about −14 LUFS, true peak at most −1 dBTP; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
