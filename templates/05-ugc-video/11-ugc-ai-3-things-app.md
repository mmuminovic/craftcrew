---
name: AI presenter "3 things it does" for an app (30 s)
category: UGC video
description: A fictional AI presenter explains three features of an app or online service, with your real demo-account screen recordings as cutaways, framed as what it does, never as personal use. The first message writes the script, a storyboard and the prompts; you generate the presenter clips in your own AI image and video tool, then they are edited with the recordings in FilmCraft into 30 s cuts.
skills: ugc-video, promo-video, storyboard, video-prompts, broll-cutaways, voice-over, social-formats, typography
plan_first: false
generator: true
---
Make a 30 s UGC video on three things `{{PRODUCT}}` by `{{BRAND}}` does, presented by a fictional AI presenter, with every screen shown as a real screen recording of a demo account. Use the skill ugc-video (path: AI presenter, mode: review as a first look), hooks from promo-video, the board from storyboard, the prompts from video-prompts, the recordings laid as cutaways by broll-cutaways, the voice from voice-over when the presenter does not speak on camera, and the edit in FilmCraft. CraftCrew generates no picture or video: the user makes the presenter's stills and clips from `prompts.md`.

## Inputs

- `{{PRODUCT}}` — the app or service (required).
- `{{BRAND}}` — the company behind it (required).
- `{{FEATURES}}` — the three features, in the order shown, as the app names them (required; from `facts.md`).
- `{{PRESENTER}}` — the fictional presenter: age range, look, plain wardrobe (optional; default: from the audience).
- `{{SPEECH}}` — `lip-sync`, `voice-over` (the narrator; the presenter does not mouth words) or `text` (default: `voice-over`; `lip-sync` only when the user says their tool does it).
- `{{DISCLAIMER}}` — the legal line the product needs on screen, word for word from the material (required for finance, health or legal products; otherwise optional).
- `{{CTA}}`, `{{OFFER}}`, `{{URL}}` — the ending (`{{OFFER}}` and `{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose labelling and advertising rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screen/` — one real screen recording per feature, 4–5 s, on a demo account, with demo data (required).
  - `brand/` — the app icon and the logo.
  - `facts.md` — what each feature does, the price or trial, each with its source.
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's generated reference, stills and clips (only after they have generated them).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, the beats, the script per clip, every line with its source.
2. `storyboard.md` and its sheets as PNG and PDF, each panel marked generated or recording.
3. `prompts.md` — the presenter reference, one still per presenter shot, one motion prompt per clip.
4. With `voice-over`: `{{SLUG}}_vo.wav` recorded with the narrator, and its timing in `brief.md`.
5. `handoff.md` — what to generate, in which order, with which prompt, where the takes go, the AI-content label each platform needs, and that this template is sent again for the edit.

When the takes are in `assets/takes/`:

6. `{{SLUG}}_ugc-3things_30s_1080x1920.mp4` and `_1080x1350.mp4`; a poster PNG of each; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without the three screen recordings, stop and list what is needed: screens are never generated or mocked up.
2. Score at least 5 hooks for `{{PLATFORM}}` (promo-video); write the beats (below) for `{{FEATURES}}` in their order, and about 65 words of script in `{{LANGUAGE}}`, heard as `{{SPEECH}}` sets, each line true from `facts.md`.
3. Board it (storyboard), write `prompts.md` (below); with `voice-over`, record the script with the narrator now.
4. Write `handoff.md`. If `assets/takes/` is empty, the job ends here.
5. Otherwise check every take against the reference. Edit in FilmCraft as the skill ugc-video describes (The native edit), the recordings as cutaways by broll-cutaways, then the 4:5 reframe.
6. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

30.0 s:

| # | Seconds | What is seen | What is said |
|---|---|---|---|
| 1 | 0.0–3.0 | Selfie, mid-line; text "3 things" from frame 1. | The hook. |
| 2 | 3.0–5.0 | The presenter lifts a plain phone, its screen turned away. | The first feature named. |
| 3 | 5.0–10.0 | "1": the recording of feature 1, 3.5 s, then the face, 1.5 s. | What feature 1 does. |
| 4 | 10.0–16.0 | "2": the face 1.5 s, the recording 3.0 s, the face 1.5 s. | What feature 2 does. |
| 5 | 16.0–22.5 | "3": the face 1.0 s, the recording 3.5 s, the face 2.0 s. | A re-hook into feature 3, and what it does. |
| 6 | 22.5–26.5 | The face. | The price or trial from `facts.md`. |
| 7 | 26.5–30.0 | The app icon, `{{CTA}}`, `{{DISCLAIMER}}`. | `{{CTA}}`. |

30.0 s (3.0 + 2.0 + 5.0 + 6.0 + 6.5 + 4.0 + 3.5). About 65 words: 2.2 per second.

## AI generator prompts

`prompts.md` holds, in this order (shapes from video-prompts):

- **Presenter reference**: opens with "a fictional, non-identifiable person, not resembling any real individual", then `{{PRESENTER}}`, plain wardrobe, a selfie at arm's length in a real-looking home, available light, sensor grain.
- **Stills**, one per presenter shot: the framing and gesture of its panel; a phone only as a plain object with the screen turned away; one free hand in a selfie; no text, logos or mirrors.
- **Motion prompts**: the gesture, the camera, the pace, room tone; with `lip-sync` the line inside its seconds, otherwise the mouth closed; 2–3 takes per clip, one model.
- No prompt shows a screen, an interface, a number or money.

## Craft rules

- "Three things it does", never reasons the presenter loves it: no first-person use, savings, results or ratings.
- Every screen is a real recording of a demo account with obviously made-up data; never a generated or mocked-up screen.
- Cutaways on the feature being named, between words; the hook and the price on the face (broll-cutaways).
- `{{DISCLAIMER}}` word for word, on screen long enough to read and legible at phone size.
- Numbers 1, 2, 3 in one style (typography), inside the safe band of social-formats; captions on every spoken word; no music, or very quiet.
- Label the AI presenter as each platform requires, and on screen where `{{MARKET}}` requires.

## Checks

- The beat seconds add up to 30.0 s; no clip's line exceeds 2.5 words per second.
- Every line in the script found in `facts.md`; no first-person use or result.
- Every screen frame in the cut comes from `screen/` (the timeline's sources listed); the demo data is plainly made up.
- With takes: the cut measured at 30.0 s; frame 0 a face with the text; text and the disclaimer legible in a frame rendered 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, size, file, poster, the labels for the upload.
