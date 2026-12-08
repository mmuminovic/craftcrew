---
name: AI try-on lookbook for small worn pieces (15 s)
category: UGC video
description: A short lookbook with a fictional AI presenter already wearing one or two small pieces (jewelry, watches, glasses, accessories), with no claims about comfort or fit. The first message writes the script, a storyboard and the prompts; you generate the presenter and the clips in your own AI image and video tool, then the takes are edited in FilmCraft into 15 s cuts in 9:16 and 4:5.
skills: ugc-video, storyboard, video-prompts, ai-commercial, voice-over, social-formats, typography, music-for-video
plan_first: false
generator: true
---
Make a 15 s UGC try-on of `{{PIECE_A}}` and, when there is one, `{{PIECE_B}}` by `{{BRAND}}`, with a fictional AI presenter who is already wearing each piece and reacts to what is visible. Use the skill ugc-video (path: AI presenter, mode: try-on, small pieces), the board from storyboard, the prompts from video-prompts with the product lock of ai-commercial, hallmarks and logos composited in PhotoCraft, the voice from voice-over when the presenter does not speak on camera, music from SoundCraft (music-for-video) or none, and the edit in FilmCraft. CraftCrew generates no picture or video: the user makes the stills and clips from `prompts.md`.

## Inputs

- `{{PIECE_A}}` — the first piece, as the brand names it (required).
- `{{PIECE_B}}` — a second piece for the second look (optional; without it, beats 4–5 show `{{PIECE_A}}` from a second angle).
- `{{BRAND}}` — the brand (required).
- `{{PRESENTER}}` — the fictional presenter: age range, look, hair kept clear of the piece, plain top (optional; default: from the audience).
- `{{HOOK}}` — the hook text and line (optional; default: the best of 5 scored candidates).
- `{{SPEECH}}` — `lip-sync`, `voice-over` (the narrator; the presenter does not mouth words) or `text` (default: `voice-over`; `lip-sync` only when the user says their tool does it).
- `{{CTA}}`, `{{URL}}` — the ending (`{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose labelling rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{SLUG}}` — the short name every file starts with (default: from the brand and the pieces).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — per piece: front, side or profile, a macro of the clasp or setting, and a packshot (required; a side view keeps the model from inventing the back).
  - `facts.md` — material and certificate, dimensions, price, each with its source.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's generated reference, stills and clips (only after they have generated them).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, the beats, the script per clip, every fact with its source, and the note that the wearing is illustrative.
2. `storyboard.md` and its sheets as PNG and PDF.
3. `prompts.md` — the presenter reference, one still per generated shot, one motion prompt per clip, the product lock text per piece.
4. With `voice-over`: `{{SLUG}}_vo.wav` recorded with the narrator, and its timing in `brief.md`.
5. `handoff.md` — what to generate, in which order, with which prompt, how takes are named in `assets/takes/`, the AI-content label each platform needs, and that this template is sent again for the edit.

When the takes are in `assets/takes/`:

6. `{{SLUG}}_ugc-tryon_15s_1080x1920.mp4` and `_1080x1350.mp4`; a poster PNG of each; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the product photos are missing, stop and list what is needed.
2. Score at least 5 hooks for `{{PLATFORM}}`; write the beats (below) and about 15 words of speech in total, in `{{LANGUAGE}}`, heard as `{{SPEECH}}` sets; on-screen text carries the rest.
3. Board it (storyboard), write `prompts.md` (below); with `voice-over`, record the lines with the narrator now.
4. Write `handoff.md`. If `assets/takes/` is empty, the job ends here.
5. Otherwise check every take against the piece's photos (shape, count of links or stones, metal or material color, compared side by side); reject a changed design. Composite a hallmark or logo from the packshot in PhotoCraft (ai-commercial).
6. Edit in FilmCraft as the skill ugc-video describes (The native edit), then the 4:5 reframe.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

15.0 s.

| # | Seconds | What is seen | Speech or text |
|---|---|---|---|
| 1 | 0.0–2.0 | Selfie, already wearing `{{PIECE_A}}`, a small turn of the head so the light catches it; hook text from frame 1. | `{{HOOK}}`. |
| 2 | 2.0–4.5 | Detail: profile or wrist, the piece lit from the window, a strand of hair or a sleeve moving. | — |
| 3 | 4.5–6.5 | The presenter looks back at the lens and smiles: a reaction to what is visible. | A short line about how it looks. |
| 4 | 6.5–9.0 | Cut: already wearing `{{PIECE_B}}`; one hand touches it (one movement, no clasp). | — |
| 5 | 9.0–11.5 | Macro of the piece being worn, light gliding across it. | — |
| 6 | 11.5–13.0 | The facts as text, only from `facts.md`. | — |
| 7 | 13.0–15.0 | Packshot of the pieces, `{{CTA}}`. | `{{CTA}}`. |

15.0 s (2.0 + 2.5 + 2.0 + 2.5 + 2.5 + 1.5 + 2.0).

## AI generator prompts

`prompts.md` holds, in this order (shapes from video-prompts and ai-commercial):

- **Presenter reference**: opens with "a fictional, non-identifiable person, not resembling any real individual", then `{{PRESENTER}}`, a selfie at arm's length in a real room, daylight from a window, real skin, sensor grain.
- **Product lock** per piece: shape, number of links or stones, material and color, pasted unchanged; the real photos as references; no hallmark, engraving or logo text in a prompt.
- **Stills**, one per generated shot: the reference, the piece's photo, the framing of its panel; the piece already worn; no mirrors, no other jewelry or accessories, no text.
- **Motion prompts**: image to video, the movement, the camera, the pace, quiet room tone; with `lip-sync` the line inside its seconds, otherwise the mouth closed; 2–3 takes per clip, one model.

## Craft rules

- The generated body shows a look, not proof of wear: no line about comfort, weight, fit or how it lasts; say in `brief.md` that the wearing is illustrative.
- Putting a piece on, clasps and fastenings are never generated; each piece is already worn at its cut.
- Every piece identical to its photos in every frame; a take with an altered design is rejected, not fixed by hand.
- For glasses or anything with lenses, no backlight through the lenses.
- An AI presenter never claims experience; label it with the AI-content label of each platform and on screen where `{{MARKET}}` requires.
- Captions in a creator-style font (typography), inside the safe band of social-formats; a quiet acoustic bed or none.

## Checks

- The beat seconds add up to 15.0 s; speech about 15 words, no more than 2.5 per second in any clip.
- The product lock text identical in every prompt; no hallmark or logo text, no comfort or experience line.
- With takes: each piece compared with its photo side by side (shape, count, color picked with the eyedropper); the same face in every shot.
- With takes: each cut measured at 15.0 s; frame 0 a face with the hook text; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every fact on screen found in `facts.md`; `review.md` ends with a table: cut, length, size, file, poster, labels for the upload.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
