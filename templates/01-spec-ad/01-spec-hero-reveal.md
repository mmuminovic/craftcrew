---
name: Hero product reveal (15 s, one-take 2.5D)
category: Spec ad
description: One premium 15 s launch spot for a physical product: the camera travels through a layered 2.5D world and the product lands mid-spot. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 15 s one-take spec ad for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its music in SoundCraft: one camera travels through a 2.5D world without a cut, and the product is revealed in the middle of the spot. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand and the product).
- `{{KEY_MESSAGE}}` — the one thing the spot says, a single idea without "and" (optional; default: the product's main benefit from the material).
- `{{HOOK}}` — two to four words that open the spot (optional; default: written from the key message).
- `{{PROBLEM}}` — the tension before the reveal, in at most four words (optional).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` — what the spot must not look or sound like (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{MUSIC_STYLE}}` — the style of the score (optional; default: a cinematic build that suits the tone).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the product cut out, PNG with transparency, front and three-quarter view (required).
  - `brand/` — the logo (SVG or PNG) and the fonts (.ttf/.otf).
  - `proof.txt` — the facts the spot may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_spec-ad_15s_1920x1080.mp4` and the same spot composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_spec-ad_15s_preview_960x540.mp4` — the half-size preview you reviewed before the final render.
4. A poster PNG per format, taken from the hero frame.
5. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If the product cut-out is missing, stop here and list what is needed: never use stock or generated imagery in place of the product.
2. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Build the 16:9 master in EffectCraft: the 2.5D layers, the camera path, the text.
4. Score it in SoundCraft on the same grid, with a marker on every station.
5. Render the preview, review it against **Checks**, fix what fails.
6. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 450 frames (15.0 s), 180° shutter, a 3D camera with depth of field.
- 120 BPM = 15 frames per beat, 30 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 4 | f0–59 | 0.0–2.0 | The camera is already moving on f0 (a slow 300 px push). `{{HOOK}}` in two parts, on f0 and f15. Near: soft particles in `{{ACCENT_COLOR}}`; far: large soft shapes. |
| 2 | Tension | 6 | f60–149 | 2.0–5.0 | `{{PROBLEM}}`, a 150 px drift. Near: fragments of the product's material; far: a dark horizon. |
| 3 | Reveal ★ | 10 | f150–299 | 5.0–10.0 | A dark space; `{{PRODUCT}}` lands on f165, a glow behind it, a light sweep across it f195–225, the product's name on f180. The hero frame (the poster). |
| 4 | Proof | 5 | f300–374 | 10.0–12.5 | Closer on the product: up to three facts from `proof.txt`, one per beat (f315, f330, f345). No fact, no line. |
| 5 | End card | 5 | f375–449 | 12.5–15.0 | A 300 px pull back; the logo on f390, `{{CTA}}` and `{{URL}}` on f405; the camera comes to rest on f449 only. |

The beats add up to 30 (4 + 6 + 10 + 5 + 5) and the frames to 450.

Transitions:
- T1 (stations 1→2): a lateral whip to the right, 2,400 px, f45–75, velocity peak near f60, a 1.5° roll and back.
- T2 (stations 2→3): a push into depth, 3,600 px, f112–157, velocity peak near f135; near layers fade out before they reach the lens.

## Sound

- The same 120 BPM grid with a marker at every station.
- A hit on f0; a whoosh whose peak lands on the measured velocity peak of T1 and of T2 (at most 2 frames off); a riser that ends on f165; half a beat of silence before it (f158–164); the impact and the full arrangement on f165; a tick for each fact; the last chord rings out to f449.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- One idea per spot: the key message, the reveal and the end card all say the same thing.
- Every frame has a near, a mid and a far layer; the background is a 2D gradient from `{{PRIMARY_COLOR}}` or a dark brand color, with no motion blur on it; grain and a light vignette on top.
- Headlines in `{{HEADLINE_FONT}}` bold, about 96 px at 16:9, tight tracking; body in `{{BODY_FONT}}`, about 40 px. One accent word per station in `{{ACCENT_COLOR}}`.
- Text, logo and the product are real assets placed in the app, never generated.
- Each format is composed, not cropped: in 9:16 the product sits in the upper third, the text in the middle and nothing in the bottom 20 % (the platform's controls).
- Facts only from `proof.txt`; no ratings, numbers or quotes otherwise.

## Checks

- The camera's velocity, measured frame by frame through every transition: never 0 before f449, the path never runs backwards.
- Frames saved at every arrival, departure and velocity peak, looked at side by side.
- The whoosh peaks within 2 frames of the measured velocity peaks; the riser ends on f165.
- Text legible at phone size (render a frame at 360 px wide and read it).
- Measured loudness and true peak of the mix.
- Every on-screen fact found in `proof.txt`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peaks, whoosh offset, loudness.
