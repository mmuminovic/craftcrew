---
name: AI presenter first look at a product (20 s, 2 hooks)
category: UGC video
description: A fictional AI presenter shows what a physical product is built to do, with no claimed experience; for gadgets, tools and accessories, or to test a script before paying a creator. The first message writes the script, a storyboard and the prompts; you generate the presenter and the clips in your own AI image and video tool, then the takes are edited in FilmCraft into two 20 s versions.
skills: ugc-video, promo-video, storyboard, video-prompts, ai-commercial, voice-over, social-formats, typography
plan_first: false
generator: true
---
Make a 20 s UGC first look at `{{PRODUCT}}` by `{{BRAND}}` with a fictional AI presenter who shows and explains what the product is made to do, from the user's facts, and never claims to have used it. Use the skill ugc-video (path: AI presenter, mode: review as a first look), hooks from promo-video, the board from storyboard, the prompts from video-prompts with the product lock of ai-commercial, the voice from voice-over when the presenter does not speak on camera, and the edit in FilmCraft. CraftCrew generates no picture or video: the stills and clips are made by the user from `prompts.md`.

## Inputs

- `{{PRODUCT}}` — the product, as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{KEY_MESSAGE}}` — what the product is made to do, in one line (optional; default: from `facts.md`).
- `{{PRESENTER}}` — the fictional presenter: age range, look, plain wardrobe (optional; default: someone the audience recognizes as themselves).
- `{{SETTING}}` — the real-looking place where the product is used (optional; default: from the product).
- `{{SPEECH}}` — how the lines are heard: `lip-sync` (the user's video tool renders lip-synced speech), `voice-over` (CraftCrew's narrator; the presenter does not mouth words) or `text` (on-screen text only) (default: `voice-over`; `lip-sync` only when the user says their tool does it).
- `{{AUDIENCE}}` — who it is for (optional; default: from the brand and the product).
- `{{CTA}}` and `{{URL}}` — the ending (`{{URL}}` only from the material).
- `{{PLATFORM}}` — where it runs (default: Instagram Reels and TikTok); `{{MARKET}}` — whose labelling rules apply (default: from the brand).
- `{{LANGUAGE}}` — of the script, the captions and the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product: front, three-quarter, the part that does the work, and a packshot with the logo (required).
  - `facts.md` — what it does, specifications, compatibility, limits, each with its source.
  - `footage/` — real phone clips of the product working (optional; the only way the product is shown performing).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's generated presenter reference, stills and clips (only after they have generated them).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, at least 5 hooks scored, hooks A and B, the beats, the full script split per clip, every claim with its source.
2. `storyboard.md` and the storyboard sheets as PNG and PDF (rough frames, one panel per shot).
3. `prompts.md` — the presenter reference prompt, one still prompt per generated shot, one motion prompt per clip, the product lock text.
4. With `{{SPEECH}}` = `voice-over`: `{{SLUG}}_vo_hookA.wav`, `_hookB.wav` and the body recorded with the narrator, and their timings in `brief.md`.
5. `handoff.md` — what the user generates, in which order, with which prompt, how the takes are named and where they go (`assets/takes/`), the AI-content label each platform needs at upload, and that this template is sent again for the edit.

When the takes are in `assets/takes/`:

6. `{{SLUG}}_ugc-firstlook_20s_hookA_1080x1920.mp4` and `_hookB_`, and both at `_1080x1350`.
7. A poster PNG per cut; the chosen takes logged in `brief.md`; the saved FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If the product photos are missing, stop and list what is needed: never an invented stand-in for the product.
2. Write at least 5 hook candidates (promo-video), score them, keep A and B. Write the script per beat (below) in `{{LANGUAGE}}`, for `{{AUDIENCE}}` on `{{PLATFORM}}`, from `facts.md` only, within its seconds; beats 3 and 5 carry `{{KEY_MESSAGE}}`.
3. Board it with the storyboard skill: `storyboard.md` and rough-frame sheets in FigCraft or VectorCraft, the picture source of every panel marked (generated, the user's footage, a product photo).
4. Write `prompts.md` (below). With `voice-over`, record the hook lines and the body with the narrator now and time the clips to them.
5. Write `handoff.md`. If `assets/takes/` is empty, the job ends here.
6. Otherwise check every take against the reference and the product photos; reject a changed product, a second face or a wrong hand count. Composite every readable label and logo from the packshot (ai-commercial). Edit in FilmCraft as the skill ugc-video describes (The native edit): a sequence per hook into the same body, then the 4:5 reframes.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export the finals and the posters, write `review.md`.

## Beats

20.0 s; the hook is a clip of its own, the body is shared.

| # | Seconds | What is seen | What is said |
|---|---|---|---|
| 1 | 0.0–2.5 | Selfie at arm's length in `{{SETTING}}`, face mid-line, the product beside the face; hook text from frame 1. | Hook A or B. |
| 2 | 2.5–5.0 | The presenter holds the product toward the lens and turns it once. | What it is. |
| 3 | 5.0–8.0 | What it does: the user's real clip from `footage/`; without one, the product photo with the specification from `facts.md` as text. Never a generated demonstration. | What it is made to do, from `facts.md`. |
| 4 | 8.0–10.5 | Close-up of the part that does the work, product at rest, a slow push-in. | — |
| 5 | 10.5–13.5 | The presenter points at a visible feature. | A second fact. |
| 6 | 13.5–16.0 | The presenter to camera. | A limit, stated as a fact from `facts.md` (dropped if there is none; its seconds go to beat 5). |
| 7 | 16.0–18.0 | The presenter to camera. | A reason to try it, never a verdict. |
| 8 | 18.0–20.0 | Packshot, `{{CTA}}`, small logo. | `{{CTA}}`. |

The beats add up to 20.0 s (2.5 + 2.5 + 3.0 + 2.5 + 3.0 + 2.5 + 2.0 + 2.0). About 2.3 words per second: roughly 40–45 words, each line inside its own clip.

## AI generator prompts

`prompts.md` holds, in this order (shapes from video-prompts and ai-commercial):

- **Presenter reference** (one image): opens with "a fictional, non-identifiable person, not resembling any real individual", then `{{PRESENTER}}`, a plain wardrobe with no text or logos, a front-camera selfie at arm's length, available light, sensor grain, real skin, empty hands.
- **Product lock**: one description of the product's shape, color and material, pasted unchanged into every prompt; the real photo as the reference; the words of the label never in a prompt.
- **Stills**, one per generated shot: the approved reference as image 1, the product photo as image 2, the framing and action of its panel, "a phone video in a real place", no text, logos or mirrors, the right count of well-formed hands (a selfie leaves one free hand).
- **Motion prompts**, one per still: image to video, what moves, the camera, the pace, the audio; with `lip-sync` the line in quotes inside its seconds, otherwise no speech and the mouth closed; 2–3 takes per clip, one model for all.
- Nothing in any prompt shows the product working, a result, a rating or anything the presenter has used.

## Craft rules

- The presenter is fictional and a presenter, never a customer: no first-person experience, no ownership, no ratings, results or "best purchase"; only what the product is made to do and what is visible.
- The product's performance appears only in the user's real footage; a generated shot shows the product at rest or being held.
- One presenter reference and one product description in every shot; one primary action per shot; a change of state on a cut.
- Label: the AI-content label of each platform and, where the platform or the law of `{{MARKET}}` asks for it, a small "AI presenter" note on screen; state it in `handoff.md`.
- Captions on every spoken word in a creator-style font (typography), inside the safe band of social-formats; jump cuts and a punch-in on the key word; music very quiet or none.

## Checks

- The beat seconds in `brief.md` and `storyboard.md` add up to 20.0 s; every line fits its clip at no more than 2.5 words per second.
- The product lock text is identical in every prompt (compared as text); no label words, no first-person line and no demonstration in any prompt or line.
- Every claim in the script found in `facts.md`.
- With takes: the same face in every shot and the product the same shape and color as its photo (frames side by side); hands counted in every take.
- With takes: each cut measured at 20.0 s; frames at 0, 1, 2 and 3 s show a face and the hook text; text legible in a frame rendered 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, and the labels the upload needs.
