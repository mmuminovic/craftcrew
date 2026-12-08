---
name: Occasion gift at a shared table (30 s + 6 s greeting)
category: AI commercial
description: A warm, respectful spot for a cultural, religious or national occasion of gathering and giving: hands, food and light at a shared table, narration, a 30 s spot and a 6 s greeting, with terms, greeting and symbols only from sources the user confirms. Plans first; you generate the stills and clips in your own AI tool from its prompts, it does the rest in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: true
generator: true
---
Make a warm, dignified 30 s AI commercial for `{{PRODUCT}}` by `{{BRAND}}` for `{{OCCASION}}` in `{{MARKET}}`, and a 6 s greeting cut: a family or group of fictional adults gathers at a table at the moment the occasion brings people together; the camera stays close to hands, food and light, faces rarely and gently, and the product is the gift. You research the occasion first, plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, composite the real pack in PhotoCraft and EffectCraft, record the narration with `narrate`, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, voice-over, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the gift as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{OCCASION}}` — the occasion, in the community's own name for it (required).
- `{{MARKET}}` — where the spot runs and the community it speaks to (required).
- `{{OCCASION_DATES}}` — the dates the spot refers to, from an official source the user gives (required when a date is on screen; missing: MISSING, never computed or guessed).
- `{{GATHERING}}` — when and how people gather for the occasion (the time of day, the table, who is there), from the research and the user's confirmation (optional; default: from the research, confirmed in the concept phase).
- `{{GREETING}}` — the occasion's greeting for the end card and the 6 s cut, word for word from a source the user verifies (optional; missing: the end card carries `{{KEY_MESSAGE}}` instead, never a greeting you wrote or translated).
- `{{KEY_MESSAGE}}` — the one thing to remember (optional; default: from the brand and the facts).
- `{{PEOPLE}}` — up to three fictional adults: ages, looks and clothing as the community dresses for the occasion (optional; default: from the research, confirmed by the user).
- `{{CTA}}` — a verb; `{{DEADLINE}}` (the order deadline), `{{OFFER}}` and `{{URL}}` only from the material.
- `{{SACRED_MATERIAL}}` — any calligraphy, sacred text, symbol or recording the user wants in the spot, as a verified file in the material (optional; default: none).
- `{{TONE}}` — three words (optional; default: warm, quiet, dignified); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real pack closed and open from above, a macro of the product, a detail of the pack's finish (required).
  - `packshot/` — the pack, lid and contents cut out (default: cut out in PhotoCraft).
  - `sacred/` — the verified files of `{{SACRED_MATERIAL}}`, with their source and permission (optional).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — origin, variety, weight, ingredients, the order deadline, the official source of the dates, each with its source.

## Deliverables

1. `occasion.md` — the research: what the occasion is, the community's own terms for it, when and how people gather, what is respectful and what to avoid, each with its source, and the points the user must confirm.
2. `commercial.md` — the filled brief, look bible, product lock, people descriptions, the shot list of both cuts with sources and lines; `storyboard.md` — a panel per shot.
3. `vo-script.md` — every line with its window and word count.
4. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
5. `handoff.md` — what the user generates and where the takes go, what the user must confirm (dates, greeting, clothing, symbols), and, at the end, the AI-content labels for upload.
6. `{{SLUG}}_presenter-NN.png` (one per person), `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
7. `{{SLUG}}_commercial_30s_1080x1920.mp4`, `_1920x1080.mp4`, `{{SLUG}}_commercial_6s_1080x1920.mp4`, each with a poster PNG of the same name.
8. The narration WAVs and the `.srt`; the music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
9. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `occasion.md` from sources, `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap), `storyboard.md` and `vo-script.md`; without the pack photos the phase stops there and lists them; review: the research and every point to confirm, the concept, the board, every line and the greeting word for word.
2. **People and still prompts** — the prompts for up to three people references (modest, plain clothing with no lettering) and one key-frame prompt per generated shot naming them by file, and `handoff.md` with the takes and their names (`assets/takes/stills/shotNN_a.png`, …; 3 takes each for 6a and 6b); review: the prompts against the confirmed research, then the user generates the references first and the takes.
3. **Stills** — the references chosen, the best take per shot judged zoomed in (no letter, script or symbol anywhere), 6a and 6b chosen as a pair, the pack composited from the packshot in PhotoCraft, the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside the references, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the packshot animated in EffectCraft, the lines recorded with `narrate` and measured, the 30 s assembled in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_30s_preview_540x960.mp4`; review: the preview, the pace and the end card.
5. **Finals** — the score in SoundCraft, the 6 s greeting cut, captions from the `.srt`, every cut composed per format and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, the end cards and `review.md`.

## Look

- One home as `{{MARKET}}`'s audience lives in it: warm wood, textiles, matte tableware (no mirror-like metal or glass).
- The light of `{{GATHERING}}`: when it is evening, a low sun through a window turning into warm lamp light; low fill, deep warm shadows. Otherwise the time of day the research gives.
- Palette: the pack's colors, two warm tones from the setting, the product's own color.
- Fine grain, natural saturation, slow moves.
- Clothing modest and natural, as the community dresses for the occasion, with no lettering; up to three people, each from one approved reference.

## Shot list

30 s cut, 30.0 s.

| # | Seconds | Shot | What happens |
|---|---|---|---|
| 1 | 0.0–2.0 | Macro | Light moving across the tablecloth as the moment of the gathering arrives. Line 1 from 0.4 s. |
| 2 | 2.0–4.5 | Top-down | The table fills: hands set down dishes (one action). |
| 3 | 4.5–7.0 | Medium | The closed gift handed from one person to another, faces out of frame. Pack composited. |
| 4 | 7.0–9.5 | Top-down | The gift already open, the product in rows. Pack and finish composited. |
| 5 | 9.5–12.0 | Macro | The texture of the product, light across it. |
| 6a | 12.0–13.5 | Signature ★ | A round shape of the world outside (the low sun, a lit window across the street) in the center of frame. |
| 6b | 13.5–15.0 | Signature ★ | The same shape in the same place on the cut, at the table (a lamp lighting up, a round dish). |
| 7 | 15.0–17.5 | Close-up | A hand takes one piece from the plate. |
| 8 | 17.5–20.0 | Medium | The people at the table, softly, faces in profile, a quiet smile. |
| 9 | 20.0–22.5 | Macro | A glass of water with the lamp light through it. |
| 10 | 22.5–25.0 | Wide | The room in warm light, the table full. |
| 11 | 25.0–27.5 | Packshot | The real pack with lid and contents as cut-out layers, parallax. |
| 12 | 27.5–30.0 | End card | Logo, `{{GREETING}}` or `{{KEY_MESSAGE}}`, `{{CTA}}`, `{{DEADLINE}}` when the material has one. |

The lengths add up to 30.0 s (2.0 + 2.5 + 2.5 + 2.5 + 2.5 + 1.5 + 1.5 + 2.5 + 2.5 + 2.5 + 2.5 + 2.5 + 2.5).

6 s greeting cut, new from the same takes: 6a and 6b (0.0–2.0) · 4 (2.0–4.0) · 11 with the logo and `{{GREETING}}` (4.0–6.0); none given: `{{KEY_MESSAGE}}`.

## Narration

One quiet, warm narrator voice, never a clone of a real person. This register is calm: at most 2 words per second of each window, with air between lines. No religious claim about the product.

| Line | Window | Words at most |
|---|---|---|
| 1 (the moment) | 0.4–4.0 | 7 |
| 2 (what the gift is, from the facts) | 4.5–9.5 | 10 |
| 3 (being together) | 15.0–20.0 | 10 |
| 4 (the brand and `{{CTA}}`) | 25.0–27.5 | 5 |

## Sound

- Music with music-for-video: a gentle, quiet ambience (about 70 BPM) with no vocals, its instruments chosen with the research so they suit the community without imitating worship, the peak on the packshot, ending on the last frame.
- Effects: dishes (2), water in a glass (9), the room's quiet.
- No generated worship, prayer, recitation or call to prayer; a recording of that kind only from `{{SACRED_MATERIAL}}`, with permission, and only where the user asks for it.
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 4 (fill the angle brackets from `commercial.md`):

```text
Image 1 = real top-down photo of {{PRODUCT}} open: exact shape, color, arrangement and pack. Product: <product lock, verbatim>. Scene: <look bible, verbatim>.
Straight top-down view: the open gift on a textile tablecloth, the product in neat rows, warm low light from <side>, deep warm shadows at the edges of frame, matte tableware around it. Fine grain, natural saturation, <aspect ratio>. The pack's surface plain: no text, letters, script, calligraphy, symbols or logos anywhere, no mirror reflections.
```

## Craft rules

- Research before the concept: the occasion's meaning, its own terms, how people gather; every point in `occasion.md` with its source, and the points that need the user's confirmation listed in `handoff.md`.
- Dates only from the official source the user gives; the greeting only word for word from a source the user verifies; never computed, written or translated by you.
- No generated letters, script, calligraphy, sacred text, symbol or place of worship anywhere; those come only from `{{SACRED_MATERIAL}}` as a composite. Worship is never a prop or a backdrop.
- No religious claim about the product, and nothing that ties buying it to observing the occasion.
- The people are fictional, dressed modestly as the community does, from one approved reference each; faces rarely and gently.
- The pace is slow: hard cuts, long air in the narration, no fast cutting.
- Each format composed for itself; text inside the safe band (skill social-formats).

## Checks

- Every still and every frame of every clip checked zoomed in for letters, script, symbols or places of worship: none outside `{{SACRED_MATERIAL}}`.
- Every term, date and greeting on screen or spoken traced to its source in `occasion.md` or `facts.md`.
- The same people as their references; modest clothing in every shot.
- The product the same shape and color as in the photos; the pack's finish only from the packshot.
- Every narration clip's measured length inside its window.
- 6a and 6b overlaid at 50 %: the shapes coincide.
- Exported lengths measured: 30.0 s and 6.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, format, file, poster, generated shots, sources of terms and greeting, AI-content labels.
