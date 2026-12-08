---
name: Seamless loop ad (8 s, 4:5 + 1:1 + 9:16)
category: Promo video
description: An 8 s product ad for feeds and Stories that replay it, for products people like to look at (jewelry, a watch, a candle, cosmetics): the last frame joins the first with no visible start, built in EffectCraft from the user's product cut-out with a 4-bar music loop from SoundCraft.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Make an ad of exactly 8 s for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft that loops perfectly: every moving thing is in the same place, at the same speed, on the last frame as on the first, so the replay shows no beginning. The music is a 4-bar loop made in SoundCraft. Use the promo-video skill with music-for-video, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{LINE_1}}` and `{{LINE_2}}` — two short lines, 2–5 words each (optional; default: written from the key message).
- `{{KEY_MESSAGE}}` — the one thing the loop says (optional; default: from the product and the brand).
- `{{CTA}}` — the call to action next to the logo (optional; default: one verb).
- `{{TONE}}` — three words (optional; default: calm, premium).
- `{{PRIMARY_COLOR}}` (the background), `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the product cut out at high resolution, PNG with transparency (required).
  - `turntable/` — a 360° clip on a turntable, or a numbered sequence of evenly spaced photos around it (optional; the only way the product may turn).
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the motion plan (every animated property with its values at f0 and f239), the text phases with frames.
2. `{{SLUG}}_instagram-feed_8s_1080x1350.mp4`, `{{SLUG}}_instagram-feed_8s_1080x1080.mp4`, `{{SLUG}}_instagram-story_8s_1080x1920.mp4`.
3. `{{SLUG}}_loop-check_3x_1080x1350.mp4` — three loops back to back, the one you reviewed.
4. A poster PNG, the music loop as WAV, the saved EffectCraft project and SoundCraft session.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no product cut-out, stop here and list what is needed.
2. Plan the motion (below): a flat cut-out does not turn; with `turntable/`, one full turn over the 240 frames is allowed.
3. Build the 4:5 composition in EffectCraft: background, product, light, shadow, text; every animated property returns to its f0 value and speed at f240.
4. Make the 4-bar loop in SoundCraft (below); place it.
5. Render the three-loop check, review against **Checks**, fix. Compose 1:1 and 9:16 for themselves, render all, write `review.md`.

## Format

- 30 fps, exactly 240 frames (8.0 s); frame 240 would be frame 0 again.
- 120 BPM = 15 frames per beat, 16 beats = 4 bars of 60 frames.

## Motion

Choose two or three of these; each wraps by itself:

- **Light sweep:** a soft highlight limited to the product's shape (a matte or mask on the cut-out; find the command with `app_commands`), entering off the product's left edge after f0 and leaving off its right edge before f239, so it is invisible at the loop point.
- **Float:** the product rises and falls once over 240 frames (keyframes at f0, f60, f120, f180, f240, the f240 value equal to f0, eased so the speed through f0 and f240 is the same); the shadow follows it.
- **Background:** a gradient or a soft shape turning exactly 360° in 240 frames at constant speed (linear keyframes), or a texture moving by exactly one tile.
- **Turntable** (only with `turntable/`): one full turn over 240 frames at constant speed, the frame after f239 being the first view.

## Text phases

| Phase | Frames | Seconds | On screen |
|---|---|---|---|
| 1 | f0–59 | 0.0–2.0 | `{{LINE_1}}` |
| 2 | f60–119 | 2.0–4.0 | `{{LINE_2}}` |
| 3 | f120–239 | 4.0–8.0 | The logo and `{{CTA}}` |

The frames add up to 240 (60 + 60 + 120). Each text enters in the last 8 frames of the phase before it (`{{LINE_2}}` f52–59, the logo f112–119, `{{LINE_1}}` f232–239) with the same move the outgoing text leaves with, so every phase is settled and readable from its first frame, f0 included.

## Sound

- Exactly 4 bars at 120 BPM (8.0 s); bar 4 flows into bar 1 with no pause and no tail.
- Bounce two passes and keep the second, so the reverb of bar 4 sounds under bar 1 as it will on replay.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- A loop has no intro and no ending: no fade, no build, nothing that starts at f0 or stops at f239.
- One calm motion language; slow moves read as premium, fast ones break the loop.
- The product keeps its exact shape and colors; it never turns unless `turntable/` gives the views.
- Every format composed for itself; text inside the safe band of the skill social-formats.

## Checks

- Every export exactly 240 frames.
- f239 and f0 side by side: they look like neighbouring frames (every property one frame's step apart, from the values in `brief.md`).
- The three-loop check watched at full speed at both loop points: no hitch, no jump, no click in the sound.
- The audio loop is exactly 8.000 s; no fallback font; text readable at phone size.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, file, frames, loop check, poster, loudness.
