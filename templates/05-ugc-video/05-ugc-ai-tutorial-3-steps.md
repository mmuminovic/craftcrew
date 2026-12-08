---
name: AI presenter tutorial in 3 steps (30 s)
category: UGC video
description: A fictional AI presenter walks through a real three-step how-to from your product's instructions; for appliances, tools, kits and products with application steps. The first message writes the script, a storyboard and the prompts; you generate the presenter and the clips in your own AI image and video tool, then the takes and your real close-ups are edited in FilmCraft into 30 s cuts.
skills: ugc-video, promo-video, storyboard, video-prompts, ai-commercial, voice-over, social-formats, typography
plan_first: false
generator: true
---
Make a 30 s UGC tutorial for `{{PRODUCT}}` by `{{BRAND}}`: `{{RESULT}}` in three steps, presented by a fictional AI presenter, every step taken from the product's own instructions. Use the skill ugc-video (path: AI presenter, mode: tutorial), hooks from promo-video, the board from storyboard, the prompts from video-prompts with the product lock of ai-commercial, the voice from voice-over when the presenter does not speak on camera, and the edit in FilmCraft. CraftCrew generates no picture or video: the user makes the stills and clips from `prompts.md`.

## Inputs

- `{{PRODUCT}}` — the product, as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{RESULT}}` — what the viewer gets done in three steps (required; it must be something the instructions cover).
- `{{PRESENTER}}` — the fictional presenter: age range, look, plain wardrobe (optional; default: from the audience).
- `{{SETTING}}` — the real-looking place where the product is used (optional; default: from the product).
- `{{SPEECH}}` — `lip-sync`, `voice-over` (the narrator; the presenter does not mouth words) or `text` (default: `voice-over`; `lip-sync` only when the user says their tool does it).
- `{{CTA}}`, `{{URL}}` — the ending (`{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose labelling rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product, its parts and attachments, and a packshot (required).
  - `facts.md` — the instructions step by step, with their source (required), and any other facts with theirs.
  - `footage/` — the user's real phone clips of fine handling (fitting a part, a button, a cap) and of the real result (optional; the only way the product's effect is shown).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's generated reference, stills and clips (only after they have generated them).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, the steps derived from the instructions, 5 hooks scored, the beats, the script per clip, every line with its source.
2. `storyboard.md` and its sheets as PNG and PDF, each panel marked generated or the user's footage.
3. `prompts.md` — the presenter reference, one still per generated shot, one motion prompt per clip, the product lock text.
4. With `voice-over`: `{{SLUG}}_vo.wav` recorded with the narrator, and its timing in `brief.md`.
5. `handoff.md` — what to generate, with which prompt, in which order; which close-ups to film for real on a phone and how; where the takes go (`assets/takes/`, `footage/`); the AI-content label each platform needs; that this template is sent again for the edit.

When the takes are in `assets/takes/`:

6. `{{SLUG}}_ugc-tutorial_30s_1080x1920.mp4` and `_1080x1080.mp4`; a poster PNG of each; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without the product photos or the instructions, stop and list what is needed.
2. Derive the three steps from the instructions in their real order; fold neighbouring small actions together, never add a step the product does not need. Number them across the whole video.
3. Score at least 5 hooks for `{{PLATFORM}}`; write the beats (below) and the full script in `{{LANGUAGE}}`, true instructions only, heard as `{{SPEECH}}` sets.
4. Board it (storyboard). Mark every shot with fine handling, a mechanism or the product's effect as the user's footage. Write `prompts.md`; with `voice-over`, record the script with the narrator now.
5. Write `handoff.md`. If `assets/takes/` is empty, the job ends here.
6. Otherwise check every take against the reference and the product photos; composite readable labels from the packshot (ai-commercial). Edit in FilmCraft as the skill ugc-video describes (The native edit), with the user's footage in its shots, then the 1:1 reframe.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

The tutorial arc of the skill ugc-video, 30.0 s: setting up 4.5 s (15 %), the steps 19.5 s (65 %, 6.5 s each), the result 6.0 s (20 %).

| # | Seconds | What is seen | Source |
|---|---|---|---|
| 1 | 0.0–2.5 | The presenter and the product together in `{{SETTING}}`, mid-line; text "`{{RESULT}}` in 3 steps". | generated |
| 2 | 2.5–4.5 | Everything the job needs laid out, top-down. | generated |
| 3 | 4.5–8.0 | "1" on screen: the presenter does the first step's whole-hand action. | generated or footage |
| 4 | 8.0–11.0 | The state after step 1, close. | generated or footage |
| 5 | 11.0–14.5 | "2": the second step's action. | generated or footage |
| 6 | 14.5–17.5 | The presenter to camera with the instruction's key point. | generated |
| 7 | 17.5–21.0 | "3": the third step's action. | generated or footage |
| 8 | 21.0–24.0 | The step's end state, close. | generated or footage |
| 9 | 24.0–27.0 | The real result, from `footage/` or the user's photo of it; without one, the presenter with the product and the result named as text. | footage |
| 10 | 27.0–30.0 | The presenter's last line to camera; in the ad, `{{CTA}}` over it with a small logo. | generated |

30.0 s (2.5 + 2.0 + 3.5 + 3.0 + 3.5 + 3.0 + 3.5 + 3.0 + 3.0 + 3.0). Each step gets two shots: 6.5 s each. About 2.3 words per second: roughly 65–70 words.

## AI generator prompts

`prompts.md` holds, in this order (shapes from video-prompts and ai-commercial):

- **Presenter reference**: opens with "a fictional, non-identifiable person, not resembling any real individual", then `{{PRESENTER}}`, plain wardrobe with no text, `{{SETTING}}` in available light, real skin, sensor grain.
- **Product lock**: one description of the product, pasted unchanged; the real photo as the reference; no label words.
- **Stills**, one per generated shot: the state the panel shows (already fitted, already filled, already open), never the change into it; the right count of well-formed hands; no text, logos or reflective surfaces.
- **Motion prompts**: one whole-hand action per clip, the camera, the pace, room tone; no motor, click or mechanism sounds unless the tool renders them true to the product; with `lip-sync` the line inside its seconds; 2–3 takes per clip, one model.
- No prompt shows the product's effect or the finished result: those come from the user's footage.

## Craft rules

- The test of every shot: could someone repeat this step by watching it? The order is the instructions' order.
- Every line is a true instruction; no promise of results, no taste, feel or quality claims from the presenter.
- No mechanism, attachment, button or cap is generated in motion; a state change falls on a cut.
- The product's effect and the finished result are real (the user's footage or photos) or named as text; never generated.
- Step numbers large, one style (typography), inside the safe band of social-formats; captions on every spoken word.
- Label the AI presenter as each platform requires, and on screen where `{{MARKET}}` requires.

## Checks

- The beat seconds add up to 30.0 s; the three steps get 6.5 s each; no clip's line exceeds 2.5 words per second.
- The steps in `brief.md` compared line by line with the instructions in `facts.md`: same order, nothing added.
- The product lock text identical in every prompt; no prompt describes the effect or the result.
- With takes: the same presenter and the product matching its photos in every shot; every number on screen in order.
- With takes: each cut measured at 30.0 s; frame 0 a face with the text; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, size, file, poster, the shots from real footage, the labels for the upload.
