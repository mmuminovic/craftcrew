---
name: App life-benefit spot with real screens (20 s)
category: AI commercial
description: Any mobile app (finance, banking, budgeting …) where no screen may be generated: AI shots show the benefit in a fictional character's day, every screen is the app's real recording composited in, with narration and the required disclaimer. Plans first; you generate the stills and clips in your own AI tool from its prompts, it does the rest in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 20 s AI commercial for the app `{{PRODUCT}}` by `{{BRAND}}`: generated shots show the benefit in the life of one fictional character, and everything on a phone screen is a real recording of the app, composited and tracked in EffectCraft; not a single screen is generated. Narration in `{{LANGUAGE}}`. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, build the screen composites, record the lines with `narrate`, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, voice-over, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the app's name as in the store (required).
- `{{BRAND}}` — the company behind it (required; default: the app's name).
- `{{FEATURE_1}}` and `{{FEATURE_2}}` — the two features shown, each with its recording in `screen/` (required).
- `{{PROBLEM}}` — the everyday friction the app removes, as a situation (optional; default: from the features).
- `{{CHARACTER}}` — the fictional adult: age range, look, plain clothing (optional; default: cast from the audience).
- `{{AUDIENCE}}` — who the app is for (optional; default: from the material).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the problem).
- `{{CTA}}` — a verb (such as download); `{{URL}}` and the price or "free" only from the material.
- `{{LEGAL_DISCLAIMER}}` — the regulatory text the category needs, word for word from the user's material (required for financial, health or other regulated apps; missing: MISSING in `commercial.md` and `handoff.md`, never written by you).
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screen/` — portrait screen recordings at the phone's native resolution, one per feature, made on a demo account with obviously fictional data and no personal names, and screenshots (required).
  - `brand/` — the app icon, the logo, `brand.json`, the fonts.
  - `facts.md` — what the app does (existing features only), price, platforms, the disclaimer, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, character description, shot list with each recording's in and out points, lines; `storyboard.md` — a panel per shot.
2. `vo-script.md` — every line with its window and word count.
3. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
4. `handoff.md` — what the user generates and where the takes go, the disclaimer for the user's legal check, and, at the end, the AI-content labels for upload.
5. `{{SLUG}}_presenter.png`, `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
6. `{{SLUG}}_commercial_20s_1080x1920.mp4` and `_1080x1350.mp4`, each with a poster PNG of the same name.
7. The narration WAVs and the `.srt`; the music WAV with stems; the SoundCraft session, the FilmCraft project and the EffectCraft project with the screen composites.
8. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with each recording's in and out points chosen from the files, `storyboard.md` and `vo-script.md`; without the screen recordings the phase stops there and lists them; review: the concept, the board, every line word for word and the disclaimer.
2. **Character and still prompts** — the prompt for one character reference and one key-frame prompt per generated shot naming it by file (phones generic, screens off and matte black), the takes and their names in `handoff.md` (`assets/takes/stills/shotNN_a.png`, …); review: the prompts, then the user generates the reference first and the takes.
3. **Stills** — the reference chosen, the best take per shot judged zoomed in, the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside the reference, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the screen recordings corner-pinned and tracked onto the phones in EffectCraft, the fullscreen recordings framed, the lines recorded with `narrate` and measured, the 20 s assembled in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_20s_preview_540x960.mp4`; review: the preview and the composites frame by frame.
5. **Finals** — the score in SoundCraft ducked under the voice, captions from the `.srt`, both formats composed and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, the end card at phone size and `review.md`.

## Look

- Two places of one neighborhood (a home and a coffee shop), late afternoon, soft window light from one side.
- Palette: warm neutrals, `{{PRIMARY_COLOR}}` only on props (a scarf, a cup).
- Natural saturation, gentle contrast.
- The phone in generated shots is generic, with no logo, its screen off and matte black (it gets the real recording by composite) or turned away from camera.
- Never: banknotes or cards in close-up, account numbers, bank or other brand logos, legible receipts or papers.

## Shot list

20.0 s.

| # | Seconds | Shot | What happens | Source |
|---|---|---|---|---|
| 1 | 0.0–2.0 | Close-up | The character meets `{{PROBLEM}}` (papers with no legible text, a frown). `{{HOOK}}` on screen; line 1 from 0.2 s. | generated |
| 2 | 2.0–4.0 | Top-down | The table, the phone among the papers, screen down. | generated |
| 3 | 4.0–6.5 | Medium | The character turns the phone toward themselves (screen to them, not the camera). | generated |
| 4 | 6.5–9.5 | Signature ★ | A match cut from the phone in hand to the fullscreen recording of `{{FEATURE_1}}`. | real recording |
| 5 | 9.5–12.0 | Wide | The character relaxed in the coffee shop, the phone on the table screen down. | generated |
| 6 | 12.0–14.0 | Macro | The phone beside a cup, the recording of `{{FEATURE_2}}` corner-pinned onto its screen. | generated + recording |
| 7 | 14.0–16.5 | Fullscreen | The recording of `{{FEATURE_2}}`. | real recording |
| 8 | 16.5–18.0 | Packshot | The real app icon on `{{PRIMARY_COLOR}}`, scale 85→100 %. | real |
| 9 | 18.0–20.0 | End card | Logo, `{{CTA}}`, the store badges from the material, `{{LEGAL_DISCLAIMER}}`. | real |

The lengths add up to 20.0 s (2.0 + 2.0 + 2.5 + 3.0 + 2.5 + 2.0 + 2.5 + 1.5 + 2.0). Fullscreen recordings get rounded corners, a soft shadow and a clean status bar.

## Narration

One narrator voice, never a clone of a real person. At most 2.5 words per second of each window; only features that exist.

| Line | Window | Words at most |
|---|---|---|
| 1 (the problem) | 0.2–3.8 | 9 |
| 2 (`{{FEATURE_1}}`) | 6.5–9.5 | 7 |
| 3 (`{{FEATURE_2}}`) | 12.0–16.0 | 10 |
| 4 (the app's name) | 16.5–18.0 | 3 |

## Sound

- Music with music-for-video: light pop (about 110 BPM), ducked under the voice, a whoosh on the match cut, ending on the last frame.
- Effects: papers (1–2), a cup set down (5).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 3 (fill the angle brackets from `commercial.md`):

```text
Image 1 = approved character reference: a fictional, non-identifiable person, not resembling any real individual; identical face, hair and plain clothing with no text. Scene: <look bible, verbatim>.
Medium shot: the character at a table holds a generic phone with no logo, turning its screen toward their face; the screen is matte black, angled away from the camera. Soft window light from <side>, natural saturation, shallow depth of field, <aspect ratio>. No text, numbers, logos, banknotes or cards anywhere, two well-formed hands.
```

## Craft rules

- One angle (aspirational life, problem then product) and one register (natural, warm).
- Not one generated screen with content; a finger never taps a generated screen; app content only from the real recordings.
- The character is an actor in a role, never a user giving a testimonial; no amount, balance or result that reads as a real person's.
- Only features that exist, as `facts.md` states them; no rate, return or saving promised.
- The disclaimer legible on the end card for its full 2.0 s, inside each format's safe band (skill social-formats).
- The recordings are never sped up beyond what keeps them readable; their in and out points in `commercial.md`.

## Checks

- Every frame of every screen checked: real recording only, no generated content.
- The composite on shot 6 tracked frame by frame: the corners stay on the screen, nothing slides.
- No figure on screen that looks like a real person's result; no personal names.
- The disclaimer on screen for 2.0 s and legible in a frame rendered 360 px wide.
- Every narration clip's measured length inside its window; the same character as the reference.
- Exported length measured: 20.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, generated and real shots, recordings used with in and out points, AI-content labels.
