---
name: AI POV skit with a pet (20 s, 3 hooks)
category: UGC video
description: A light POV skit with a fictional AI presenter and a pet reacting to a cue, for pet food, treats, toys and accessories, in three hook versions; the pet never tastes or tests the product in a generated shot. The first message writes the script, a storyboard and the prompts; you generate the presenter, the pet and the clips in your own AI image and video tool, then the takes are edited in FilmCraft.
skills: ugc-video, promo-video, storyboard, video-prompts, ai-commercial, voice-over, social-formats, typography
plan_first: false
generator: true
---
Make a 20 s UGC POV skit for `{{PRODUCT}}` by `{{BRAND}}`: the fictional presenter's face mid-line on frame 1, then the camera becomes their point of view, hands and a pet in frame, the pet reacting to a cue such as the sound of the pack. The skit is labelled AI; it never shows the pet eating, using or preferring the product unless that shot is the user's real footage. Use the skill ugc-video (path: AI presenter, mode: review as a first look, POV form), hooks from promo-video, the board from storyboard, the prompts from video-prompts with the product lock of ai-commercial, the voice from voice-over when the presenter does not speak on camera, and the edit in FilmCraft. CraftCrew generates no picture or video: the user makes the stills and clips from `prompts.md`.

## Inputs

- `{{PRODUCT}}` — the product, as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{PET}}` — the animal: species, breed or type, coat, size (optional; default: from the product's target animal; or the user's own pet from photos).
- `{{PRESENTER}}` — the fictional presenter: age range, look, plain sleeves seen in the POV shots (optional; default: from the audience).
- `{{POV_TEXT}}` — the POV caption that sets up the skit (optional; default: written from the hook).
- `{{SPEECH}}` — `lip-sync`, `voice-over` (the narrator; the presenter does not mouth words) or `text` (default: `voice-over`; `lip-sync` only when the user says their tool does it).
- `{{CTA}}`, `{{URL}}` — the ending (`{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose labelling rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the pack front and three-quarter, the product itself up close, a packshot (required).
  - `pet/` — three photos of the user's own pet, if it should appear (optional).
  - `facts.md` — ingredients or materials, which animals and ages it is for, each with its source.
  - `footage/` — the user's real clips of their pet with the product (optional; the only way the pet is shown with it).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's generated references, stills and clips (only after they have generated them).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, hooks A, B and C, the beats, the lines, every fact with its source.
2. `storyboard.md` and its sheets as PNG and PDF, each panel marked generated or footage.
3. `prompts.md` — the presenter reference, the pet reference, one still per generated shot, one motion prompt per clip, the product lock text.
4. With `voice-over`: `{{SLUG}}_vo_hookA.wav`, `_hookB.wav`, `_hookC.wav` and the closing line, recorded with the narrator.
5. `handoff.md` — what to generate, in which order, with which prompt, which shots to film for real with their own pet, where the takes go, the AI-content label each platform needs, and that this template is sent again for the edit.

When the takes are in `assets/takes/`:

6. `{{SLUG}}_ugc-pov_20s_hookA_1080x1920.mp4`, `_hookB_`, `_hookC_`; a poster PNG per cut; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without photos of the pack, stop and list what is needed.
2. Score at least 5 hooks (promo-video), keep 3 of different types; write the beats (below); speech only in beats 1 and 7, about 12 words in `{{LANGUAGE}}`, heard as `{{SPEECH}}` sets; hooks for `{{PLATFORM}}`.
3. Board it (storyboard), write `prompts.md` (below); with `voice-over`, record the lines with the narrator now.
4. Write `handoff.md`. If `assets/takes/` is empty, the job ends here.
5. Otherwise check every take: the same presenter, the same pet (markings, four legs), the pack as in its photo. Composite the pack's print from the packshot (ai-commercial).
6. Edit in FilmCraft as the skill ugc-video describes (The native edit), a sequence per hook into the same body.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

20.0 s; the hook clip is per version, the body is shared.

| # | Seconds | What is seen | Source |
|---|---|---|---|
| 1 | 0.0–2.0 | Selfie, the presenter mid-line in a near whisper; text `{{POV_TEXT}}` from frame 1. | generated |
| 2 | 2.0–4.0 | POV at eye height: a hand touches the closed pack on the counter. | generated |
| 3 | 4.0–6.5 | POV toward the doorway: the pet is already there, ears up. | generated |
| 4 | 6.5–9.0 | POV down: the pet sits in front, looking up. | generated |
| 5 | 9.0–11.5 | POV: the pack held up in front of the pet, still closed, the pet's head tilting. | generated |
| 6 | 11.5–14.0 | The pet with the product: the user's real footage; without it, the presenter's hand sets the pack on the counter and the pet's tail moves. | footage or generated |
| 7 | 14.0–16.5 | Selfie again: the presenter laughs into the lens, the pet at the edge of frame. | generated |
| 8 | 16.5–18.0 | The ingredients or materials in brief, as text from `facts.md`. | graphics |
| 9 | 18.0–20.0 | Packshot, `{{CTA}}`. | packshot |

20.0 s (2.0 + 2.0 + 2.5 + 2.5 + 2.5 + 2.5 + 2.5 + 1.5 + 2.0).

## AI generator prompts

`prompts.md` holds, in this order (shapes from video-prompts and ai-commercial):

- **Presenter reference**: opens with "a fictional, non-identifiable person, not resembling any real individual", then `{{PRESENTER}}`.
- **Pet reference**: `{{PET}}` or the user's photos from `pet/`; the same markings, coat and size in every shot.
- **Product lock**: the pack described once, pasted unchanged; the real photo as the reference; no label words.
- **Stills**: the selfie shots with one free hand; the POV shots with at most two hands; the pet with four legs; no text, logos or mirrors.
- **Motion prompts**: simple pet actions only (sitting, looking, ears and tail), no jumping or running through the frame; with `lip-sync` the line inside its seconds; 2–3 takes per clip, one model.
- No prompt shows the pet eating, chewing, playing with or choosing the product, and no prompt opens the pack.

## Craft rules

- A skit, labelled as AI: the pet reacts to the cue, never to the product's taste or quality; no line that the pet loves it, prefers it or is healthier for it.
- The pet with the product appears only in the user's real footage of their own pet.
- Ingredient, material and suitability facts only from `facts.md`; no health claims.
- Selfie: one free hand; POV: two hands at most; the pack never opened in frame.
- Label the AI presenter and the generated pet as each platform requires, and on screen where `{{MARKET}}` requires.
- Captions on the spoken lines in a creator-style font (typography), inside the safe band of social-formats.

## Checks

- The beat seconds add up to 20.0 s; speech only in beats 1 and 7, no more than 2.5 words per second.
- No prompt or line shows or claims the pet eating, using, preferring or benefiting from the product.
- The product lock text identical in every prompt; every fact on screen found in `facts.md`.
- With takes: the same pet and the same presenter in every shot (frames side by side); legs and hands counted.
- With takes: each cut measured at 20.0 s; frame 0 a face with the text; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the labels for the upload.
