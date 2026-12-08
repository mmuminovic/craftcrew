---
name: Toy in a miniature world, no generated children (15 s)
category: AI commercial
description: Toys, children's products or educational games where no child may be generated: the toy lives in a handmade miniature world with a stop-motion step, an adult's hands in two shots, 15 s in 9:16 and 1:1. Plans first; you generate the stills and clips in your own AI image and video tool from the prompts it writes, and it does the stepped motion, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, music-for-video, voice-over, social-formats
plan_first: true
generator: true
---
Make a playful 15 s AI commercial for `{{PRODUCT}}` by `{{BRAND}}`: the toy lives in a miniature world of felt, wood and paper, selected shots get a stop-motion step in the edit, and no child appears in any generated shot; the only hands are those of one fictional adult, in two shots. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}` against the real toy, give the stepped shots their frame rate in EffectCraft, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, music-for-video and social-formats, and voice-over when the user asks for the closing line.

## Inputs

- `{{PRODUCT}}` — the toy as it is called on the box (required).
- `{{BRAND}}` — the brand (required).
- `{{AGE}}` — the age the toy is for, exactly as on the box or its certificate (required on the end card; missing: MISSING, never guessed).
- `{{WORLD}}` — the miniature world's materials and one landmark of it (optional; default: felt hills, cotton clouds, a card sky and a house of blocks, in the toy's colors).
- `{{AUDIENCE}}` — the parents or buyers the spot speaks to (optional; default: from the brand).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the toy's play idea).
- `{{CTA}}` — a verb; `{{URL}}` only from the material.
- `{{CLOSING_LINE}}` — one spoken line at the end (optional; default: none; when wanted, written from the facts).
- `{{TONE}}` — three words (optional; default: playful, warm, gentle); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the on-screen text and voice (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the toy).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real toy: all its pieces laid out from above, assembled in three-quarter view, a material detail, its colors (required: without the top-down of every piece the model invents extra ones).
  - `packshot/` — the toy and its box cut out (default: cut out in PhotoCraft).
  - `footage/` — the user's own footage of a real child playing, with written parental consent (optional; never generated).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — age, materials and finishes, safety certificates, number of pieces, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, product lock with the count and color of every piece, the shot list, the stepped shots marked; `storyboard.md` — a panel per shot.
2. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
3. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
4. `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
5. `{{SLUG}}_commercial_15s_1080x1920.mp4` and `_1080x1080.mp4`, each with a poster PNG of the same name.
6. The music WAV with stems, the closing line WAV when asked; the SoundCraft session, the FilmCraft and EffectCraft projects.
7. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) and `storyboard.md`; without the top-down photo of every piece the phase stops there and lists it; review: the concept, the board, the end card's age and every word on screen.
2. **Still prompts** — one key-frame prompt per generated shot, the signature shot as one still per assembly step, and `handoff.md` with the takes and their names (`assets/takes/stills/shotNN_a.png`, …); review: the prompts, then the user generates the takes.
3. **Stills** — the best take per shot judged zoomed in against the photos (shape, color and count of every piece), the stills and contact sheet, the motion prompts (smooth motion; the step is added in the edit) and the clips in `handoff.md`; review: the contact sheet beside the top-down photo, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the stepped shots rendered from an EffectCraft comp at 12 fps (`comp.new` with `frameRate: 12`) and placed in the 24 or 30 fps sequence, the packshot animated, the 15 s assembled in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_15s_preview_540x960.mp4`; review: the preview and a frame per shot.
5. **Finals** — the score in SoundCraft with a pop on every step, the closing line with `narrate` when asked, both formats composed and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, the end card at phone size and `review.md`.

## Look

- `{{WORLD}}`: handmade textures in shallow focus, like macro photographs of miniatures.
- High key, soft warm light from high on one side like a window, gentle shadows.
- Palette: the toy's own colors, cream and one soft color from the world.
- Never: text, letters on blocks unless the real toy has them (then composited from the photos), plastic shine, screens.

## Shot list

15.0 s.

| # | Seconds | Shot | What happens | Step |
|---|---|---|---|---|
| 1 | 0.0–1.5 | Macro | The toy peeks out from behind part of the world, moving from the first frame. `{{HOOK}}` on screen. | — |
| 2 | 1.5–3.5 | Wide | The whole miniature world, the toy small in the center. | — |
| 3 | 3.5–5.5 | Top-down | The toy's pieces laid out in a circle, exactly as many as the photo shows. | 12 fps |
| 4 | 5.5–8.0 | Signature ★ | The pieces assemble themselves into the toy, one cut per piece, each already in place on its cut. | 12 fps |
| 5 | 8.0–10.0 | Close-up | An adult hand pushes the toy across the world (one move). | — |
| 6 | 10.0–11.5 | Macro | The material and the paint, a sliding move. | — |
| 7 | 11.5–13.0 | Packshot | The real toy and box, a push-in. | — |
| 8 | 13.0–15.0 | End card | Logo, the age `{{AGE}}`, `{{CTA}}`. | — |

The lengths add up to 15.0 s (1.5 + 2.0 + 2.0 + 2.5 + 2.0 + 1.5 + 1.5 + 2.0). The hands appear in shots 5 and, if needed, 7 only.

## Sound

- Music with music-for-video: a cheerful mallet tune (about 112 BPM), a short pop on every stepped cut, ending on the last frame.
- Effects: the material on the world (4), wheels or feet on felt (5).
- `{{CLOSING_LINE}}` only when asked: at most 5 words over 13.0–15.0 s, one warm narrator voice, never a clone of a real person.
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 3 (fill the angle brackets from `commercial.md`):

```text
Image 1 = real top-down photo of every piece of {{PRODUCT}}: exact count, shape, size and color of each; no piece added or left out. Product: <product lock, verbatim>. Scene: <look bible, verbatim>.
Straight top-down view: the pieces laid out in a neat circle on <the world's ground>, soft warm high-key light from <side>, gentle shadows, macro shallow focus at the edges of frame. <aspect ratio>. No text, letters or numbers anywhere unless on the real pieces, no children, no hands, no plastic shine.
```

## Craft rules

- No generated child or child's body part, ever; real children only from `footage/`, with written parental consent recorded in `commercial.md`.
- Every piece has the shape, color and count of the photo; a take with an extra or missing piece is rejected.
- The age, materials and certificates on screen exactly as `facts.md` states them; no claim about learning, development or safety beyond it.
- Generate smooth motion; the stop-motion charm is the 12 fps step in the edit, only on the shots marked.
- One action and one camera move per shot; the scale changes on every cut.
- Each format composed for itself; text inside the safe band (skill social-formats).

## Checks

- Every generated shot checked zoomed in for a child or child's body part: none.
- The pieces counted on shots 3 and 4 against the top-down photo; colors sampled with the eyedropper.
- The stepped shots stepped (each image held for 2 frames at 24 fps, 2 or 3 at 30 fps, read frame by frame), the others smooth.
- The age on the end card matches `facts.md` word for word and is legible in a frame rendered 360 px wide.
- Exported length measured: 15.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, generated shots, AI-content labels.
