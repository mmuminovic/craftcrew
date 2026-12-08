---
name: One feature in 20–30 s (from screenshots, no voice)
category: Explainers & demos
description: A short clip that shows one feature of an app or a website doing its job, for a social post, a release note or a landing page section: three or four real screens in a plain device frame, one zoom, one callout per step and a line of text that carries it without sound, in EffectCraft, in 16:9, 1:1 and 9:16.
skills: product-demo-video, motion-direction, typography, social-formats
plan_first: false
---
Show the feature `{{FEATURE}}` of `{{PRODUCT}}` in a clip of `{{TARGET_LENGTH}}`, built in EffectCraft from the product's real screenshots, understood with the sound off. Use the product-demo-video skill for the build and the checks, motion-direction for the movement, typography for the text and social-formats for the sizes and safe areas.

## Inputs

- `{{PRODUCT}}` — the app, website or software (required).
- `{{FEATURE}}` — the one feature, in the product's own words (required).
- `{{BENEFIT}}` — what the user gets from it (optional; default: from the screens, marked ASSUMPTION).
- `{{TARGET_LENGTH}}` — 20 to 30 seconds (default: 24 s).
- `{{PLATFORM}}` — where it runs (default: 16:9, 1:1 and 9:16).
- `{{CTA}}` — the line at the end (optional; default: the product's name alone).
- `{{LANGUAGE}}` — of the text (required).
- `{{HEADLINE_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or the screens.
- `{{SLUG}}` — the short name every file starts with (default: from the feature's name).
- Material in `{{MATERIAL_FOLDER}}`: `screens/` (the screenshots of the feature in order, at the highest resolution; required), `brand/` (logo, fonts, colors), `private.txt` (what must not be shown, optional).

## Deliverables

1. `demo.md` — the storyline in one sentence and the step table: screen file, what happens, zoom region, the text on screen, seconds.
2. `{{SLUG}}_feature_<length>s_1920x1080.mp4`, `_1080x1080.mp4` and `_1080x1920.mp4`, silent or with a quiet track when one is given.
3. A poster frame per format, a half-size draft, the saved EffectCraft project.
4. `review.md` — the checks below with their results.

## Work plan

1. Read the screens. Write `demo.md`: three or four steps (the starting state, the action, the result, and a second result when it adds something), each naming its file. If the screens do not show the result, stop and list what is missing.
2. Write the text: one opening line of at most seven words that names the benefit, one callout per step of at most six words, the closing line.
3. Build the 16:9 composition: the screens inside a plain device frame, a marker per step, the cursor, one zoom to the region where the feature acts, the callouts.
4. Render a half-size draft and a frame at every step; fix.
5. Lay out 1:1 and 9:16 again from the same screens (the frame larger, the text moved into the safe area), not cropped from 16:9.
6. Render the finals, review against **Checks**, write `review.md`.

## Craft rules

- One feature, one storyline. A second feature is a second clip.
- Only real screens; the words in callouts are the words the product itself uses.
- The first frame shows the product in the state the user knows; the last step shows the result, and it rests for at least 1 s.
- Every line of text stays on screen for its reading time: words ÷ 3 + 0.5 s, at least 1.5 s.
- A click is shown by the screen's answer; no rings or pulses around the cursor.
- One accent color, for the callouts only.

## Checks

- The step lengths in `demo.md` add up to the clip's measured length.
- A frame at the zoom: the zoomed text is at least 4 % of the frame's height and sharp.
- Each format's frames at the start, the zoom and the end: nothing important under the platform's buttons or outside the safe area.
- The clip watched without sound from the start: the benefit is clear from the screen and the text alone.
- Each file's size, frame rate and length measured and equal to the plan; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
