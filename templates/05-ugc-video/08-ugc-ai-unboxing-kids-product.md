---
name: AI unboxing of a children's product, no children shown (25 s)
category: UGC video
description: An adult AI presenter unboxes a toy, kit, game or book for children; no child is ever generated, and the opening falls on a cut from closed to open. The first message writes the script, a storyboard and the prompts; you generate the presenter and the clips in your own AI image and video tool, then the takes are edited in FilmCraft into a 25 s cut in 9:16.
skills: ugc-video, promo-video, storyboard, video-prompts, ai-commercial, voice-over, social-formats, typography
plan_first: false
generator: true
---
Make a 25 s UGC unboxing of `{{PRODUCT}}` by `{{BRAND}}`, a product for children of `{{AGE_RANGE}}`, presented by a fictional adult. No generated child, and no child's hands, appear in any frame; the presenter reacts only to what is visible and never claims a child's experience. Use the skill ugc-video (path: AI presenter, mode: unboxing), hooks from promo-video, the board from storyboard, the prompts from video-prompts with the product lock of ai-commercial and the packaging composited from the real photo, the voice from voice-over when the presenter does not speak on camera, and the edit in FilmCraft. CraftCrew generates no picture or video: the user makes the stills and clips from `prompts.md`.

## Inputs

- `{{PRODUCT}}` — the product, as it is called on the box (required).
- `{{BRAND}}` — the brand (required).
- `{{AGE_RANGE}}` — the age the product is for, as the box and `facts.md` state it (required).
- `{{PRESENTER}}` — the fictional adult: age range, look, plain wardrobe (optional; default: from the audience, usually a parent's age).
- `{{SETTING}}` — a real-looking table by a window in a home (optional).
- `{{SPEECH}}` — `lip-sync`, `voice-over` (the narrator; the presenter does not mouth words) or `text` (default: `voice-over`; `lip-sync` only when the user says their tool does it).
- `{{CTA}}`, `{{URL}}` — the ending (`{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose labelling and children's-advertising rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the closed box, the opened box from above with its parts in place, the parts, the cover of the instructions (required; a top-down photo of the open box keeps the model from inventing parts).
  - `facts.md` — contents, age range, safety certificate or standard, each with its source.
  - `footage/` — the user's real phone clips of the product in use, filmed by an adult (optional; the only way its use or result is shown).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's generated reference, stills and clips (only after they have generated them).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, the beats, the script per clip, every fact with its source.
2. `storyboard.md` and its sheets as PNG and PDF.
3. `prompts.md` — the presenter reference, one still per generated shot, one motion prompt per clip, the product lock text.
4. With `voice-over`: `{{SLUG}}_vo.wav` recorded with the narrator, and its timing in `brief.md`.
5. `handoff.md` — what to generate, in which order, with which prompt, where the takes go, the AI-content label each platform needs, and that this template is sent again for the edit.

When the takes are in `assets/takes/`:

6. `{{SLUG}}_ugc-unboxing_25s_1080x1920.mp4`; a poster PNG; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without photos of the closed and the opened box, stop and list what is needed.
2. Score at least 5 hooks for `{{PLATFORM}}`; write the beats (below) and about 45 words of speech in `{{LANGUAGE}}`, warm and calm, heard as `{{SPEECH}}` sets.
3. Board it (storyboard), write `prompts.md` (below); with `voice-over`, record the lines with the narrator now.
4. Write `handoff.md`. If `assets/takes/` is empty, the job ends here.
5. Otherwise check every take: no child, the parts and the layout as in the photo, the same presenter. Composite the box print, the parts' print and the instructions' cover from the real photos (ai-commercial).
6. Edit in FilmCraft as the skill ugc-video describes (The native edit).
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

The unboxing arc of the skill ugc-video, 25.0 s:

| # | Seconds | What is seen | Source |
|---|---|---|---|
| 1 | 0.0–3.0 | The closed box on the table, the presenter beside it, mid-line; hook text from frame 1; nothing from inside visible. | generated |
| 2 | 3.0–5.0 | Close: the presenter's hands on the closed lid. | generated |
| 3 | 5.0–8.0 | Cut to the state: the box already open, top-down, the parts in their places. | generated, print composited |
| 4 | 8.0–10.5 | The presenter lifts one part toward the lens and holds it 2 s. | generated |
| 5 | 10.5–12.5 | Reaction to a visible detail. | generated |
| 6 | 12.5–15.0 | The instructions' cover lifted (the pages are never read or generated). | generated, cover composited |
| 7 | 15.0–20.0 | What it does: the user's real footage of it in use; without it, the parts laid out with the contents from `facts.md` as text. | footage or generated |
| 8 | 20.0–23.0 | The facts as text: the contents count, `{{AGE_RANGE}}`, the certificate. | graphics |
| 9 | 23.0–25.0 | Packshot of the box, `{{CTA}}`. | packshot |

25.0 s (3.0 + 2.0 + 3.0 + 2.5 + 2.0 + 2.5 + 5.0 + 3.0 + 2.0). About 45 words: 1.8 per second.

## AI generator prompts

`prompts.md` holds, in this order (shapes from video-prompts and ai-commercial):

- **Presenter reference**: opens with "a fictional, non-identifiable person, not resembling any real individual", an adult, then `{{PRESENTER}}`; the phone on a tripod (both hands free), not a selfie; `{{SETTING}}`.
- **Product lock**: the box and its parts described once, pasted unchanged; the real photos as references; no letters, logos or print in any prompt (print areas plain for compositing).
- **Stills**: one per generated shot, the state of its panel (closed, then open), two well-formed adult hands at most; the negative list in every prompt: no children, no child's hands, no text.
- **Motion prompts**: one whole-hand action per clip; no tearing of tape or lifting of a fiddly lid; with `lip-sync` the line inside its seconds; 2–3 takes per clip, one model.
- No prompt shows the product in use, an experiment, a result or a child's reaction.

## Craft rules

- No generated child or part of one, ever. A child appears only in the user's real footage, with the parents' written consent noted in `handoff.md`.
- The presenter never claims a child's experience or a learning result; age range, contents and certificates only from `facts.md`, with their source.
- Closed, cut, open: the opening is never generated, and the closed box never appears after beat 3.
- Packaging and print are the real ones, composited; not one generated letter.
- Label the AI presenter as each platform requires, and on screen where `{{MARKET}}` requires.
- Captions on every spoken word in a creator-style font (typography), inside the safe band of social-formats; a quiet bed or none.

## Checks

- The beat seconds add up to 25.0 s; no clip's line exceeds 2.5 words per second.
- Every prompt carries the no-children negative and the product lock text unchanged; no prompt shows use or a result.
- With takes: every frame of every take checked for a child or child's hands; the open box compared with its photo side by side.
- Age range, contents and certificate on screen compared with `facts.md`.
- With takes: the cut measured at 25.0 s; frame 0 a face with the hook text; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, size, file, poster, the labels for the upload.
