---
name: Pet product comedy with one animal actor (15 s, 2 hooks)
category: AI commercial
description: Pet beds, food, toys or gear with warm humor: one consistent animal actor has a comic problem, the product solves it, a last-shot twist, 15 s in two hook versions and 4:5. Plans first; you generate the animal and owner references, stills and clips in your own AI image and video tool from the prompts it writes, and it does the edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, music-for-video, social-formats
plan_first: true
generator: true
---
Make a funny 15 s lifestyle AI commercial for `{{PRODUCT}}` by `{{BRAND}}` in two hook versions: one animal actor has a comic everyday problem, the product solves it, and the last shot flips the joke. One approved reference of the animal and one of the owner go into every shot that shows them. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, animate the real packshot in EffectCraft, edit in FilmCraft with the comic timing and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{ANIMAL}}` — the animal actor: species, breed or look, coat color and markings, size (optional; default: a fictional animal suited to the product; the user's own pet from `pet/` when given).
- `{{STORY}}` — the problem, the solution and the twist in one sentence each (optional; default: written from the product's job, with a twist where the owner and the animal swap roles).
- `{{OWNER}}` — the fictional adult owner: age range, look, plain clothing (optional; default: cast from the audience).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand).
- `{{HOOK_A}}` and `{{HOOK_B}}` — two opening supers of at most four words, of two different hook types (optional; default: written from the story and scored in `commercial.md`).
- `{{CTA}}` — a verb; `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: warm, funny, light); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the supers (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product: three-quarter, from above, a material macro, and with a real animal for its true size when there is one (required).
  - `pet/` — three photos of the user's own animal (side, front, at rest), with the owner's consent (optional).
  - `packshot/` — the product cut out (default: cut out in PhotoCraft).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — sizes, materials, care, any claim (such as "recommended by vets") with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, product lock, animal and owner descriptions, the shot list, the hook candidates with their scores; `storyboard.md` — a panel per shot.
2. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
3. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
4. `{{SLUG}}_animal.png` and `{{SLUG}}_presenter.png` (the approved references), `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
5. `{{SLUG}}_commercial_15s_hookA_1080x1920.mp4`, `{{SLUG}}_commercial_15s_hookB_1080x1920.mp4`, `{{SLUG}}_commercial_15s_hookA_1080x1350.mp4`, each with a poster PNG of the same name.
6. The music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
7. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with `{{STORY}}` broken into the shots below and at least five hook candidates scored, the two chosen, and `storyboard.md`; without the product photos the phase stops there and lists them; review: the story, the board, both hooks and the twist.
2. **References and still prompts** — the prompts for the animal reference (side and front, even light) and the owner reference, one key-frame prompt per generated shot naming them by file, and `handoff.md` with the takes and their names (`assets/takes/stills/shotNN_a.png`, …; 3 takes of shots 5 and 7); review: the prompts, then the user generates the references first and the takes.
3. **Stills** — the references chosen, the best take per shot judged zoomed in (markings, coat, paws, ears; the product's size against the animal), the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside both references, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the packshot animated in EffectCraft, hook A cut in FilmCraft with the pause before the twist and a rough sound bed, `{{SLUG}}_commercial_15s_hookA_preview_540x960.mp4`; review: the preview and the timing of the twist.
5. **Finals** — the score in SoundCraft, hook B made by changing only the first two seconds, every version composed and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: both hooks side by side, the posters and `review.md`.

## Look

- One home room: matte floor, a rug, a sofa or the place where the problem happens; no mirrors, no screen showing a picture, no other animals, no lettering.
- Afternoon sun from one side through a curtain, warm tones, natural saturation, light grain.
- The camera at the animal's eye level whenever the animal leads the shot.

## Shot list

15.0 s.

| # | Seconds | Shot | What happens |
|---|---|---|---|
| 1 | 0.0–2.0 | Medium, animal height | The animal in the middle of its comic problem looks into the camera. Hook A or B on screen. |
| 2 | 2.0–3.5 | Wide | The owner reacts, with no room or no chance. |
| 3 | 3.5–5.5 | Close-up | The animal sighs and does not move. |
| 4 | 5.5–7.5 | Top-down | The product in place (on the cut, already unpacked or served). |
| 5 | 7.5–10.0 | Signature ★ | The animal takes to the product (lies down in it, plays with it, sits by it). |
| 6 | 10.0–11.5 | Macro | The product's material, a paw relaxing on it. |
| 7 | 11.5–13.0 | Twist | The owner tries the animal's role while the animal watches. |
| 8 | 13.0–15.0 | Packshot and end card | The real packshot, the logo and `{{CTA}}` for the full 2.0 s. |

The lengths add up to 15.0 s (2.0 + 1.5 + 2.0 + 2.0 + 2.5 + 1.5 + 1.5 + 2.0).

## Sound

- No voice. Music with music-for-video: a light comic theme (about 100 BPM), 0.4 s of silence before the twist (11.1–11.5 s), ending on the last frame.
- Effects: the animal's sigh (3), paws or the product's material (5).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 5 (fill the angle brackets from `commercial.md`):

```text
Image 1 = real photo of {{PRODUCT}}: exact shape, size, color and material. Image 2 = approved animal reference: the same species, coat color, markings and size in every detail. Scene: <look bible, verbatim>.
At the animal's eye level: the animal <the signature action with the product>, relaxed, four paws and two ears clearly formed, afternoon sun through a curtain from <side>. The product's size true to Image 1 against the animal. Natural saturation, light grain, <aspect ratio>. No text, letters or logos anywhere, no other animals, no mirrors or screens.
```

## Craft rules

- Only simple animal actions: lies down, sighs, raises its head, turns and lies down, wags, sits; never jumps, runs through frame, chews on camera or talks. Eating is shown by cutting from the full bowl to the animal beside the empty one.
- Paws, ears and tail counted in every take; the coat the same color, length and markings as the reference.
- The product's size against the animal true to `facts.md` and the photos.
- No claim about health, comfort or expert approval unless `facts.md` states it with a source; the owner is an actor, never a customer.
- The user's own pet only with their consent, from their photos.
- The twist lands on a beat of silence; hook B differs from hook A in the first two seconds only.
- Each format composed for itself; supers inside the safe band (skill social-formats).

## Checks

- The same animal as the reference in every shot: markings, coat, size; paws and ears counted, zoomed in.
- The product beside the animal at the true size relation (measured against the photo with the animal, when given).
- The same owner as the reference in shots 2 and 7.
- Frames at 0.0, 0.5, 1.0 and 2.0 s of each hook side by side: the hooks differ.
- The silence before the twist measured in the mix.
- Exported lengths measured: 15.0 s each; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, hook, format, file, poster, generated shots, AI-content labels.
