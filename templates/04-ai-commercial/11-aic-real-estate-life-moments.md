---
name: Real estate spot, real property and AI life moments (20 s)
category: AI commercial
description: Developments, homes for sale or rent and agencies, never misrepresenting the property: only official renders and real photos show it, generated close-ups add moments of life; 20 s in two formats, optional voice-over. Plans first; you generate the close-ups in your own AI tool from its prompts, it does the moves on the renders, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 20 s AI commercial for `{{PRODUCT}}` by `{{BRAND}}` in `{{LOCATION}}`: the building, the homes, the view and the surroundings are shown only from the user's official renders and real photos, moved in EffectCraft, and generated shots are close-ups of life (hands, a cup, keys, a plant) in which no architecture is visible. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, animate the renders, edit and grade in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, music-for-video and social-formats, and voice-over when the user asks for narration.

## Inputs

- `{{PRODUCT}}` — the development or property as it is marketed (required).
- `{{BRAND}}` — the developer or agency (required).
- `{{LOCATION}}` — the place as the material names it (required).
- `{{AUDIENCE}}` — who the homes are for (optional; default: from the material).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the key message).
- `{{RENDER_LABEL}}` — the words that mark a render as a visualization, in `{{LANGUAGE}}` (optional; default: the plain word for "visualization" in that language).
- `{{CTA}}` — a verb; `{{URL}}`, the phone number, prices, areas and dates only from the material.
- `{{VOICE_OVER}}` — yes or no (optional; default: no).
- `{{TONE}}` — three words (optional; default: warm, calm, trustworthy); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the on-screen text and voice (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2 s).
- `{{SLUG}}` — the short name every file starts with (default: from the development).
- Material in `{{MATERIAL_FOLDER}}`:
  - `renders/` — the official exterior and interior renders, at full resolution; two renders of the same view at day and dusk when they exist (required).
  - `photos/` — real photos of the site, the finished building or the view (optional).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — number of homes, floor areas, completion or move-in date, prices, contact, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, the shot list with G (generated), R (render) or P (real photo) per shot and each file's name, the on-screen facts with sources; `storyboard.md` — a panel per shot.
2. `vo-script.md` — when there is a voice-over: every line with its window and word count.
3. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
4. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload and the list of real sources.
5. `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
6. `{{SLUG}}_commercial_20s_1080x1920.mp4` and `_1920x1080.mp4`, each with a poster PNG of the same name.
7. The music WAV with stems, the narration WAVs and `.srt` when there is a voice-over; the SoundCraft session, the FilmCraft and EffectCraft projects.
8. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with a render or photo chosen for every R and P shot, `storyboard.md`, and `vo-script.md` when there is a voice-over; without the official renders the phase stops there and lists them; review: the concept, the board, the G/R/P table and every fact on screen.
2. **Still prompts** — one key-frame prompt per G shot, each a close-up with no architecture, windows, floors or views, its palette taken from the renders, and `handoff.md` with the takes and their names (`assets/takes/stills/shotNN_a.png`, …); review: the prompts, then the user generates the takes.
3. **Stills and renders** — the best take per G shot judged zoomed in, the renders cut into layers for parallax in PhotoCraft, the stills and contact sheet with the renders beside them, the motion prompts and the clips in `handoff.md`; review: the contact sheet, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the camera moves on the renders and photos in EffectCraft with `{{RENDER_LABEL}}` on every render, the lines recorded with `narrate` when asked, the 20 s assembled and graded in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_20s_preview_540x960.mp4`; review: the preview and a frame per shot.
5. **Finals** — the score in SoundCraft, both formats composed and exported, captions when there is a voice, posters, projects, `review.md`, `handoff.md` with the AI-content labels and sources; review: the posters, the end card at phone size and `review.md`.

## Look

- Palette and light taken from the official renders (warm late afternoon when they allow it); the grade of every shot matched to the main interior render.
- Generated close-ups: shallow focus, the background only a warm bokeh in the renders' palette.
- Never generated: a facade, a room, a window with a view, a balcony, a floor or anything that could be taken for the property; never legible text.

## Shot list

20.0 s.

| # | Seconds | G/R/P | Shot | What happens |
|---|---|---|---|---|
| 1 | 0.0–2.0 | G | Macro | A key on a plain tag drops into an open palm. `{{HOOK}}` on screen. |
| 2 | 2.0–4.5 | R | Exterior | The exterior render in parallax (the building cut out from the sky); `{{RENDER_LABEL}}`. |
| 3 | 4.5–6.5 | G | Close-up | Hands set a cup on a table, bokeh in the renders' palette. |
| 4 | 6.5–9.0 | R | Interior | The living-area render, a slow dolly; `{{RENDER_LABEL}}`. |
| 5 | 9.0–11.0 | P | View | A real photo of the view or the surroundings, a push-in. |
| 6 | 11.0–13.0 | G | Close-up | A potted plant being watered, sun in the drops. |
| 7 | 13.0–15.5 | R | Signature ★ | Day to dusk: two renders of the same view, a 1.0 s crossfade; one render only: a slow push-in on the strongest. `{{RENDER_LABEL}}`. |
| 8 | 15.5–17.5 | — | Facts | Up to two facts from `facts.md` as kinetic text over the brand color. |
| 9 | 17.5–20.0 | — | End card | Logo, `{{CTA}}`, the contact from the material. |

The lengths add up to 20.0 s (2.0 + 2.5 + 2.0 + 2.5 + 2.0 + 2.0 + 2.5 + 2.0 + 2.5). No P shot without a real photo: shot 5 then becomes a second interior render, labelled.

## Voice-over

Only when `{{VOICE_OVER}}` is yes: one warm narrator voice, never a clone of a real person, at most 2.5 words per second of each window, facts only from `facts.md`.

| Line | Window | Words at most |
|---|---|---|
| 1 | 2.0–4.5 | 6 |
| 2 | 6.5–9.0 | 6 |
| 3 | 13.0–15.5 | 6 |
| 4 (the contact) | 17.5–19.5 | 5 |

## Sound

- Music with music-for-video: warm piano ambient (about 84 BPM), the peak on the signature shot, ending on the last frame.
- Effects: the key (1), the cup (3), water (6).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 3 (fill the angle brackets from `commercial.md`):

```text
Image 1 = the main interior render: match its palette, light direction and color temperature only, not its room. Scene: <look bible, verbatim>.
Close-up: two adult hands set a ceramic cup on a wooden table, warm late-afternoon light from <side>, the background a soft bokeh in <the renders' palette> with no walls, windows, floors or furniture recognizable. Shallow depth of field, <aspect ratio>. No text, letters or logos anywhere, two well-formed hands.
```

## Craft rules

- No generated shot shows the property's space, the building, the view or the surroundings; architecture comes only from official renders and real photos.
- `{{RENDER_LABEL}}` small but legible in a corner for as long as each render is on screen, in every version.
- No generated child, ever; adults' hands only.
- Every figure (areas, prices, dates, number of homes) from `facts.md` with its source; nothing else stated.
- Renders are moved, never retouched to change what the property looks like.
- Each format composed for itself; text inside the safe band (skill social-formats).

## Checks

- The G/R/P table: every G shot checked zoomed in for walls, windows, floors or views; none.
- `{{RENDER_LABEL}}` present on every frame where a render is on screen (frames at the start and end of shots 2, 4 and 7).
- Every figure on screen found in `facts.md`.
- Facts and contact legible in a frame rendered 360 px wide.
- Exported length measured: 20.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, G/R/P per shot, the real sources, AI-content labels.
