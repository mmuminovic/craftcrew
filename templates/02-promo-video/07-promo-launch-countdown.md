---
name: Launch countdown teaser series (3 × 8 s, 9:16)
category: Promo video
description: Three 8 s vertical teasers for the three days before a product, app or collection launches, in one visual language, each revealing a little more and never the whole product; built in EffectCraft with one growing music motif from SoundCraft.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Make a series of three 8 s teasers for the launch of `{{PRODUCT}}` by `{{BRAND}}` on `{{LAUNCH_DATE}}`, in EffectCraft, one for each of the three days before it: the same visual language, each day revealing more, the whole product never shown before launch day. The music is one motif made in SoundCraft that grows through the series. Use the promo-video skill with music-for-video, social-formats and typography.

## Inputs

- `{{PRODUCT}}` — what launches: a product, an app, a collection (required).
- `{{BRAND}}` — the brand (required).
- `{{LAUNCH_DATE}}` — the launch day as it must read (required); `{{LAUNCH_TIME}}` — the hour, if there is one (optional).
- `{{CTA}}` — what to do now (optional; default: follow or turn on a reminder).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text, including the words for "days" and "tomorrow" (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — product photos or cut-outs and close-ups of its details (required).
  - `brand/` — the logo and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the reveal plan (what is visible on each day and what stays hidden), the beat table with frames.
2. `{{SLUG}}_teaser-3_8s_1080x1920.mp4`, `{{SLUG}}_teaser-2_8s_1080x1920.mp4`, `{{SLUG}}_teaser-1_8s_1080x1920.mp4`.
3. A half-size preview of the first teaser, a poster PNG per teaser, the music per teaser as WAV, the saved EffectCraft project (three compositions) and SoundCraft session.
4. `handoff.md` — which teaser to post on which day, and where a reminder or countdown sticker fits if the user adds one when posting.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there are no product pictures, stop here and list what is needed.
2. Write the reveal plan: two details for the first two days, chosen so they intrigue without giving the product away; the near-whole product hidden by light on the last day.
3. Build the first teaser in EffectCraft on the frames below, then the other two from it, changing the first frame's color or angle so the three do not look identical in the feed.
4. Make the motif in SoundCraft in three stages and place one bounce under each teaser.
5. Render the preview, review against **Checks**, fix; render all three and the posters, write `handoff.md` and `review.md`.

## Format

- 1080×1920, 30 fps, exactly 240 frames (8.0 s) each.
- 120 BPM = 15 frames per beat, 16 beats (4 bars).

## Beats

Every teaser follows the same three beats:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | The number | f0–59 | 0.0–2.0 | A huge "3", "2" or "1" already moving on f0, only the product's color behind it. |
| 2 | The reveal | f60–179 | 2.0–6.0 | Day 3: one detail, barely visible, a push-in. Day 2: two details and a silhouette, a re-hook line. Day 1: almost the whole product, its face or logo hidden by light. |
| 3 | The date | f180–239 | 6.0–8.0 | `{{LAUNCH_DATE}}` (on day 1: "tomorrow" and `{{LAUNCH_TIME}}`), the logo, `{{CTA}}` on day 1. |

The frames add up to 240 (60 + 120 + 60).

## Sound

- One motif through the series: day 3 the pulse only, day 2 pulse and bass, day 1 pulse, bass and a riser that stops on f239.
- Each bounce exactly 240 frames, no tail. Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- The same fonts, colors, motion and layout in all three: the series must read as one.
- The whole product is never visible before launch: check every frame of days 3 and 2.
- Text, the date and the logo inside the safe band of the skill social-formats, with an empty area left in it for a sticker the user may add.
- The date and time exactly as the user gives them; nothing about the product that the material does not state.

## Checks

- Every export exactly 240 frames.
- Frames every 0.5 s of days 3 and 2 side by side: no frame shows the whole product.
- The three first frames side by side: same language, visibly different.
- Date and time compared with the user's words; no fallback font; text readable at phone size.
- Measured loudness and true peak of each bounce.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: teaser, file, frames, what is revealed, poster, loudness.
