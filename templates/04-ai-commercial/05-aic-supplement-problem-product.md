---
name: Supplement or wellness product as a daily ritual, no miracles (20 s)
category: AI commercial
description: Supplements, protein, teas or vitamins where claims are regulated: a routine moment, the product as part of the day, only the claims the material approves, the required disclaimer on the end card, narration. Plans first; you generate the presenter reference, stills and clips in your own AI image and video tool from the prompts it writes, and it does the label, voice, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 20 s AI commercial for `{{PRODUCT}}` by `{{BRAND}}` that shows it as a habit inside an ordinary day: a small routine friction, the product prepared and taken as part of the routine, and the day going on, with no change in the person shown as its effect. Narration in `{{LANGUAGE}}`; only the claims in `{{APPROVED_CLAIMS}}`, word for word. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, composite the real pack in PhotoCraft and EffectCraft, record the lines with `narrate`, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, voice-over, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{APPROVED_CLAIMS}}` — the claims the spot may make, word for word, each with its source in `{{CLAIMS_SOURCE}}` (optional; none given: the spot makes no health or effect claim and speaks only of taste, ingredients as listed on the pack, and the ritual).
- `{{MANDATORY_DISCLAIMER}}` — the disclaimer the market requires, word for word from the user's material (required when the material or the user names one; missing: MISSING in `commercial.md` and `handoff.md`, never written by you).
- `{{ROUTINE}}` — the everyday moment where the product fits (optional; default: from the audience; a routine moment such as a rushed morning or a packed bag, never a symptom).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{PRESENTER}}` — the fictional adult: age range, look, plain clothing (optional; default: cast from the audience).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the routine).
- `{{CTA}}` — a verb; `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: calm, friendly, honest); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real pack (front, three-quarter, lid) and of the product prepared, so its real color shows (required).
  - `packshot/` — the pack cut out (default: cut out from the front photo in PhotoCraft).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — ingredients as listed, flavor, dose and how it is taken, the approved claims and the disclaimer, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, the claims table (claim, word for word, source), look bible, product lock, presenter description, shot list with lines; `storyboard.md` — a panel per shot.
2. `vo-script.md` — every line with its window and word count.
3. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
4. `handoff.md` — what the user generates and where the takes go; the claims and disclaimer for the user's own legal check; at the end, the AI-content labels for upload.
5. `{{SLUG}}_presenter.png`, `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
6. `{{SLUG}}_commercial_20s_1080x1920.mp4` and `_1080x1350.mp4`, each with a poster PNG of the same name.
7. The narration WAVs and the `.srt`; the music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
8. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with the claims table, `storyboard.md` and `vo-script.md`; without the pack photos the phase stops there and lists them; review: the concept, the board, every line and super word for word, the claims and the disclaimer.
2. **Presenter and still prompts** — the prompt for one presenter reference and one key-frame prompt per generated shot naming it by file, the takes and their names in `handoff.md` (`assets/takes/stills/shotNN_a.png`, …); review: the prompts, then the user generates the reference first and the takes with it.
3. **Stills** — the reference chosen, the best take per shot judged zoomed in, the pack composited from the packshot in PhotoCraft, the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside the reference and the photos, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the packshot animated in EffectCraft, the lines recorded with `narrate` and measured, the 20 s assembled in FilmCraft with the end card and disclaimer and a rough sound bed, `{{SLUG}}_commercial_20s_preview_540x960.mp4`; review: the preview, the line lengths and the end card at phone size.
5. **Finals** — the score in SoundCraft ducked under the voice, captions from the `.srt`, both formats composed and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, one frame per format and `review.md`.

## Look

- One everyday setting from `{{ROUTINE}}` (a kitchen, a desk, a hallway), matte surfaces, soft low sun from one side, fill bounced from a wall.
- Palette: warm neutrals, the product's real prepared color, `{{ACCENT_COLOR}}` on one prop.
- Natural saturation, gentle contrast; screens in frame are off and matte black.
- Never: legible text, floating pills or powder, medical symbols, lab coats, scales, measuring tapes or bodies shown as results.

## Shot list

20.0 s.

| # | Seconds | Shot | What happens | Source |
|---|---|---|---|---|
| 1 | 0.0–2.0 | Medium close-up | The routine friction under way (rushing, searching, a crowded counter). `{{HOOK}}` on screen; line 1 from 0.2 s. | generated |
| 2 | 2.0–4.0 | Wide | The setting with the presenter in it, the low sun. | generated |
| 3 | 4.0–6.0 | In hand | The closed pack taken from a shelf or bag toward the light. Pack composited. | generated + packshot |
| 4 | 6.0–8.5 | Signature ★, top-down | The product already prepared (stirred, poured, in the glass), its color settling. | generated |
| 5 | 8.5–10.5 | Macro | An ingredient as listed on the pack, or the texture of the prepared product. | generated |
| 6 | 10.5–12.5 | Medium | The presenter takes it as part of the routine; their expression the same as before. | generated |
| 7 | 12.5–15.0 | Wide | The routine goes on: the presenter picks up the next task. | generated |
| 8 | 15.0–17.0 | Packshot | The real pack and the prepared product, a push-in. | packshot |
| 9 | 17.0–20.0 | End card | Logo, `{{CTA}}`, `{{MANDATORY_DISCLAIMER}}` for the full 3.0 s. | packshot |

The lengths add up to 20.0 s (2.0 + 2.0 + 2.0 + 2.5 + 2.0 + 2.0 + 2.5 + 2.0 + 3.0). The pack is never opened on camera: closed in shot 3, prepared on the cut to shot 4.

## Narration

One calm, friendly narrator voice, never a clone of a real person. At most 2.5 words per second of each window; only approved claims, word for word.

| Line | Window | Words at most |
|---|---|---|
| 1 (the routine) | 0.2–3.8 | 9 |
| 2 (what it is: ingredients, flavor, or an approved claim) | 6.0–10.5 | 11 |
| 3 (the ritual and the brand) | 12.5–16.5 | 10 |

When the disclaimer must also be spoken, it is a fourth line from 17.0 s, read at the narrator's normal pace; when it does not fit before 20.0 s, the end card is held longer and the change is recorded in `commercial.md`.

## Sound

- Music with music-for-video: quiet and warm (about 90 BPM), ducked under the voice, ending on the last frame.
- Effects on their frames: the pack taken out (3), the product prepared (4), the routine continuing (7).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 4 (fill the angle brackets from `commercial.md`):

```text
Image 1 = real photo of {{PRODUCT}} prepared: the exact color and texture. Scene: <look bible, verbatim>.
Straight top-down view of the prepared product in <its glass, cup or bowl> on a matte surface, its color swirling slowly and settling, low sun from <side> laying soft light across the surface. Natural saturation, gentle contrast, shallow depth of field, <aspect ratio>. No text, numbers, logos or symbols anywhere, no pills or powder in the air.
```

## Craft rules

- The solution is a habit, not a transformation: no tiredness, pain, mood or body that changes after the product; no before/after; no person shown feeling an effect.
- `{{ROUTINE}}` is about time and habit, never a symptom the product would treat.
- The presenter is a fictional actor in a role: no testimonial or first-person experience, no ratings, numbers or results.
- Every spoken and written claim is in the claims table with its source, word for word; nothing else is claimed.
- The disclaimer is legible for at least 3 s inside each format's safe band (skill social-formats), in `{{BODY_FONT}}` at a size that reads on a phone.
- The pack's label never goes into a prompt; the readable pack is the real packshot.

## Checks

- Every spoken and written claim found in the claims table, with its source.
- The disclaimer on screen for at least 3.0 s (frame numbers read from the sequence) and legible in a frame rendered 360 px wide.
- Shots 6 and 7 compared with shot 1: no change in the presenter shown as an effect.
- The pack the same in every shot as in the photos; no generated letters; the same presenter as the reference.
- Every narration clip's measured length inside its window.
- Exported length measured: 20.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, generated shots, claims used with sources, the disclaimer's on-screen seconds, AI-content labels.
