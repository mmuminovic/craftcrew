---
name: Cookware or kitchen tool in action, ASMR sound (30 s + 6 s)
category: AI commercial
description: Cookware, small kitchen appliances or kitchen tools shown doing their one job, led by close, real-sounding effects with no narration, a 30 s spot and a new 6 s bumper; any proof of performance comes only from the user's real footage. Plans first; you generate the stills and clips in your own AI image and video tool from the prompts it writes, and it does the edit, effects and music in the apps.
skills: ai-commercial, storyboard, video-prompts, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 30 s in-action AI commercial and a 6 s bumper for `{{PRODUCT}}` by `{{BRAND}}`: the product does its one job in a home kitchen, close and in natural light, and the sound of it working carries the spot (no voice, very quiet music). Generated shots show the product being used; anything that proves a claimed property comes from the user's real footage or is left out. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, animate the real packshot in EffectCraft, edit and grade in FilmCraft with the effects on their frames, and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{JOB}}` — the one thing the product does in the spot, from the material (optional; default: its main use, such as searing, chopping, blending).
- `{{DISH}}` — what is cooked or prepared (optional; default: a simple dish that suits `{{JOB}}` and the audience).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the key message).
- `{{CTA}}` — a verb; `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: warm, honest, appetizing); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the supers (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product: from above, three-quarter, the underside, the handle or controls, a macro of the working surface (required).
  - `footage/` — the user's own real clips of the product proving what `facts.md` claims (optional; they take priority over generated shots).
  - `packshot/` — the product cut out (default: cut out in PhotoCraft).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — material, size, compatible hobs or power, what the product is verified to do, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, product lock, shot list of both cuts with sources (generated, real footage, packshot), the effects cue list; `storyboard.md` — a panel per shot.
2. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
3. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
4. `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
5. `{{SLUG}}_commercial_30s_1080x1920.mp4`, `_1920x1080.mp4`, `{{SLUG}}_commercial_6s_1920x1080.mp4`, each with a poster PNG of the same name.
6. The music WAV with stems, the effects stem; the SoundCraft session, the FilmCraft and EffectCraft projects.
7. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with the signature shot's source decided (real footage, or the non-proof version), and `storyboard.md`; without the product photos the phase stops there and lists them; review: the concept, the board, the supers and the sources.
2. **Still prompts** — one key-frame prompt per generated shot in `prompts.md`, the takes and their names in `handoff.md` (`assets/takes/stills/shotNN_a.png`, …); review: the prompts, then the user generates the takes.
3. **Stills** — the best take per shot judged zoomed in against the photos, any visible logo composited from the packshot in PhotoCraft, the stills and contact sheet, the motion prompts (each naming the sounds of its action) and the clips in `handoff.md`; review: the contact sheet, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the real footage graded to match, the packshot animated in EffectCraft, the 30 s assembled in FilmCraft with every effect on its frame and a rough music bed, `{{SLUG}}_commercial_30s_preview_540x960.mp4`; review: the preview with sound and a frame per shot.
5. **Finals** — the music in SoundCraft under the effects, the 6 s cut new, every cut composed per format and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, one frame per format and `review.md`.

## Look

- One home kitchen with matte surfaces (tiles, wood, stone), never mirror-polished steel, glass lids or jars with lettering, no cookware of other brands.
- Morning sun from one side, soft and warm, fill from a pale wall; steam always against the light.
- Palette: the product's own color, one color from the setting, one accent from the food.
- Natural saturation, medium contrast, shallow depth of field on the macros.

## Shot list

Main cut, 30.0 s.

| # | Seconds | Shot | What happens | Source |
|---|---|---|---|---|
| 1 | 0.0–2.0 | Top-down | The first contact already under way: an ingredient meets the hot surface, the blade or the appliance. `{{HOOK}}` on screen. | generated |
| 2 | 2.0–4.0 | Wide | The kitchen, the product in place, the light. | generated |
| 3 | 4.0–6.0 | Macro | The working surface in action (shimmer, steam, an edge). | generated |
| 4 | 6.0–8.5 | Top-down | Ingredients slide from a board into or onto the product. | generated |
| 5 | 8.5–10.5 | In hand | One handling move (a wooden spoon stirs, a hand guides), no fine mechanism. | generated |
| 6 | 10.5–13.0 | Macro | Steam or texture rising against the light. | generated |
| 7 | 13.0–16.0 | Signature ★ | The result the facts state, from `footage/`; without that footage, `{{DISH}}` served from the product, no claimed property shown. | real or generated |
| 8 | 16.0–18.0 | Hero three-quarter | The product at rest on the board. | generated |
| 9 | 18.0–20.5 | Macro detail | Handle, rivets, controls or rim as the photos show them; nothing lights up or changes. | generated |
| 10 | 20.5–23.0 | Top-down | The table, plates set down, hands adding bread or a garnish. | generated |
| 11 | 23.0–25.5 | Medium | The product in its place in the kitchen, sun across it. | generated |
| 12 | 25.5–27.5 | Packshot | The real packshot, a push-in and a light sweep along the edge. | packshot |
| 13 | 27.5–30.0 | End card | Logo and `{{CTA}}`. | packshot |

The lengths add up to 30.0 s (2.0 + 2.0 + 2.0 + 2.5 + 2.0 + 2.5 + 3.0 + 2.0 + 2.5 + 2.5 + 2.5 + 2.0 + 2.5).

Bumper, 6.0 s, new from the same takes: 1 (0.0–2.0) · 7 (2.0–4.0) · 12 with the logo and `{{CTA}}` (4.0–6.0).

## Sound

- The effects lead, each on its frame: the first contact (1), ingredients landing (4), the spoon or tool on the surface (5), the plate (7), the product set down on wood (8).
- Music with music-for-video: acoustic and quiet (about 80 BPM), well under the effects, the peak on the packshot, ending on the last frame.
- Every motion prompt describes its sounds concretely and asks for no music; key effects are placed by hand in the edit even when the tool makes sound.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 1 (fill the angle brackets from `commercial.md`):

```text
Image 1 = real photo of {{PRODUCT}} from above: exact shape, size, color and surface. Product: <product lock, verbatim>. Scene: <look bible, verbatim>.
Straight top-down view: {{PRODUCT}} on <the hob or counter>, <the first ingredient> just touching the hot surface, a thin wisp of steam against morning light from <side>. Natural saturation, medium contrast, <aspect ratio>. No text, letters or logos anywhere, no other brands, no mirror reflections.
```

## Craft rules

- One angle (in action) and one register (natural, lifestyle).
- No generated shot demonstrates a claimed or measurable property (non-stick, sharpness, speed, capacity, easy cleaning, heat spread): that proof is the user's real footage, unaltered apart from the grade, or it is not in the spot.
- The product is never tossed, flipped or spun, and food is never flipped by tossing; food behaves physically correctly.
- Fine handling (latches, buttons, screens, lids) is never shown working: cut from one state to the next.
- The logo on the product is the real packshot, composited; never generated.
- Supers only at the open and the end card, inside each format's safe band (skill social-formats); the spot reads without sound.

## Checks

- A frame from the middle of every shot beside the photos: the same size, shape, handle and surface in every shot.
- No generated letters or logos, zoomed in; no floating or doubled food.
- Every effect within 2 frames of its action, read from the sequence.
- The signature shot's source recorded: real footage with its file, or the non-proof version.
- Exported lengths measured: 30.0 s and 6.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, format, file, poster, generated and real shots, AI-content labels.
