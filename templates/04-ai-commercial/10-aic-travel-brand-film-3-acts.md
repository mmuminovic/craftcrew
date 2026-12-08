---
name: Travel brand film in three acts (60 s + 15 s)
category: AI commercial
description: Travel agencies, hotels, tours or carriers: a three-act film where the user's real footage carries every place and generated shots only a fictional traveler's neutral moments, with narration, plus a vertical 15 s. Plans first; you generate the stills and clips in your own AI tool from its prompts, it does the moves on the real material, voice, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 60 s brand film for `{{BRAND}}` about travel to `{{DESTINATION}}`, in three acts (longing, arrival, stillness), each opening with its own re-hook, and a new 15 s vertical film from the same shots. The destination is never generated: every shot that shows a real place, the stay or the service is the user's real photo or clip, moved in EffectCraft. Generated shots show only a fictional traveler in neutral moments with no recognizable background. You plan the film, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, animate the real material, record the narration with `narrate`, edit and match the grade in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, voice-over, music-for-video and social-formats.

## Inputs

- `{{BRAND}}` — the travel brand (required).
- `{{DESTINATION}}` — the place, as the brand names it (required).
- `{{PRODUCT}}` — what is sold: the trip, the stay, the tour or the route (optional; default: from the material).
- `{{TRAVELER}}` — the fictional traveler: age range, look, plain clothing and bag with no logos (optional; default: cast from the audience).
- `{{AUDIENCE}}` — who the film is for (optional; default: from the brand).
- `{{OFFER}}` and `{{CTA}}` — the end card's offer and verb; prices, dates and `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: warm, unhurried, honest); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of at most 3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the brand and destination).
- Material in `{{MATERIAL_FOLDER}}`:
  - `destination/` — at least 20 real photos and clips of the place, the route and local life, each with its owner or license (required).
  - `stay/` — real photos or clips of what is sold (the hotel and its rooms, the cabin, the tour) (required when the film shows it).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — the offer, prices, dates, what is included, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, traveler description, the shot list with G (generated) or R (real) per shot and each real file's name, the lines; `storyboard.md` — a panel per shot.
2. `vo-script.md` — every line with its window and word count.
3. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
4. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
5. `SOURCES.md` — every real shot with its file, owner or license.
6. `{{SLUG}}_presenter.png`, `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
7. `{{SLUG}}_commercial_60s_1920x1080.mp4` and `{{SLUG}}_commercial_15s_1080x1920.mp4`, each with a poster PNG of the same name.
8. The narration WAVs and the `.srt`; the music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
9. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with a real file chosen for every R shot, `SOURCES.md`, `storyboard.md` and `vo-script.md`; without enough real destination material the phase stops there and lists what is missing, never filling the gap with a generated place; review: the concept, the board, every line word for word, the G/R table.
2. **Traveler and still prompts** — the prompt for one traveler reference and one key-frame prompt per G shot naming it by file, each with a background that cannot be recognized, the takes and their names in `handoff.md` (`assets/takes/stills/shotNN_a.png`, …); review: the prompts, then the user generates the reference first and the takes.
3. **Stills and real material** — the reference chosen, the best take per G shot judged zoomed in, the real photos cut into layers for parallax, the stills and contact sheet with the real frames beside them, the motion prompts and the clips in `handoff.md`; review: the contact sheet (G and R side by side for the grade), then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the camera moves on the real material in EffectCraft, the narration recorded with `narrate` and measured, the 60 s assembled in FilmCraft and graded to the hero real photo, a rough sound bed, `{{SLUG}}_commercial_60s_preview_960x540.mp4`; review: the preview and the three re-hooks.
5. **Finals** — the score in SoundCraft, the 15 s built new and reframed for vertical, captions from the `.srt`, both films exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, the 15 s and `review.md`.

## Look

- Warm natural light (golden hour or early morning); the palette taken from the real destination photos.
- Every shot, G or R, graded to one hero real photo (`lumetri.applyMatch`), soft grain, natural saturation.
- Generated shots: close framing, shallow focus, backgrounds that show no place (bokeh, a plain wall, a window blurred by rain).
- Never: legible signs, tickets or passports in close-up, vehicles or aircraft of recognizable companies, a generated landmark.

## Shot list

60.0 s in three acts.

| # | Seconds | G/R | Shot | What happens |
|---|---|---|---|---|
| 1 | 0.0–2.5 | G | Close-up | The traveler on a commute, rain on a fogged window (no reflections), the gaze drifts. |
| 2 | 2.5–5.0 | R | Photo | One real photo of the destination flashes like a thought, push-in 100→110 %. |
| 3 | 5.0–8.0 | G | Top-down | A bag filling (the things already inside on the cut). |
| 4 | 8.0–11.0 | G | Medium | The traveler closes the front door, hallway light. |
| 5 | 11.0–14.0 | G | Macro | A hand on a window in transit, the landscape in bokeh. |
| 6 | 14.0–17.0 | R | Wide | The real route toward the destination. |
| 7 | 17.0–20.0 | G | POV | Out of the window in transit, the light flickering. |
| 8 | 20.0–23.0 | R | Wide | Act 2 re-hook: the real arrival (a street, a harbor, a square). |
| 9 | 23.0–26.0 | G | Medium | The traveler pauses, a smile that arrives late; background unrecognizable. |
| 10 | 26.0–29.0 | R | Photo | The real stay or service, parallax from cut-out layers. |
| 11 | 29.0–32.0 | R | Interior | The real room or cabin, a slow dolly. |
| 12 | 32.0–35.0 | G | Close-up | Hands around a cup outdoors; background unrecognizable. |
| 13 | 35.0–38.0 | R | Signature ★ | The finest real view, a slow push-in. |
| 14a | 38.0–40.0 | R | Medium | Real local food or a market. |
| 14b | 40.0–42.0 | G | Close-up | Hands pick up one item; background unrecognizable. |
| 15 | 42.0–46.0 | R | Wide | Act 3 re-hook: a calm real wide; ambience only, the music out from 42.0 to 43.5 s. |
| 16 | 46.0–49.0 | G | Silhouette | The traveler in backlight at sunset, no recognizable background. |
| 17 | 49.0–53.5 | R | Montage | Three real shots of 1.5 s each, the music building. |
| 18 | 53.5–56.5 | R | Photo | The best real photo; the logo comes in. |
| 19 | 56.5–60.0 | — | End card | Logo, `{{OFFER}}`, `{{CTA}}`. |

Act 1 runs 0.0–20.0 s (2.5 + 2.5 + 3.0 + 3.0 + 3.0 + 3.0 + 3.0), act 2 20.0–42.0 s (3.0 × 6 + 2.0 + 2.0), act 3 42.0–60.0 s (4.0 + 3.0 + 4.5 + 3.0 + 3.5): 60.0 s in all.

15 s vertical film, new from the same shots: 1 (0.0–2.5) · 2 (2.5–4.5) · 9 (4.5–7.0) · 13 (7.0–10.0) · 16 (10.0–12.5) · 19 (12.5–15.0); 2.5 + 2.0 + 2.5 + 3.0 + 2.5 + 2.5 = 15.0 s, every shot reframed for 9:16.

## Narration

One warm storytelling narrator voice, never a clone of a real person. At most 2.5 words per second of each window; only what `facts.md` and the material state, no superlatives about the place that the brand cannot prove.

| Film | Line | Window | Words at most |
|---|---|---|---|
| 60 s | 1 | 0.5–4.5 | 10 |
| 60 s | 2 | 8.0–13.0 | 12 |
| 60 s | 3 | 14.5–19.0 | 11 |
| 60 s | 4 (act 2 re-hook) | 20.0–23.0 | 7 |
| 60 s | 5 | 26.0–31.5 | 13 |
| 60 s | 6 | 35.0–41.5 | 16 |
| 60 s | 7 (act 3 re-hook) | 43.5–46.0 | 6 |
| 60 s | 8 | 49.0–53.0 | 10 |
| 60 s | 9 (the offer) | 56.5–59.5 | 7 |
| 15 s | 1 | 0.3–4.3 | 10 |
| 15 s | 2 | 7.0–12.0 | 12 |
| 15 s | 3 (the offer) | 12.7–14.7 | 5 |

## Sound

- Music with music-for-video: cinematic ambient (about 76 BPM), quieter in act 3, out from 42.0 to 43.5 s, the peak on shot 18, ending on the last frame; a bounce per film.
- Effects and ambience: rain (1), transit (5, 7), the sea or the street (8, 15), a footstep (9).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 12 (fill the angle brackets from `commercial.md`):

```text
Image 1 = approved traveler reference: a fictional, non-identifiable person, not resembling any real individual; identical hands, sleeves and clothing. Image 2 = the hero real photo of the destination: match its light, color temperature and palette only, not its place. Scene: <look bible, verbatim>.
Close-up: two hands around a ceramic cup on a table outdoors, warm low sun from <side>, the background a soft warm bokeh with no recognizable buildings, signs or landscape. Shallow depth of field, soft grain, natural saturation, 16:9. No text, letters or logos anywhere, two well-formed hands.
```

## Craft rules

- No generated shot shows a real place, the stay or anything a buyer could take as proof of the destination.
- Stock only for general textures (sky, sea in close-up) with its source and license in `SOURCES.md`, never in place of the brand's own stay or the destination.
- The traveler is an actor in a role, never a customer; no testimonial.
- No promise the brand does not make ("the best beach in the world"); prices and dates only from `facts.md`.
- Each act opens with its re-hook; act 3 breathes (air in the narration, the music out at its start).
- The 15 s is a new vertical story, each shot recomposed for 9:16, text inside the safe band (skill social-formats).

## Checks

- The G/R table: every G shot's background checked zoomed in for a recognizable place, sign or text; none.
- The same traveler as the reference in every G shot.
- One grade: a frame from each act beside the hero real photo.
- The three re-hooks in place at 0.0, 20.0 and 42.0 s.
- Every narration clip's measured length inside its window.
- Every real shot listed in `SOURCES.md` with its owner or license.
- Exported lengths measured: 60.0 s and 15.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: film, length, format, file, poster, G/R per shot, AI-content labels.
