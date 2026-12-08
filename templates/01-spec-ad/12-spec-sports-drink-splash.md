---
name: Drink can, fast and loud with splashes (15 s)
category: Spec ad
description: An aggressive 15 s one-take spot for an energy or sports drink, or any canned or bottled product with a cold, fast tone: hard whips, ice and splashes, 9:16 first. Built in EffectCraft and SoundCraft; when the splash elements are not in the material, it writes prompts for them for the user's own AI image tool and renders the finals once the takes are in.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
generator: true
---
Build an aggressive 15 s one-take spec ad for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its music in SoundCraft: droplets fly at the lens, the camera whips through speed lines, the can lands among ice and `{{FLAVOR}}`, and a whip up through the splash carries two facts to the end card. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the drink, as it is called on the can or bottle (required).
- `{{BRAND}}` — the brand (required).
- `{{FLAVOR}}` — the flavour, as on the pack (optional; default: from the pack).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{KEY_MESSAGE}}` — the one thing the spot says (optional; default: from the material).
- `{{HOOK}}` — one huge word that opens the spot (optional; default: written from the key message).
- `{{EFFORT_LINE}}` — the line on the effort station, at most four words (optional).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: fast, loud, cold); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; a heavy display face for the headlines.
- `{{MUSIC_STYLE}}` — the score (optional; default: energetic electronic, bass from the first frame).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the can or bottle cut out, PNG with transparency, front and three-quarter view, ideally with real condensation (required).
  - `elements/` — cut-out splashes, droplets, ice cubes and pieces of the flavour, photographed or generated (optional; without them, prompts are written).
  - `brand/` — the logo and the fonts.
  - `proof.txt` — the facts the spot may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `prompts.md` — the element prompts (below), filled for this product, when `elements/` is incomplete.
3. `handoff.md` — which elements to generate, with which prompt, how many takes and where to put them (`elements/`, named as in `prompts.md`); then what renders once they are in.
4. `{{SLUG}}_spec-ad_15s_preview_960x540.mp4` — the half-size preview you reviewed (with stand-in layers when the elements are missing).
5. With every element in place: `{{SLUG}}_spec-ad_15s_1080x1920.mp4` and the same spot composed for `_1920x1080`, `_1080x1080` and `_1080x1350`, and a poster PNG per format from the hero frame (f135).
6. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session; `review.md` with the checks below and the source and license of every downloaded sound.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the can or bottle cut-out is missing, stop here and list what is needed: never use stock or generated imagery in place of the product.
2. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Elements: use `elements/` when it has the splash, the ice and the flavour. Otherwise write `prompts.md` and `handoff.md`, and build the missing elements as named stand-in layers (simple shapes at their depths) so the world, the camera and the timing are final.
4. Build the 16:9 master in EffectCraft: the layers, the camera path, the can, the text; then lay out 9:16, the main format.
5. Score it in SoundCraft on the same grid, with a marker on every station; the can opening and the ice from a free-to-use sound library when the synth cannot make them.
6. Render the preview, review it against **Checks**, fix what fails.
7. With every element in place, compose the other formats each on its own, render all four and the posters, write `review.md`. With stand-ins, stop after the preview: `handoff.md` says the finals render once the takes are in `elements/`.

## Format

- 1920×1080 master, 30 fps, exactly 450 frames (15.0 s), 180° shutter, a 3D camera with depth of field; 9:16 is the main delivery.
- 120 BPM = 15 frames per beat, 30 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 3 | f0–44 | 0.0–1.5 | Droplets fly toward the lens; one huge word, `{{HOOK}}`, on f0. |
| 2 | Effort | 5 | f45–119 | 1.5–4.0 | Abstract speed lines, ice far away; `{{EFFORT_LINE}}`. A whip to the right f105–135, a 3° roll, velocity peak near f120. |
| 3 | Can ★ | 8 | f120–239 | 4.0–8.0 | The can flies in from the depth and lands on f135, ice and `{{FLAVOR}}` around it; a light sweep across the condensation f165–195; the product name on f150. The hero frame. |
| 4 | Splash | 6 | f240–329 | 8.0–11.0 | A whip upward through the splash (f225–255, velocity peak near f240), splash elements at three depths; two facts from `proof.txt` on f255 and f285 (no fact, no line). |
| 5 | End card | 8 | f330–449 | 11.0–15.0 | The can smaller, the logo on f345, `{{CTA}}` and `{{URL}}` on f375; the camera comes to rest on f449 only. |

The beats add up to 30 (3 + 5 + 8 + 6 + 8) and the frames to 450.

## Sound

- The same 120 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A hit on f0; a drop-out of half a beat before the landing (f128–134); a can opening on f135 in place of a classic impact; ice clinking on f165; a whoosh on both whips at their measured peaks (at most 2 frames off).
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Write these into `prompts.md`, filled for this product, one per missing element:

```text
A high-speed splash of clear water with ice cubes and fresh {{FLAVOR}} pieces frozen mid-air, isolated on a seamless pure black background for cut-out, hard rim light from behind, crisp droplets, very short exposure look, photorealistic, high resolution. No can, no bottle, no text, no logos.
```

```text
A set of separate clear ice cubes and water droplets, each isolated on a seamless pure black background for cut-out, hard rim light, crisp edges, photorealistic, high resolution. No text, no logos, no glass.
```

Ask for two to three takes of each; the takes go to `elements/` as named in `prompts.md`.

## Craft rules

- Whips at 140–160 px per frame with a roll of up to 3° and back; motion blur gives full, smooth streaks. Between whips the camera keeps drifting (about 2 px per frame).
- The can carries only its real label from `product/`; no generated lettering anywhere.
- Energy, caffeine, hydration or performance claims only as `proof.txt` states them; no health promise.
- Headlines in a heavy `{{HEADLINE_FONT}}`, larger in 9:16 than in 16:9; body in `{{BODY_FONT}}`.
- Each format is composed, not cropped: in 9:16 the can in the upper half, the words in the middle, nothing in the bottom 20 %.

## Checks

- The camera's velocity, measured frame by frame: never 0 before f449.
- Frames saved at every arrival, departure and both whip peaks, looked at side by side; the streaks smooth, not stepped.
- The can opening on f135; the whooshes within 2 frames of the measured peaks.
- No splash, droplet or fruit with an odd shape or fake lettering (every element take looked at zoomed in); no stand-in left in a final.
- Every fact found in `proof.txt`; text legible at phone size (a 9:16 frame rendered 360 px wide).
- Measured loudness and true peak of the mix; every downloaded sound with its source and license.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peaks, whoosh offsets, loudness.
