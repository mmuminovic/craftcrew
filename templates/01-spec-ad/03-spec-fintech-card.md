---
name: Payment card reveal (15 s, one-take)
category: Spec ad
description: A 15 s one-take spot for a payment card or a card feature from a bank or fintech: the card turns into view under a light sweep and the legal note stays readable on the end card. The card can be built from shapes when there is no render. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 15 s one-take spec ad for the card `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its music in SoundCraft: the camera glides along the card's edge, pushes through the clutter of money worries and lands on the card as it turns into view; facts from the proof list follow, and the end card carries the legal note in full. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the card or the card feature, as the brand calls it (required).
- `{{BRAND}}` — the bank or fintech (required).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the material).
- `{{KEY_MESSAGE}}` — the one thing the spot says (optional; default: the card's main benefit from the material).
- `{{HOOK}}` — 4–6 words that open the spot (optional; default: written from the key message).
- `{{PROBLEM}}` — the money worry before the reveal, in at most five words (optional).
- `{{LEGAL_NOTE}}` — the legal text that must be on screen, word for word (required when the market or the brand requires one; from `legal.txt`).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: cool and precise); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the style of the score (optional; default: a minimal electronic bed).
- `{{MARKET}}` — where the spot runs (required for the legal note; default: from the material).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the card).
- Material in `{{MATERIAL_FOLDER}}`:
  - `card/` — the card design, front and back, as SVG or a large PNG, with no real card number (optional; without it the card is built from shapes).
  - `brand/` — the logo (SVG or PNG) and the fonts.
  - `legal.txt` — the legal note, word for word, with who approved it.
  - `proof.txt` — the facts the spot may state (features, fees, rates), each with its source.

## Deliverables

1. `brief.md` — the filled brief, the proof list, the legal note, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_spec-ad_15s_1920x1080.mp4` and the same spot composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_spec-ad_15s_preview_960x540.mp4` — the half-size preview you reviewed.
4. A poster PNG per format, from the hero frame.
5. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the market needs a legal note and `legal.txt` is missing, stop here and say so; never write a legal note yourself.
2. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. The card: place the supplied design, or build it from shapes (a rounded rectangle in the ID-1 ratio 85.6 : 54, a few stacked layers for thickness, the chip and any embossing as shapes, the logo from `brand/`).
4. Build the 16:9 master in EffectCraft: the layers, the camera path, the text, the legal note.
5. Score it in SoundCraft on the same grid, with a marker on every station.
6. Render the preview, review it against **Checks**, fix what fails.
7. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 450 frames (15.0 s), 180° shutter, a 3D camera with depth of field.
- 100 BPM = 18 frames per beat, 25 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 4 | f0–71 | 0.0–2.4 | Macro on the card's glowing edge, the camera already gliding along it. `{{HOOK}}`. |
| 2 | Tension | 4 | f72–143 | 2.4–4.8 | Planes of bills, receipts and paperwork float near the lens, a dim city silhouette far away. `{{PROBLEM}}`. |
| 3 | Reveal ★ | 8 | f144–287 | 4.8–9.6 | The card turns into view (yaw −35° → 0°, f162–216), a light sweep across the surface f216–252; `{{PRODUCT}}` on f180. The hero frame. |
| 4 | Proof | 5 | f288–377 | 9.6–12.6 | Up to three icons with short facts from `proof.txt`, one every beat (f288, f306, f324). No fact, no line. |
| 5 | End card | 4 | f378–449 | 12.6–15.0 | The logo, `{{CTA}}` and `{{URL}}`, the legal note below it for the whole station (2.4 s); the camera comes to rest on f449 only. |

The beats add up to 25 (4 + 4 + 8 + 5 + 4) and the frames to 450.

Transition T (stations 2→3): a push into depth through the paperwork, 3,500 px, f126–162, velocity peak near f144, a 2° roll and back; near planes fade out before the lens.

## Sound

- The same 100 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A metallic click on f0; one beat of atmosphere only before the reveal (f144–161); a riser that ends on f162 and the impact on f162; a whoosh on the measured velocity peak of T (at most 2 frames off); a quiet tick on each fact; the last chord rings out to f449.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- One idea per spot: the hook, the reveal and the end card say the same thing.
- Cool and precise: a dark background from the brand, a metallic sheen as a gradient on a layer above the card, `{{ACCENT_COLOR}}` only on one word and one detail of the card. The card's shadow and glow on their own layers 10–50 px behind it.
- No real or made-up card number, name or expiry date: the number area stays as the supplied design shows it, or blank.
- No payment-network logo, wallet logo or other company's mark unless it is in `card/` and the brand may use it.
- Fees, rates, limits and percentages only from `proof.txt`, written exactly as there; no promise of savings or approval.
- The legal note in `{{BODY_FONT}}`, at least 24 px at 16:9 and 30 px at 9:16, high contrast, inside the safe zone, on screen for at least 2 s.
- Each format is composed, not cropped: in 9:16 the card in the upper half, the text in the middle, nothing in the bottom 20 %.

## Checks

- The camera's velocity, measured frame by frame through the transition: never 0 before f449.
- Frames saved at every arrival, departure and the velocity peak, looked at side by side.
- The whoosh within 2 frames of the measured peak; the riser ends on f162.
- The legal note matches `legal.txt` word for word, is readable at phone size (a frame rendered 360 px wide) and sits inside the safe zone in every format.
- Every on-screen fact found in `proof.txt`; no card number, no third-party mark.
- Measured loudness and true peak of the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peak, whoosh offset, loudness.
