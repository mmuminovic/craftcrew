---
name: Fragrance luxury film (30 s, glide-only one-take)
category: Spec ad
description: A slow 30 s one-take film for a fragrance, jewellery or premium cosmetics: glide moves only, one whip into the bottle and a quiet voice. Built in EffectCraft and SoundCraft; when the ingredient and fabric elements are not in the material, it writes prompts for them for the user's own AI image tool and renders the finals once the takes are in.
skills: spec-ad, music-for-video, voice-over, typography, social-formats
plan_first: false
generator: true
---
Build a 30 s one-take spec film for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its music in SoundCraft and a quiet voice from the narrator: the camera glides through fabric and the product's notes and makes one fast whip, into the bottle. Use the spec-ad skill, with music-for-video, voice-over, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the fragrance or the product, as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{NOTES}}` — the three notes or ingredients the film shows, in order, from the brand's own description (required for a fragrance; otherwise three materials of the product).
- `{{AUDIENCE}}` — who the film is for (optional; default: from the brand).
- `{{KEY_MESSAGE}}` — the one feeling the film leaves (optional; default: from the brand's description).
- `{{HOOK}}` — one word that opens the film (optional; default: written from the key message).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: calm, sensual, expensive); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; a serif headline face when the brand has one.
- `{{VOICE_OVER}}` — yes or no (optional; default: yes, a quiet voice); `{{VOICE}}` — the kind of voice (optional; default: warm and low, chosen from the narrator's voices for `{{LANGUAGE}}`).
- `{{MUSIC_STYLE}}` — the score (optional; default: ambient, a long-attack pad and piano).
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the bottle cut out, high-resolution PNG with transparency, front and three-quarter view; the box too if there is one (required).
  - `elements/` — the three notes and a fabric texture as cut-outs, photographed or generated (optional; without them, prompts are written).
  - `brand/` — the logo and the fonts.
  - `proof.txt` — anything the film may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `vo-script.md` and the voice clips, when there is a voice.
3. `prompts.md` — the element prompts (below), filled for this product, when `elements/` is incomplete.
4. `handoff.md` — which elements to generate, with which prompt, how many takes, and where to put them (`elements/`, named as in `prompts.md`); then what renders once they are in.
5. `{{SLUG}}_spec-ad_30s_preview_960x540.mp4` — the half-size preview you reviewed (with stand-in layers when the elements are missing).
6. With every element in place: `{{SLUG}}_spec-ad_30s_1920x1080.mp4` and the same film composed for `_1080x1920`, `_1080x1080` and `_1080x1350`, and a poster PNG per format from the hero frame.
7. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session; `review.md` with the checks below.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the bottle cut-out is missing, stop here and list what is needed: never use stock or generated imagery in place of the product.
2. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Elements: use `elements/` when it has all three notes and the fabric. Otherwise write `prompts.md` and `handoff.md`, and build the missing elements as named stand-in layers (soft shapes at their depths) so the world, the camera and the timing are final.
4. Build the 16:9 master in EffectCraft: the layers, the camera path, the bottle, the text.
5. With a voice: write `vo-script.md` (at most three lines, each up to six words, in stations 2, 3 and 5) and record each line with the voice-over skill before the music; check the pronunciation of the product's name.
6. Score it in SoundCraft on the same grid, with a marker on every station; place the voice.
7. Render the preview, review it against **Checks**, fix what fails.
8. With every element in place, compose the other three formats each on its own, render all four and the posters, write `review.md`. With stand-ins, stop after the preview: `handoff.md` says the finals render once the takes are in `elements/`.

## Format

- 1920×1080 master, 30 fps, exactly 900 frames (30.0 s), 180° shutter, a 3D camera with depth of field.
- 90 BPM = 20 frames per beat, 45 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 6 | f0–119 | 0.0–4.0 | Fabric in `{{PRIMARY_COLOR}}` ripples close to the lens, the camera glides through it. One word: `{{HOOK}}`. |
| 2 | First note | 8 | f120–279 | 4.0–9.33 | The first note floats on the station plane, droplets and particles near, warm light far away. |
| 3 | Second note | 8 | f280–439 | 9.33–14.67 | The second note; the light cools. The whip into the bottle, f420–460, the only one in the film, a 2° roll, velocity peak near f440. |
| 4 | Bottle ★ | 10 | f440–639 | 14.67–21.33 | The bottle in a dark space, a light sweep across the glass f480–560, caustics on their own layer. The hero frame. |
| 5 | Name | 7 | f640–779 | 21.33–26.0 | The third note drifts past; `{{PRODUCT}}` letter by letter with a blur-in; the camera rises gently. |
| 6 | End card | 6 | f780–899 | 26.0–30.0 | The logo on f800, `{{CTA}}` and `{{URL}}` on f840; the camera comes to rest on f899 only. |

The beats add up to 45 (6 + 8 + 8 + 10 + 7 + 6) and the frames to 900.

The transition from station 2 to 3 is lateral and slow (glide 30–40 px per frame).

## Sound

- The same 90 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A reverse swell that ends on f440 and a soft impact there (a low chord with reverb, not a drum); the last chord rings out to f899.
- The voice, when there is one: one line in station 2, 3 and 5 each, never over the whip (f420–460); the music 12–18 dB below it while it speaks; subtitles in `{{BODY_FONT}}`, no animation.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Write one prompt per missing element into `prompts.md`, each for a cut-out on a plain dark background, filled for this product:

```text
A single <note> as a perfume ingredient, isolated on a seamless matte black background, low-key studio light from the left with a soft rim light, a few fine droplets, macro lens look, shallow depth of field, photorealistic, high resolution, clean edges for cut-out. No text, no labels, no logos, no bottle, no hands.
```

```text
Flowing silk fabric in {{PRIMARY_COLOR}} filling the frame, soft folds catching one warm highlight, seamless dark background, elegant and minimal, photorealistic, high resolution. No text, no logos, no people.
```

`<note>` is one of `{{NOTES}}`, one prompt per note. Ask for two to three takes of each; the takes go to `elements/` as named in `prompts.md`.

## Craft rules

- Glides only: no cut and no whip except the one into the bottle; drift 1–2 px per frame on a station, glide 30–60 between stations.
- Every frame has a near, a mid and a far layer; the background is a 2D gradient, never blurred; grain and a light vignette on top.
- The bottle and its label are the real cut-out, never generated or redrawn; the bottle sharp in every frame of station 4.
- Headlines in `{{HEADLINE_FONT}}` no lighter than Regular over bright areas; body in `{{BODY_FONT}}`; at most two families.
- Notes, ingredients and any claim only as the brand describes them in the material.
- Each format is composed, not cropped: in 9:16 the bottle in the upper third, the text in the middle, nothing in the bottom 20 %.

## Checks

- The camera's velocity, measured frame by frame: never 0 before f899; one velocity peak above glide speed only, in the whip.
- Frames saved at every arrival, departure and the whip's peak, looked at side by side.
- The bottle sharp in every frame of station 4 (look at frames every 10 frames, zoomed in).
- The swell ends on f440; no voice between f420 and f460; each voice line inside its station.
- Measured loudness and true peak of the mix; text legible at phone size (a frame rendered 360 px wide).
- Every element in the finals is a take from `elements/` or the user's photo; no stand-in left.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peak, swell offset, loudness.
