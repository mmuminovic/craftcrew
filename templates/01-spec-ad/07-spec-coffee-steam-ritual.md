---
name: Morning ritual, vertical steam climb (12 s)
category: Spec ad
description: A warm 12 s one-take spot for coffee, tea, a bakery or a cafe: the camera climbs vertically with the steam from a cup to the product, planned first for 9:16. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 12 s one-take spec ad for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its music in SoundCraft: the camera does not travel sideways but upward, following the steam from a cup until the product lands at the top. 9:16 is the master. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the pack, the drink or the place, as the brand calls it (required).
- `{{BRAND}}` — the brand or the cafe (required).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{KEY_MESSAGE}}` — the one thing the spot says (optional; default: from the material).
- `{{HOOK}}` — a short line about the moment (optional; default: written from the key message).
- `{{FEELING}}` — two words for the ritual station (optional; default: written from the tone).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address or web address (only from the material).
- `{{TONE}}` — three words (optional; default: warm, calm, crafted); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; a warm palette by default.
- `{{MUSIC_STYLE}}` — the score (optional; default: lo-fi, soft piano or electric piano).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the pack and the cup cut out, PNG with transparency (required).
  - `steam/` — a few seconds of real steam filmed over a cup against a dark background (optional; without it the steam is built from soft shapes).
  - `photos/` — real photos of the place or the raw product, for textures (optional).
  - `brand/` — the logo and the fonts.
  - `proof.txt` — facts the spot may state (origin, roaster, variety), each with its source.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_spec-ad_12s_1080x1920.mp4` (the master) and the same spot composed for `_1920x1080`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_spec-ad_12s_preview_540x960.mp4` — the half-size preview you reviewed.
4. A poster PNG per format, from the hero frame.
5. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results, and the source and license of every downloaded sound.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the pack or cup cut-out is missing, stop here and list what is needed: never use stock or generated imagery in place of the product.
2. Lay out the stations on the beat grid (below), bottom to top, and derive every frame number from the beats.
3. The steam: the clip from `steam/` on its own layers with a blend mode that drops the black, or soft blurred shapes drifting upward at three depths.
4. Build the 9:16 master in EffectCraft: the vertical world, the camera path, the text.
5. Score it in SoundCraft on the same grid, with a marker on every station; the pour and the clink from a free-to-use sound library when the synth cannot make them (source and license in `review.md`).
6. Render the preview, review it against **Checks**, fix what fails.
7. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1080×1920 master, 30 fps, exactly 360 frames (12.0 s), 180° shutter, a 3D camera with depth of field.
- 100 BPM = 18 frames per beat, 20 beats.

## Stations

Bottom to top:

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 4 | f0–71 | 0.0–2.4 | The cup in the middle, blurred grains or crumbs falling near the lens; the camera starts climbing on f0. `{{HOOK}}`. |
| 2 | Ritual | 5 | f72–161 | 2.4–5.4 | The steam rises in near and far layers; `{{FEELING}}`. |
| 3 | Product ★ | 6 | f162–269 | 5.4–9.0 | At the top of the steam the product lands on f180, a warm glow behind it; its name on f198, one fact from `proof.txt` on f234 (no fact, no line). The hero frame. |
| 4 | End card | 5 | f270–359 | 9.0–12.0 | The logo on f288, `{{CTA}}` and `{{URL}}` on f306; the camera comes to rest on f359 only. |

The beats add up to 20 (4 + 5 + 6 + 5) and the frames to 360.

Transition (stations 2→3): a fast climb through the steam, 3,000 px, f144–180, velocity peak near f162; near steam layers fade out before the lens.

## Sound

- The same 100 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A pour on f0, a cup clink on f180; a soft whoosh (steam) on the measured velocity peak of the climb (at most 2 frames off); the last chord rings out to f359.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The camera moves only upward; it never stops before f359.
- Warm light from one side, a creamy or dark warm background from the palette, film grain heavier than usual.
- Headlines in `{{HEADLINE_FONT}}` Medium rather than Bold; body in `{{BODY_FONT}}`.
- The cup, the pack and the logo are the real cut-outs; nothing printed on a cup or pack that is not on the real one.
- Origin, roast, organic or fair-trade claims only as `proof.txt` states them.
- In 9:16, text inside the safe band x 180–900, y 250–1420, nothing important in the bottom 500 px. The other formats are composed on their own: in 16:9 the climb is shorter and the product sits right of center.

## Checks

- The camera's velocity, measured frame by frame: never 0 before f359, never downward.
- Frames saved at every arrival, departure and the climb's peak, looked at side by side.
- The clink on f180; the whoosh within 2 frames of the measured peak.
- In 9:16, every text inside the safe band (frames with text checked against the band).
- Text legible at phone size (a 9:16 frame rendered 360 px wide).
- Measured loudness and true peak of the mix; every fact found in `proof.txt`; every downloaded sound with its source and license.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peak, whoosh offset, loudness.
