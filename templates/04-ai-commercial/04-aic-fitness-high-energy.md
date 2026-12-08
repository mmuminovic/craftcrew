---
name: High-energy sport or drink spot, almost wordless (15 s, 2 hooks)
category: AI commercial
description: Sports gear, training apparel, equipment or energy drinks launching to a young audience: hard light, a beat-cut edit, one fictional athlete, three kinetic supers and two hook versions of a 15 s spot. Plans first; you generate the athlete reference, stills and clips in your own AI image and video tool from the prompts it writes, and it does the edit, supers and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, promo-video, music-for-video, social-formats
plan_first: true
generator: true
---
Make a high-energy 15 s AI commercial for `{{PRODUCT}}` by `{{BRAND}}` in two hook versions: one fictional athlete uses the product in its one high-energy job, saturated color and hard light, the energy in the cut on a 120 BPM grid rather than in chaotic motion, almost no words. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, animate the real packshot in EffectCraft, cut on the beat in FilmCraft with kinetic supers and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, promo-video (supers and the cut), music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{USE}}` — the one high-energy thing the product is used for, as the material shows it (optional; default: from the product: a movement for gear and apparel, a pour and first sip for a drink).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{ATHLETE}}` — the fictional athlete: age range, build, hair, plain sportswear colors (optional; default: cast from the audience).
- `{{HOOK_A}}` and `{{HOOK_B}}` — two opening supers of at most four words, of two different hook types (optional; default: written from the key message and scored in `commercial.md`).
- `{{SUPER_2}}` and `{{SUPER_3}}` — two more supers of at most four words, facts from the material only (optional; default: written from `facts.md`).
- `{{CTA}}` — a verb; `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the supers (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, clips of 2–3 s cut shorter in the edit).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product: every color or variant shown, a detail of the material, the product in a hand or worn so its true size shows (required).
  - `packshot/` — the product cut out (default: made from the photos in PhotoCraft).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — what the product is, its variants, materials, any performance figure with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, product lock, athlete description, the shot list on the beat grid, the hook candidates with their scores; `storyboard.md` — a panel per shot.
2. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
3. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
4. `{{SLUG}}_presenter.png` (the approved athlete reference), `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
5. `{{SLUG}}_commercial_15s_hookA_1080x1920.mp4`, `{{SLUG}}_commercial_15s_hookB_1080x1920.mp4`, `{{SLUG}}_commercial_15s_hookA_1080x1080.mp4`, each with a poster PNG of the same name.
6. The music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
7. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with `{{USE}}` broken into the shots below and at least five hook candidates scored, the two chosen, and `storyboard.md`; without the product photos the phase stops there and lists them; review: the concept, the board, both hooks and every super.
2. **Athlete and still prompts** — the prompt for one athlete reference (full body, even light, plain sportswear with no text or logos) and one key-frame prompt per generated shot naming it by file, the takes and their names in `handoff.md` (`assets/takes/stills/shotNN_a.png`, …; 3 takes of shot 6); review: the prompts, then the user generates the reference first and the takes with it.
3. **Stills** — the athlete reference chosen, the best take per shot judged zoomed in, any visible logo composited from the packshot in PhotoCraft, the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside the reference and the photos, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the packshot animated in EffectCraft, hook A cut on the beat grid in FilmCraft with the supers and a rough beat, the speed ramp on shot 6, `{{SLUG}}_commercial_15s_hookA_preview_540x960.mp4`; review: the preview and frames at 0.0, 0.5, 1.0, 1.5 and 2.0 s.
5. **Finals** — the score in SoundCraft, hook B made by changing only the first second, every version composed and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: both hooks' first two seconds side by side, the posters and `review.md`.

## Look

- One space with matte surfaces (concrete, a matte floor, a track, a court, a trail), no mirrors, glossy floors or equipment with lettering or other brands.
- One hard key from high on one side (sharp shadows), a strong rim from the other, dust or spray in the beam.
- Palette: neutral greys and black, the product's color the only strong color, `{{ACCENT_COLOR}}` on the supers.
- High contrast, saturated, fine grain; the camera low and close.

## Shot list

15.0 s at 120 BPM: a beat is 0.5 s, the spot 30 beats, every cut on a beat. The generated clips are 2–3 s; the edit cuts them to these lengths.

| # | Seconds | Beats | Shot | What happens |
|---|---|---|---|---|
| 1 | 0.0–1.0 | 2 | Macro | The product's first action already under way (gripped, pulled, laced, cracked open). Hook A or B on screen. |
| 2 | 1.0–2.5 | 3 | Wide | The athlete as a silhouette in the space, a shaft of light. |
| 3 | 2.5–3.5 | 2 | Low | A first movement of `{{USE}}`. |
| 4 | 3.5–4.5 | 2 | Top-down | The product, or its variants, laid out on the floor. |
| 5 | 4.5–6.0 | 3 | Lateral tracking | A second movement of `{{USE}}`. `{{SUPER_2}}` on 4.5. |
| 6 | 6.0–8.5 | 5 | Signature ★ | The peak of `{{USE}}` in backlight, a speed ramp 100→40→100 % (`clip.speedDuration`). |
| 7 | 8.5–9.5 | 2 | Macro | The product's material under strain or in motion. |
| 8 | 9.5–11.5 | 4 | Medium | The athlete at rest, a breath, a late smile; the product beside them. `{{SUPER_3}}` on 9.5. |
| 9 | 11.5–13.0 | 3 | Packshot | The real packshot, a push-in and a hard light sweep. |
| 10 | 13.0–15.0 | 4 | End card | Logo and `{{CTA}}` for the full 2.0 s. |

The beats add up to 30 (2 + 3 + 2 + 2 + 3 + 5 + 2 + 4 + 3 + 4) and the seconds to 15.0.

## Sound

- No voice. Music with music-for-video: a hard electronic beat at 120 BPM, a hit on 0.0 s, a whoosh on every fast move, a riser into shot 6, the peak on the packshot, a stop on the last frame.
- Effects on their frames: the product's own sound on shot 1, a footstep on shot 5, a breath on shot 8.
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 6 (fill the angle brackets from `commercial.md`):

```text
Image 1 = real photo of {{PRODUCT}}: exact color, shape, size and material. Image 2 = approved athlete reference: a fictional, non-identifiable person, not resembling any real individual; same face, hair and plain sportswear with no text or logos. Scene: <look bible, verbatim>.
Low angle, medium-wide: the athlete at the peak of <the signature movement>, the product clearly in use, a hard shaft of light from behind so the outline glows, dust hanging in the beam. High contrast, saturated product color, fine grain, <aspect ratio>. No text, letters or logos anywhere, two well-formed hands, no mirrors.
```

## Craft rules

- One angle (high energy) and one register: saturated, hard light, fast cuts; each shot holds one controlled movement.
- No jumps, flips, throws or spins of the product: generated motion breaks; a state change happens on the cut.
- Soft products bend and stretch, rigid ones never do; packaging is never opened on camera (cut to it already open).
- Two hands, counted in every take; the athlete is an actor, never shown as a customer.
- No result or performance claim ("faster", "lose weight", "more energy") unless `facts.md` states it with a source.
- Supers kinetic but legible (promo-video), inside each format's safe band (skill social-formats).
- Hook B differs from hook A in its first second only; the rest of the spot is the same edit.

## Checks

- Frames at 0.0, 0.5, 1.0, 1.5 and 2.0 s of each hook, side by side: each opening reads without sound and the two hooks differ.
- The product the same color, size and shape in every shot as in the photos; the same face as the reference.
- No extra fingers or limbs in shots 1 and 6, zoomed in.
- Every cut on a beat: the cut times read from the FilmCraft sequence, each a multiple of 0.5 s.
- No shot sits still (a frame at the start and the end of each shot differs).
- Exported lengths measured: 15.0 s each; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, hook, format, file, poster, generated shots, AI-content labels.
