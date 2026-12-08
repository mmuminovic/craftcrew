---
name: Fashion collection lifestyle with one AI model (30 s + 10 s)
category: AI commercial
description: A collection launch or seasonal lookbook in motion for clothing, shoes or bags: one fictional model in two real pieces, a garment-swap match cut, music and two supers, 30 s with a 10 s teaser. Plans first; you generate the model reference, stills and clips in your own AI image and video tool from the prompts it writes, and it does the edit, grade and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 30 s aspirational AI fashion commercial and a 10 s teaser for the `{{COLLECTION}}` collection by `{{BRAND}}`: one fictional adult model wears `{{GARMENT_A}}` and then `{{GARMENT_B}}`, the change happening on a match cut, with no voice, only music and two supers. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}` against the garments' photos, animate the real flat lays in EffectCraft, edit and grade in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, music-for-video and social-formats.

## Inputs

- `{{COLLECTION}}` — the collection's name as the brand writes it (required).
- `{{BRAND}}` — the brand (required).
- `{{GARMENT_A}}` and `{{GARMENT_B}}` — the two pieces shown, as named in the material (required).
- `{{AUDIENCE}}` — who the collection is for (optional; default: from the brand).
- `{{MODEL}}` — the fictional model: age range, hair, build, demeanor, and how the pieces are worn (layering, coverage, a head covering, styling) exactly as the brand's own photos show (optional; default: cast from the audience and the brand's photos).
- `{{SETTING}}` — one location with no landmark, signage or glass (optional; default: a quiet stone or plaster street at golden hour).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the collection's idea).
- `{{CTA}}` — a verb; `{{URL}}` and any price only from the material.
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the supers (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the collection).
- Material in `{{MATERIAL_FOLDER}}`:
  - `garment-a/` and `garment-b/` — each piece front, back, a fabric detail, a fastening detail, and on a mannequin or model so the real cut and length show (required).
  - `packshot/` — the real flat lays of both pieces, cut out (required for the closing shot).
  - `brand/` — the logo, `brand.json`, the fonts; the brand's own campaign photos for styling (optional).
  - `facts.md` — fabric, sizes, price, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, the garment locks, the model description, the shot list of both cuts; `storyboard.md` — a panel per shot.
2. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
3. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload and the note that the model is generated.
4. `{{SLUG}}_presenter.png` (the approved model reference), `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
5. `{{SLUG}}_commercial_30s_1080x1920.mp4`, `_1080x1350.mp4`, `{{SLUG}}_commercial_10s_1080x1920.mp4`, each with a poster PNG of the same name.
6. The music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
7. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with a garment lock per piece (color, pattern, length, cut, fastenings, seams) and the model description, and `storyboard.md`; without the garments' photos the phase stops there and lists them; review: the concept, the model description, the board and both supers.
2. **Model and still prompts** — the prompt for one full-body model reference (even light, neutral background, wearing `{{GARMENT_A}}`), one key-frame prompt per generated shot that names the reference by file, and `handoff.md` with the takes and their names (`assets/takes/stills/shotNN_a.png`, …; 3 takes each for 6a and 6b); review: the prompts, then the user generates the reference first and the takes with it.
3. **Stills** — the model reference chosen, the best take per shot judged zoomed in against the garment photos and the reference, 6a and 6b chosen as a pair, the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside the reference and the garment photos, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the flat lays animated in EffectCraft, the 30 s cut on the beat and graded in FilmCraft with a rough music bed, `{{SLUG}}_commercial_30s_preview_540x960.mp4`; review: the preview and a frame per shot.
5. **Finals** — the score in SoundCraft, the 10 s teaser cut new, both cuts composed per format and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, one frame per format and `review.md`.

## Look

- One `{{SETTING}}` with no landmarks, signage, shop windows, glass or wet ground.
- Golden hour: the sun low behind the model (backlight), warm bounce fill from the walls onto the face.
- Palette: the collection's colors from the photos, one neutral from the setting, deep shadow.
- Medium telephoto, shallow focus, soft grain, natural saturation.
- The model: one approved reference in every shot; plain styling with no text or logos except the brand's own as composited.

## Shot list

Main cut, 30.0 s, cut on the beat at 96 BPM where a cut falls near one.

| # | Seconds | Shot | What happens | Piece |
|---|---|---|---|---|
| 1 | 0.0–2.0 | Medium | The model already walking toward camera, the fabric moving. `{{HOOK}}` on screen. | A |
| 2 | 2.0–4.5 | Wide | The setting, the model small in frame, the sun behind. | A |
| 3 | 4.5–6.5 | Macro | The fabric in the wind against the light. | A |
| 4 | 6.5–9.0 | Profile tracking | Walking alongside a wall. | A |
| 5 | 9.0–11.0 | Detail | A hand passes over a fastening or seam, without opening it. | A |
| 6a | 11.0–13.0 | Signature ★ | Knee-up, the model starts a turn toward camera. | A |
| 6b | 13.0–15.5 | Signature ★ | The same framing and pose on the cut, now in B; the turn completes. | B |
| 7 | 15.5–18.0 | Wide | The model sits on steps, the sun at the edge of frame. | B |
| 8 | 18.0–20.0 | Close-up | The face, a smile that arrives late, a glance over the shoulder. | B |
| 9 | 20.0–22.5 | Top-down | An accessory from the collection beside the model; none in the collection: a longer fabric macro. | B |
| 10 | 22.5–25.0 | From behind | The model walks away, B against the light. | B |
| 11 | 25.0–27.0 | Packshot | The real flat lays of A and B as cut-out layers, parallax in EffectCraft. | real |
| 12 | 27.0–30.0 | End card | Logo, `{{COLLECTION}}`, `{{CTA}}`. | real |

The lengths add up to 30.0 s (2.0 + 2.5 + 2.0 + 2.5 + 2.0 + 2.0 + 2.5 + 2.5 + 2.0 + 2.5 + 2.5 + 2.0 + 3.0).

10 s teaser, new from the same takes: 1 (0.0–1.5) · 3 (1.5–3.0) · 6a and 6b (3.0–7.0) · 11 (7.0–8.0) · 12 (8.0–10.0); 1.5 + 1.5 + 4.0 + 1.0 + 2.0 = 10.0 s.

## Sound

- No voice. Music with music-for-video: a warm groove around 96 BPM, a hit on 0.0 s and on the 6a→6b cut, ending exactly on the last frame; a bounce per cut.
- Effects: footsteps on the ground, fabric in the wind.
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 6b (fill the angle brackets from `commercial.md`):

```text
Image 1 = real photo of {{GARMENT_B}}: exact color, pattern, length, cut, fastenings and seams. Image 2 = approved model reference: a fictional, non-identifiable person, not resembling any real individual; keep the face, hair, build and the way the piece is worn identical. Image 3 = approved key frame of shot 6a: copy its framing, pose and position exactly. Scene: <look bible, verbatim>.
Knee-up framing, the model mid-turn toward camera wearing {{GARMENT_B}}, the hem swinging slightly outward, low sun directly behind, warm bounce on the face. Shallow depth of field, soft grain, <aspect ratio>. No text, letters or logos on clothing or walls, two well-formed hands, no shop windows or reflections.
```

## Craft rules

- One angle (aspirational life) and one register (lifestyle).
- The garment lock is pasted unchanged into every prompt; a take where the color, length, cut or fastenings change is rejected.
- Dressing is never shown: B arrives on the cut, A does not return.
- No claim about fit, comfort or wear ("fits everyone", "all day") unless `facts.md` states it with a source; the model illustrates the look.
- One action and one camera move per shot; the scale changes on every cut.
- Supers only at the open and the end card, inside each format's safe band (skill social-formats).

## Checks

- Each piece's color sampled with the eyedropper in PhotoCraft on three stills and on its photo: the same color.
- A frame from the middle of every shot: the cut, length, pattern and fastenings as in the photos.
- The same face, hair, build and styling as the reference in every shot.
- No extra fingers, floating objects or reflections, zoomed in.
- 6a and 6b overlaid at 50 %: the body's position matches on the cut.
- Exported lengths measured: 30.0 s and 10.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, format, file, poster, generated shots, the note that the model is generated and the fit illustrative, and the AI-content label each platform needs.
