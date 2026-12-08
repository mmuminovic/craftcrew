---
name: Fashion collection, lateral pass through looks (15 s)
category: Spec ad
description: A 15 s one-take spot for a new collection, a lookbook or a clothing or footwear drop: each look is a station and lateral whips carry the rhythm of a runway, with 9:16 and 4:5 as the main formats. Built from real photos in PhotoCraft, EffectCraft and SoundCraft.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 15 s one-take spec ad for `{{COLLECTION}}` by `{{BRAND}}` in EffectCraft from real photos of the looks, cut out in PhotoCraft, with its music in SoundCraft: the camera moves sideways as if along a runway, from look to look, each look in its own small world of color, and slows for the hero look. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{COLLECTION}}` — the collection or drop, as the brand names it (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{KEY_MESSAGE}}` — the one thing the spot says (optional; default: from the collection's material).
- `{{HERO_LINE}}` — the line on the hero look, at most five words (optional; default: written from the key message).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; the color blocks behind the looks from the collection's own palette.
- `{{MUSIC_STYLE}}` — the score (optional; default: a pop groove).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the collection).
- Material in `{{MATERIAL_FOLDER}}`:
  - `looks/` — four photos of the looks, full figure, the same camera height and light, with the models' consent on file; the last one in name order is the hero look (required).
  - `fabric/` — macro photos of the fabrics, for the near layers (optional).
  - `brand/` — the logo, the fonts and the collection's colors.
  - `prices.txt` — prices per look, with currency, if they may be shown (optional).

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. A contact sheet of the four cut-out looks at 100 % (hair, fingers, edges), and the PhotoCraft files.
3. `{{SLUG}}_spec-ad_15s_1080x1920.mp4` and `_1080x1350` (the main formats), and the same spot composed for `_1920x1080` and `_1080x1080`.
4. `{{SLUG}}_spec-ad_15s_preview_960x540.mp4` — the half-size preview you reviewed.
5. A poster PNG per format, from the hero look.
6. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
7. `review.md` — the checks below with their results, and the source and license of every downloaded sound.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If fewer than four looks are in `looks/`, or consent for a model is not confirmed, stop here and list what is needed: never use stock or generated people or clothing.
2. Cut out each model in PhotoCraft (a clean mask, hair and fingers checked at 100 %); save the contact sheet.
3. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
4. Build the 16:9 master in EffectCraft: the color blocks, the fabric layers, the looks, the camera path, the text.
5. Score it in SoundCraft on the same grid, with a marker on every station; the shutter click from a free-to-use sound library.
6. Render the preview, review it against **Checks**, fix what fails.
7. Compose 9:16 and 4:5 with the most care, then 1:1; render all four and the posters; write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 450 frames (15.0 s), 180° shutter, a 3D camera with depth of field.
- 120 BPM = 15 frames per beat, 30 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 4 | f0–59 | 0.0–2.0 | Fabric across the whole frame slides away and reveals the first look; `{{COLLECTION}}`. |
| 2 | Look 1 | 5 | f60–134 | 2.0–4.5 | Near: the fabric texture; mid: the model; far: a color block from the palette. |
| 3 | Look 2 | 5 | f135–209 | 4.5–7.0 | The second look, its own color block. |
| 4 | Look 3 | 5 | f210–284 | 7.0–9.5 | The third look, its own color block. |
| 5 | Hero look ★ | 6 | f285–374 | 9.5–12.5 | The camera slows, a 300 px push; `{{HERO_LINE}}`, the price from `prices.txt` if there is one. The hero frame. |
| 6 | End card | 5 | f375–449 | 12.5–15.0 | The logo, `{{CTA}}` and `{{URL}}`; the camera comes to rest on f449 only. |

The beats add up to 30 (4 + 5 + 5 + 5 + 6 + 5) and the frames to 450.

Transitions: a whip to the right, 2,600 px, 2 beats each (f45–75, f120–150, f195–225, f270–300), the velocity peak in the middle (f60, f135, f210, f285), through strips of fabric.

## Sound

- The same 120 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A camera shutter click on every arrival at a look (f60, f135, f210, f285); a whoosh on every whip at its measured peak (at most 2 frames off); the full arrangement on the hero look; the last chord rings out to f449.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The clothes are the product: their colors exactly as in the photos, never recolored; no generated garments or people.
- Clean cut-outs: hair, fingers and sheer fabric checked at 100 %; one consistent light direction across the looks.
- Prices only from `prices.txt`, with their currency as written there.
- Headlines in `{{HEADLINE_FONT}}`, body in `{{BODY_FONT}}`; one line per station at most.
- Each format is composed, not cropped: in 9:16 the model at full height in the middle, the text above, nothing in the bottom 20 %; in 4:5 the model slightly larger, the text beside or above.

## Checks

- Each cut-out at 100 % on the contact sheet: no halo, no missing hair or fingers.
- The clothing colors in the render compared side by side with the photos.
- The camera's velocity, measured frame by frame: never 0 before f449.
- Frames saved at every arrival, departure and whip peak, looked at side by side.
- The shutter clicks on the arrival frames; the whooshes within 2 frames of the measured peaks.
- Every price compared with `prices.txt`; text legible at phone size (a 9:16 frame rendered 360 px wide).
- Measured loudness and true peak of the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peaks, whoosh offsets, loudness.
