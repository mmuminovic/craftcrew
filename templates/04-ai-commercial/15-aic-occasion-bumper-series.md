---
name: Occasion gift series of three 6 s bumpers
category: AI commercial
description: A season, holiday or sale period that needs several short variants to rotate in ads: three one-idea 6 s bumpers sharing one look, one product lock and one sonic signature, in 16:9 and 9:16. Plans first; you generate the stills and clips in your own AI image and video tool from the prompts it writes, and it does the label, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, music-for-video, social-formats
plan_first: true
generator: true
---
Make a series of three 6 s AI bumpers for `{{PRODUCT}}` by `{{BRAND}}` for `{{OCCASION}}`: one look bible and one product lock for all three, each bumper one idea in one or two shots and an end card, no lead-in and no voice, the same final chord closing each. You plan the series, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, composite the real pack in PhotoCraft and EffectCraft, edit in FilmCraft and score the motif in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{OCCASION}}` — the season, holiday or sale period, in the name the brand's market uses (required).
- `{{MARKET}}` — where the bumpers run (optional; default: from the brand).
- `{{SEASON_LOOK}}` — the setting and light of the occasion as the market lives it (optional; default: from the research and the brand's material; no symbol with religious meaning unless the user supplies it as a verified file).
- `{{CTA}}` — a verb; `{{OFFER}}` and its end date `{{DEADLINE}}` only from the material.
- `{{KEY_MESSAGE}}` — the one thing to remember (optional; default: from the brand and the facts).
- `{{TONE}}` — three words (optional; default: from the brand and the occasion); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the end cards (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product: front, three-quarter, a detail, its gift packaging if there is one (required).
  - `packshot/` — the product cut out (default: cut out in PhotoCraft).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — what the product is, any tested figure, the offer and its dates, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, a short note on the occasion with its sources, look bible, product lock, the three bumpers' shot lists; `storyboard.md` — a panel per shot.
2. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
3. `handoff.md` — what the user generates and where the takes go, the dates and offer for the user to confirm, and, at the end, the AI-content labels for upload.
4. `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
5. `{{SLUG}}_commercial_6s_A_1920x1080.mp4`, `_A_1080x1920.mp4`, and the same for `B` and `C`, each with a poster PNG of the same name.
6. The motif's three WAVs with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
7. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with the occasion's dates from an official source the user gives and its terms as the market uses them, and `storyboard.md`; without the product photos the phase stops there and lists them; review: the three ideas, the board and every end card word for word.
2. **Still prompts** — one key-frame prompt per generated shot of all three bumpers, and `handoff.md` with the takes and their names (`assets/takes/stills/shotNN_a.png`, …); review: the prompts, then the user generates the takes.
3. **Stills** — the best take per shot judged zoomed in against the photos, the pack composited from the packshot in PhotoCraft, the stills and one contact sheet of all three bumpers, the motion prompts and the clips in `handoff.md`; review: the contact sheet (one look across all three), then the user generates the clips.
4. **Edit and finals** — the chosen clips with the rejected takes and why, the packshot animated in EffectCraft, the three bumpers cut in FilmCraft, the motif scored in SoundCraft in three variants with the same final chord, every bumper composed per format and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the three bumpers played in a row and `review.md`.

## Look

- `{{SEASON_LOOK}}`: one setting for all three bumpers, matte surfaces, any window open or out of focus (no glass reflections).
- Light: the product's own light or a warm side key, low key, fine grain.
- Palette: the product's colors, two colors of the occasion as the market uses them, `{{ACCENT_COLOR}}` on the end cards.
- The same light direction and grade in all three; they read as one series.

## Bumpers

Each bumper is exactly 6.0 s; the end card holds the logo and its line for the full 2.0 s.

| Bumper | Idea | Shot 1 | Shot 2 | End card |
|---|---|---|---|---|
| A | The senses | 0.0–2.0 s, macro: the product's most sensory moment already under way. | 2.0–4.0 s, medium: the product in the setting. | 4.0–6.0 s: packshot, logo, `{{CTA}}`. |
| B | The moment | 0.0–3.0 s, wide: the setting comes alive around the product, a slow push-in. | 3.0–4.0 s, macro of the product. | 4.0–6.0 s: packshot, logo, `{{OFFER}}`. |
| C | The gift | 0.0–2.0 s, top-down: the gift packaging, the ribbon already untied. | 2.0–4.0 s: the product revealed in its packaging (on the cut, already open). | 4.0–6.0 s: packshot, logo, `{{DEADLINE}}` with `{{OFFER}}`. |

A: 2.0 + 2.0 + 2.0; B: 3.0 + 1.0 + 2.0; C: 2.0 + 2.0 + 2.0; each 6.0 s. Without an offer in the material, B and C carry `{{KEY_MESSAGE}}` and `{{CTA}}`.

## Sound

- No voice. One motif with music-for-video, 6 s, in three variants, the same final chord landing on the end card of each (the series' sonic signature), ending on the last frame.
- Effects: the product's own sound (A), the setting coming alive (B), paper or ribbon (C).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for bumper A, shot 1 (fill the angle brackets from `commercial.md`):

```text
Image 1 = real product photo of {{PRODUCT}}: the exact reference for shape, proportions, colors and materials. Product: <product lock, verbatim>. Scene: <look bible, verbatim>.
Macro: <the product's sensory moment> already under way, warm side light from <side>, the setting soft and dark behind, low key, fine grain, <aspect ratio>. No text, letters, numbers or logos anywhere, no glass reflections, no religious symbols.
```

## Craft rules

- One idea per bumper, no lead-in: the first frame is already the idea.
- One look bible and one product lock pasted unchanged into every prompt of all three.
- Text only on the end card; the logo and the line for at least 2.0 s, inside each format's safe band (skill social-formats).
- The occasion's name and dates as the market and an official source state them; no symbol, text or practice with religious meaning generated; nothing that ties the purchase to observing it.
- The offer and its dates only from `facts.md`; a figure such as burn time or capacity only when tested and sourced.
- The pack's label from the real packshot, never generated.

## Checks

- Each bumper's exported length measured: 6.0 s.
- The product the same in all three (shape, color, finish) as in the photos, frames side by side.
- The same light direction and grade in all three (one frame of each side by side).
- The final chord identical in all three mixes, landing on each end card.
- No generated letters or symbols, zoomed in; the end cards legible in a frame rendered 360 px wide.
- Every offer and date found in `facts.md`; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: bumper, idea, format, file, poster, generated shots, AI-content labels.
