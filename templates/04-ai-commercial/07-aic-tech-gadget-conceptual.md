---
name: Tech device conceptual spot in dark space (15 s + 30 s)
category: AI commercial
description: Any device sold on design and engineering: the product floats in a dark, cold space with rings of light; a 15 s spot and a 30 s version that adds five shots with a fictional user. Plans first; you generate the stills and clips in your own AI tool from its prompts, it does the label, screens, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, product-photo, music-for-video, social-formats
plan_first: true
generator: true
---
Make a conceptual AI commercial for `{{PRODUCT}}` by `{{BRAND}}`: the device floats in a dark, cold space, rings of light, precise slow moves. First a 15 s spot, then a 30 s version that keeps its first four shots and adds five new shots of a fictional user. You plan both cuts together, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, composite the real label and any screen in PhotoCraft and EffectCraft, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, product-photo, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the device as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{OPEN_STATE}}` — the device's other state for the signature cut (open, unfolded, out of its case, switched on) as the photos show it (optional; default: from the photos; none: the signature is a slow reveal from shadow).
- `{{USER}}` — the fictional user of the 30 s version: age range, look, plain clothing (optional; default: cast from the audience).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the key message).
- `{{CTA}}` — a verb; `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: precise, cool, calm); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the supers (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real device in each state, a profile, a macro of the material, the device in a hand or worn (no face) for its true size (required).
  - `cad/` — real CAD renders or photos of the internal parts (optional; only with them is there an exploded view).
  - `screen/` — a real screen recording or image when the device has a display (optional).
  - `packshot/` — the device cut out (default: made from the photos with the product-photo skill).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — features and figures (battery, materials, ratings), each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, product lock, user description, the shot lists of both cuts with sources; `storyboard.md` — a panel per shot.
2. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
3. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
4. `{{SLUG}}_presenter.png` (the user reference), `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
5. `{{SLUG}}_commercial_15s_1920x1080.mp4`, `_1080x1920.mp4`, `{{SLUG}}_commercial_30s_1920x1080.mp4`, `_1080x1920.mp4`, each with a poster PNG of the same name.
6. The music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
7. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with both cuts planned together so the 15 s stills are framed for the 30 s too, and `storyboard.md`; without the device photos the phase stops there and lists them; review: the concept, the board and every super.
2. **Still prompts** — one key-frame prompt per generated shot of both cuts and the prompt for the user reference, the takes and their names in `handoff.md` (`assets/takes/stills/shotNN_a.png`, …; 3 takes of shot 4); review: the prompts, then the user generates the reference first and the takes.
3. **Stills** — the best take per shot judged zoomed in against the photos, the label composited from the packshot in PhotoCraft, the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside the photos and the reference, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, any screen composited and tracked in EffectCraft, the packshot animated in EffectCraft, the 15 s assembled and graded in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_15s_preview_960x540.mp4`; review: the preview and a frame per shot.
5. **Finals** — the score in SoundCraft for both lengths, the 30 s assembled from the same grade, every cut composed per format and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: both cuts' posters, one frame per format and `review.md`.

## Look

- An endless near-black background with a cool tint, thin haze; never a mirror floor, reflections, other devices or screens with content.
- Two narrow cool rim lights from both sides so a dark device keeps its outline, one warm accent in `{{ACCENT_COLOR}}` on details; rings or lines of light around the device.
- Palette: graphite, cold blue, the accent.
- Telephoto framing, controlled slow moves, fine grain.
- The 30 s user scenes: night, matte concrete and soft bokeh, the same cool grade.

## Shot list

15 s cut, 15.0 s.

| # | Seconds | Shot | What happens |
|---|---|---|---|
| 1 | 0.0–1.5 | Macro | A narrow line of light slides across the device, moving from the first frame. `{{HOOK}}` on screen. |
| 2 | 1.5–3.5 | Hero | The device floating, a slow 20° rotation. Label composited. |
| 3 | 3.5–5.5 | Macro | The material's texture, a rack focus. |
| 4 | 5.5–8.0 | Signature ★ | A cut from the closed device to `{{OPEN_STATE}}`, its parts hovering; with `cad/` only, an exploded view along one axis. |
| 5 | 8.0–10.0 | In hand | The device on a palm at its real size, cool rim. |
| 6 | 10.0–11.5 | Wide | The device small in the center, a ring of light around it. |
| 7 | 11.5–13.0 | Packshot | The real packshot, cut-out layers in parallax, a light sweep. |
| 8 | 13.0–15.0 | End card | Logo and `{{CTA}}`. |

The lengths add up to 15.0 s (1.5 + 2.0 + 2.0 + 2.5 + 2.0 + 1.5 + 1.5 + 2.0).

30 s cut, 30.0 s: shots 1–4 as above (0.0–8.0 s), then five new shots (9, 10, 11, 14, 15) and four reused from the 15 s (12, 13, 16, 17).

| # | Seconds | Shot | What happens | New |
|---|---|---|---|---|
| 9 | 8.0–11.0 | Medium | The fictional user, face in profile, puts on or picks up the device at night. | yes |
| 10 | 11.0–13.5 | POV | Walking at night, lights in bokeh; a feature shown only when `facts.md` states it. | yes |
| 11 | 13.5–16.0 | Macro | The device in use on the body or in the hand, rim light. | yes |
| 12 | 16.0–18.5 | In hand | Shot 5, retimed. | no |
| 13 | 18.5–21.0 | Wide | Shot 6, retimed from a longer part of its take. | no |
| 14 | 21.0–24.0 | Hero | The device back in its rest state (on the cut, already there). | yes |
| 15 | 24.0–26.0 | Macro | An indicator or detail exactly as the photos show it; none: a texture detail. | yes |
| 16 | 26.0–28.0 | Packshot | The real packshot. | no |
| 17 | 28.0–30.0 | End card | Logo and `{{CTA}}`. | no |

The lengths add up to 30.0 s (8.0 + 3.0 + 2.5 + 2.5 + 2.5 + 2.5 + 3.0 + 2.0 + 2.0 + 2.0). A reused shot whose take is shorter than its new length gets a new clip from the same still.

## Sound

- No voice. Music with music-for-video: cold minimal synth (about 100 BPM), an impact on 0.0 s and on the signature cut, a riser into the packshot, stopping on the last frame; a bounce per cut.
- Effects: a soft click on the state change, an air hiss on the light sweeps.
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 4 (fill the angle brackets from `commercial.md`):

```text
Image 1 = real photo of {{PRODUCT}} in {{OPEN_STATE}}: exact shape, proportions, edges, hinges and finish; show only what Image 1 shows. Product: <product lock, verbatim>. Scene: <look bible, verbatim>.
The device floats in the center of a near-black space, <its parts in the open state> hovering a little apart, two narrow cool rim lights from both sides tracing every edge, a thin ring of light behind it, faint haze. Telephoto framing, fine grain, <aspect ratio>. No text, letters, numbers or logos anywhere, no screens with content, no reflections, no other devices.
```

## Craft rules

- One angle (conceptual) and one register (premium, cold) in both cuts.
- No internal part, port, button or light the photos or `cad/` do not show; without `cad/` there is no exploded view.
- A screen stays one fixed picture as in the photo; screen content only as a composite of the real recording, corner-pinned and tracked in EffectCraft; no finger works a generated screen.
- A feature or figure is shown or written only when `facts.md` states it with a source.
- The user is fictional, plain clothing with no lettering, one approved reference.
- 16:9 and 9:16 composed separately; supers inside each format's safe band (skill social-formats).

## Checks

- A frame from the middle of every shot beside the photos: proportions, hinges, edges and finish match; the rim light keeps the outline.
- No generated letters, logos or screen content, zoomed in.
- The 30 s new shots counted: five (9, 10, 11, 14, 15).
- The same user as the reference in shots 9–11.
- Exported lengths measured: 15.0 s and 30.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, format, file, poster, generated shots, composites, AI-content labels.
