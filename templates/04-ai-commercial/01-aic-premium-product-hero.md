---
name: Premium product hero, no people (15 s + 6 s)
category: AI commercial
description: A premium launch spot where the product sells itself (skincare, fragrance, cosmetics, design objects): macro and hero shots with no one in frame, the real label composited, a 15 s spot and a new 6 s bumper in three formats. Plans first; you generate the stills and clips in your own AI image and video tool from the prompts it writes, and it does the label, edit, grade and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, product-photo, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 15 s product-hero AI commercial and a 6 s bumper for `{{PRODUCT}}` by `{{BRAND}}`: no people in frame, a premium register, the product the only subject. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, composite the real label in PhotoCraft and EffectCraft, edit and grade in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, product-photo, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand and the product).
- `{{KEY_MESSAGE}}` — the one thing to remember, a single idea (optional; default: the product's main benefit from the material).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the key message).
- `{{CTA}}` — a verb for the end card; `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` — what the spot must not look like (optional).
- `{{SETTING}}` — the one surface and space the product stands in (optional; default: a single matte stone or plaster surface in soft haze, chosen from the product's colors).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}`, the longest clip it makes in seconds (optional; default: one model for the whole spot, every generated shot planned at 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product, at least 3000 px on the long side: the front with the label straight on, a three-quarter view, the back, a detail of the material or mechanism (required).
  - `packshot/` — the product cut out on a plain or transparent background (default: made from the photos with the product-photo skill).
  - `brand/` — the logo (SVG or PNG), `brand.json`, the fonts.
  - `facts.md` — what the product is and does, its real height in cm, the claims it may make, each with its source.
  - `reference/` — a commercial the user likes, for rhythm and light only (optional).

## Deliverables

1. `commercial.md` — the filled brief, angle, register, look bible, product lock, the shot list of both cuts with seconds and sources; `storyboard.md` — a panel per shot.
2. `prompts.md` — every still and motion prompt with the tool, model, settings, the takes and the chosen take with the reason.
3. `handoff.md` — what the user generates (prompt, number of takes, where to put them) and, at the end, the AI-content label each platform needs on upload.
4. `{{SLUG}}_shotNN.png` with its `.psd` per generated shot, and `{{SLUG}}_contact-sheet.png`.
5. `{{SLUG}}_commercial_15s_1080x1920.mp4`, `_1080x1350.mp4`, `_1920x1080.mp4`, and `{{SLUG}}_commercial_6s_` in the same three sizes; a poster PNG with the same name per video.
6. The music as WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
7. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) and `storyboard.md`, no prompts and no app work; without the product photos the phase stops there and lists them, never a stand-in product; review: the concept, the board and every word on screen.
2. **Still prompts** — `prompts.md` with one key-frame prompt per generated shot, the real product photo as the reference image of each, and `handoff.md` with the takes to generate (3 of the signature shot, 2 of every other) and their names (`assets/takes/stills/shotNN_a.png`, `_b`, …); review: the prompts against the board, then the user generates the takes.
3. **Stills** — the best take per shot judged zoomed in against the photos, the label composited from the packshot in PhotoCraft, `{{SLUG}}_shotNN.png` and `.psd`, the contact sheet, a motion prompt per shot in `prompts.md` and the clips to generate in `handoff.md` (`assets/takes/clips/shotNN_a.mp4`, …); review: the contact sheet and the motion prompts, then the user generates the clips.
4. **Edit preview** — the chosen clip per shot with the rejected takes and why, any moving label tracked in EffectCraft, the real packshot animated in EffectCraft, the 15 s assembled and graded in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_15s_preview_540x960.mp4` and a frame per shot; review: the preview and the frames side by side.
5. **Finals** — the score in SoundCraft, the 6 s cut new from the same takes, each cut composed per format and exported, the posters, the projects saved, `review.md`, and `handoff.md` completed with the AI-content labels; review: the posters, one frame per format and `review.md`.

## Look

Write the look bible once in `commercial.md`; every still prompt carries it word for word.

- Setting: `{{SETTING}}`, nothing else on set; no glass, mirror or polished surface under the product.
- Palette: two or three colors from the product and `{{PRIMARY_COLOR}}`, with `{{ACCENT_COLOR}}` as the single accent.
- Light: a large soft key at 45° from one side, a weak fill opposite, a rim from behind that draws the edge; for glass or liquid, backlight through it so it glows; for a dark product, a rim on both sides. Warm key and cooler rim when the register allows.
- Framing: medium telephoto, shallow depth of field, the camera at product height or slightly below.
- Grade: low key, deep shadows, muted saturation, fine grain; slow, deliberate moves.

## Shot list

Main cut, 15.0 s; at 80 BPM it is 20 beats.

| # | Seconds | Shot | What happens | Source |
|---|---|---|---|---|
| 1 | 0.0–1.5 | Macro | The product's most sensory detail already moving (a drop gathering, a mist, a texture catching the light): only what the product really does. `{{HOOK}}` on screen. | generated |
| 2 | 1.5–3.5 | Top-down | The material itself: the formula, the surface or the finish, slowly in motion. | generated |
| 3 | 3.5–5.5 | Hero three-quarter | The product turned 30–45°, a slow 15° orbit. Label composited. | generated + packshot |
| 4 | 5.5–7.5 | Macro detail | A slow slide across the material, cap, edge or seam the photos show. | generated |
| 5 | 7.5–10.0 | Signature ★ | The product suspended mid-frame, a few elements of its own world held in the air around it, a slow push-in. | generated |
| 6 | 10.0–11.5 | Wide | The product small but clear on its surface, haze, the key light's direction. Label composited. | generated + packshot |
| 7 | 11.5–13.0 | Packshot | The real packshot, a push-in from 100 to 106 % and a light sweep, the label legible. | packshot |
| 8 | 13.0–15.0 | End card | The packshot keeps moving; the logo and `{{CTA}}` for the full 2.0 s. | packshot |

The lengths add up to 15.0 s (1.5 + 2.0 + 2.0 + 2.0 + 2.5 + 1.5 + 1.5 + 2.0).

Bumper, 6.0 s (8 beats), a new cut from the same takes: 0.0–2.0 the signature shot with `{{HOOK}}` · 2.0–4.0 the macro of shot 1 · 4.0–6.0 the packshot with the logo and `{{CTA}}`.

## Sound

- No voice. The music with music-for-video: minimal ambient at 80 BPM, a hit on 0.0 s, the peak on the packshot, the last chord ending on the last frame (no fade past the end), a separate bounce for 6 s.
- Effects tied to their frames: the product's own sound (a drop landing, glass set down, a cap closing), a soft whoosh on the light sweep.
- Every motion prompt asks for no music; the music comes from SoundCraft.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 5 (fill the angle brackets from `commercial.md`; nothing else changes):

```text
Image 1 = real product photo of {{PRODUCT}}: the exact reference for shape, proportions, colors and materials; show only the sides visible in Image 1. Product: <product lock, verbatim>. Scene: <look bible, verbatim>.
The product floats weightless in the center of the frame, upright, turned 30° toward camera, a few small elements of its own world suspended around it at different depths, soft haze behind. <key, fill and rim as in the look bible>. Medium telephoto, shallow depth of field, camera level with the product. <aspect ratio of the format>.
The label area stays plain and unreadable. No text, letters, numbers or logos anywhere, no other brands, no mirror reflections.
```

Motion for shot 5, image to video from the corrected still, 2.5 s: the product stays perfectly still; the elements around it drift slowly, each at its own pace; one slow, steady push-in across the whole clip; the haze moves gently behind; the product keeps its exact shape, size and color in every frame; audio: a faint room tone, no music; no on-screen text, captions, logo or watermark.

## Craft rules

- One angle (product as hero) and one register (premium) from the first frame to the last.
- The product lock is written once and pasted unchanged into every prompt; the label's words never go into a prompt; only the sides the photos show are on screen.
- Every readable label and logo is the real packshot, composited in PhotoCraft on the stills and tracked in EffectCraft where it moves; a label that does not hold is reframed so it does not read.
- One action and one camera move per shot; the scale changes on every cut; one signature shot in the middle.
- Text only on the opening and the end card, in `{{HEADLINE_FONT}}`, inside each format's safe band (skill social-formats); every format composed for itself, never stretched or cropped blindly.
- Claims only from `facts.md` with their source; none given, none made.

## Checks

- A frame from the middle of every shot, zoomed in, beside the product photo: shape, proportions, color and anchors match; the product never bends, melts or changes size.
- No generated letter anywhere: every label and logo checked zoomed in on the stills and frame by frame where it moves.
- The same light direction, palette and grade from the first shot to the packshot (frames side by side).
- The exported lengths measured: exactly 15.0 s and 6.0 s.
- Text legible at phone size: a frame of each format rendered 360 px wide and read.
- Measured loudness and true peak of each cut.
- Every claim found in `facts.md`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, format, file, poster, which shots are generated, where the label was composited, the AI-content label each platform needs.
