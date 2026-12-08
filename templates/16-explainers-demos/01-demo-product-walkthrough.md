---
name: Product demo from real screens (60–90 s, narrated)
category: Explainers & demos
description: A walkthrough of an app, a website or software for someone who has never seen it: six or seven steps built only from its real screens in a plain device frame, with a cursor, zooms on what matters, callouts, a narration recorded first, captions and music. The step table and a storyboard are approved before anything is animated.
skills: product-demo-video, voice-over, captions, music-for-video
plan_first: true
---
Make a product demo of `{{PRODUCT}}` for `{{AUDIENCE}}`, about `{{TARGET_LENGTH}}` long, in EffectCraft from the product's real screens (FilmCraft where the material is a screen recording). Use the product-demo-video skill for the plan, the build and the checks, voice-over for the narration, captions for the caption file and music-for-video for the track.

## Inputs

- `{{PRODUCT}}` — the app, website or software (required).
- `{{AUDIENCE}}` — who watches and where: a landing page, after a sales call, a help page (required; it decides the depth).
- `{{USE_CASE}}` — who does what with the product and what they get, in one sentence (optional; default: proposed in the first phase from the screens).
- `{{KEY_MESSAGE}}` — the one benefit the viewer must keep (optional; default: from the use case).
- `{{TARGET_LENGTH}}` — the length wanted (default: 60–90 s).
- `{{CTA}}`, `{{URL}}` — the one ask and the address at the end (optional; MISSING when not given: the demo then ends on the result and the logo).
- `{{LANGUAGE}}` — of the narration, callouts and captions (required).
- `{{PLATFORM}}` — where it is published (default: 16:9 at 1920 × 1080).
- `{{HEADLINE_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`, else from the screens themselves.
- `{{SLUG}}` — the short name every file starts with (default: from the product's name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screens/` — screenshots at the highest resolution, screen recordings, or the FigCraft file of the design (required: nothing is drawn or retyped).
  - `brand/` — the logo, fonts, colors.
  - `private.txt` — what must not be shown (names, e-mail addresses, amounts) and the demo data to use instead (optional).

## Deliverables

1. `demo.md` — the placement, the storyline in one sentence, the step table (screen file, what happens, zoom region, callout, the voice's line, seconds).
2. The narration: one clip per step with its `.srt` and word times.
3. A storyboard: one still per step with the zoom region and the callout drawn in.
4. `{{SLUG}}_demo_<length>s_1920x1080.mp4`, `{{SLUG}}_demo_<length>s_1920x1080_no-music.mp4`, `{{SLUG}}_<language>.srt` and a poster frame as PNG.
5. A half-size draft, the saved project, and `review.md` with the checks below.

## Phases

1. **Plan** — `demo.md` with the storyline and the step table, every step naming its screen file; nothing recorded or built; review: the steps, their order and each line of the voice.
2. **Narration and storyboard** — one narration clip per step and the storyboard stills, with the step lengths taken from the clips; review: the voice and the stills.
3. **Draft** — the whole demo at half size with the voice, and a frame at every zoom; review: the draft.
4. **Finals** — full size with and without music, captions, the poster frame, `review.md`; review: the finished files.

## Craft rules

- Only real screens. A step whose screen is not in `screens/` is not built; it is listed as MISSING.
- What `private.txt` names is blurred or replaced by its demo data, in every frame it appears in.
- Six or seven steps; cut a step before speeding one up. The result is on screen before the logo.
- The voice says what the screen cannot: the benefit and the result, never "here you click".
- One cursor, moving on a curve with a long tail; a click is shown by what the screen does in answer.
- One zoom per step, to the region that matters; one callout at a time, of at most six words, on the word that names it.
- Frame 0 already shows the product or the problem; no logo or title card first.

## Checks

- Every row of the step table names a file that exists in `screens/`.
- A frame at each zoom: the zoomed text is at least 4 % of the frame's height and still sharp.
- Each step's length equals its narration clip plus 0.3–0.5 s (the two written side by side in `review.md`).
- The whole draft watched with `private.txt` open: nothing on its list is readable.
- The captions read against the narration; the callouts read against the screens (the same words the product uses).
- The finals measured: the planned size and frame rate, about −14 LUFS, true peak at most −1 dBTP; the version without music has voice and effects only.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
