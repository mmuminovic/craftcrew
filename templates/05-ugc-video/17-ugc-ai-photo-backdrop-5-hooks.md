---
name: AI presenter over real photos, 5-hook test (5 × 20 s)
category: UGC video
description: A fictional AI presenter explains an offer in front of your real, licensed photos of it, in five 20 s versions with different hooks on one body, for ad tests; for trips, venues, events, courses and deadline offers. The first message writes the hooks, the script, a storyboard and the prompts; you generate the presenter clips in your own AI video tool, then they are edited in FilmCraft.
skills: ugc-video, promo-video, storyboard, video-prompts, voice-over, social-formats, typography, music-for-video
plan_first: false
generator: true
---
Make five 20 s UGC versions for `{{PRODUCT}}` from `{{BRAND}}`, each a different 3.0 s hook on one shared 17.0 s body, in which a fictional AI presenter explains what the offer includes in front of the user's real, licensed photos of it. The presenter is not a customer and never claims to have been there or used it. Use the skill ugc-video (path: AI presenter), hooks from promo-video, the board from storyboard, the prompts from video-prompts, the voice from voice-over when the presenter does not speak on camera, a quiet bed from SoundCraft (music-for-video) or none, and the edit in FilmCraft. CraftCrew generates no picture or video: the user makes the presenter's clips from `prompts.md`; every photo behind the presenter is real.

## Inputs

- `{{PRODUCT}}` — the offer, as it is sold (required).
- `{{BRAND}}` — who sells it (required).
- `{{INCLUDED}}` — the three things the offer includes, and `{{NOT_INCLUDED}}` — the main thing it does not (required; from `facts.md`).
- `{{PRESENTER}}` — the fictional presenter: age range, look, plain wardrobe in one color (optional; default: from the audience).
- `{{SPEECH}}` — `lip-sync`, `voice-over` (the narrator; the presenter does not mouth words) or `text` (default: `voice-over`; `lip-sync` only when the user says their tool does it).
- `{{CTA}}`, `{{URL}}`, `{{DEADLINE}}` — the ending and the booking deadline (only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose labelling and price-advertising rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{SLUG}}` — the short name every file starts with (default: from the offer).
- Material in `{{MATERIAL_FOLDER}}`:
  - `photos/` — real photos of the offer (the place, the venue, the room), owned or licensed, each listed with its source and license in `SOURCES.md` (required).
  - `facts.md` — dates, price, what is and is not included, places left, deadline, each with its source (required).
  - `assets/takes/` (in the session's folder, not in `{{MATERIAL_FOLDER}}`) — the user's generated reference and clips (only after they have generated them).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, at least 7 hooks scored, the 5 kept (type, line, score), the body's beats, the script per clip, every fact with its source.
2. `storyboard.md` and its sheets as PNG and PDF.
3. `prompts.md` — the presenter reference, one still and one motion prompt per hook clip and per body clip.
4. With `voice-over`: `{{SLUG}}_vo_hookA.wav` to `_hookE.wav` and `{{SLUG}}_vo_body.wav`, recorded with the narrator.
5. `handoff.md` — what to generate, in which order, with which prompt, where the takes go, the AI-content label every version needs, and that this template is sent again for the edit.

When the takes are in `assets/takes/`:

6. `{{SLUG}}_ugc-offer_20s_hookA_1080x1920.mp4` to `_hookE_`; a poster PNG per version; the FilmCraft project; `review.md` with the checks below and the hook table.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without the photos and their sources, stop and list what is needed: the backdrop is never generated or stock.
2. Write at least 7 hooks (promo-video), score them, keep 5 of different types (below). Write the body (below) and its script in `{{LANGUAGE}}` from `facts.md` only, heard as `{{SPEECH}}` sets; hooks for `{{PLATFORM}}`.
3. Board it (storyboard), write `prompts.md` (below); with `voice-over`, record the five hook lines and the body with the narrator now.
4. Write `handoff.md`. If `assets/takes/` is empty, the job ends here.
5. Otherwise check every take against the reference. Choose the layout (below) and edit in FilmCraft as the skill ugc-video describes (The native edit): one body sequence, five hook sequences of exactly 3.0 s into it.
6. Export frames at 0, 1, 2 and 3 s of every version, review against **Checks**, fix, export, write `review.md`.

## Hooks

Five of different types, each a clip of exactly 3.0 s (90 frames at 30 fps):

- A, result first: what the price buys, from `facts.md`.
- B, a question the audience asks themselves.
- C, contrarian: only when a true fact from `facts.md` follows it.
- D, curiosity: about the photos being the real place, only when they are.
- E, deadline: places left or the deadline, only as `facts.md` states them.

## Body

17.0 s after the hook, the same in every version (3.0 + 17.0 = 20.0 s):

| # | Seconds | Behind the presenter | What is said or shown |
|---|---|---|---|
| 1 | 3.0–7.0 | The main photo, a slow push-in. | The first thing included. |
| 2 | 7.0–11.0 | A second photo. | The second thing included. |
| 3 | 11.0–14.5 | `{{INCLUDED}}` as a list of text. | What is not included: `{{NOT_INCLUDED}}`. |
| 4 | 14.5–17.5 | The dates and the price as text. | The same, spoken. |
| 5 | 17.5–20.0 | The end card. | `{{CTA}}`, `{{URL}}` and `{{DEADLINE}}`. |

17.0 s (4.0 + 4.0 + 3.5 + 3.0 + 2.5). About 2.3 words per second: roughly 40 words in the body, 5–7 in each hook.

## Layout

- The presenter's clips are generated against a plain, evenly lit, light background, waist up, centred, so either layout below works.
- Keyed: only if `app_commands` shows that the installed FilmCraft or EffectCraft has a keyer; the presenter in the lower left third over the photo, the photo full frame, softened while the presenter speaks and sharp when it is the subject.
- Stacked, otherwise: the presenter's clip in the upper 768 px, the photo in the lower 1152 px (768 + 1152 = 1920), the text inside the safe band of social-formats.

## AI generator prompts

`prompts.md` holds, in this order (shapes from video-prompts):

- **Presenter reference**: opens with "a fictional, non-identifiable person, not resembling any real individual", then `{{PRESENTER}}`, against a plain light wall, soft frontal light, clean edges around the hair.
- **Stills and motion prompts** for the five hook clips and the body clips: a pointing gesture back over the shoulder, a turn to the lens, a nod; no props, no text or logos; with `lip-sync` the line inside its seconds and the mouth closed for the last half second, otherwise no speech and the mouth closed; 2–3 takes per clip, one model.
- No prompt describes or generates the place, the venue or anything of the offer.

## Craft rules

- Every photo behind the presenter is real and licensed, with its source in `SOURCES.md`.
- The presenter never claims to have been there, used it or enjoyed it; no ratings or reviews.
- Price, dates, places left, the deadline and what is not included only from `facts.md`, and the same in all five versions; the not-included line stays.
- The hooks differ; the body is identical, so the test compares hooks only.
- Label every version with the AI-content label of each platform, and on screen where `{{MARKET}}` requires.
- Captions on every spoken word (typography); music quiet under the voice, or none.

## Checks

- Each version measured on the exported file: 20.0 s, the hook exactly 90 frames.
- The body of all five versions identical (the same sequence nested, compared on the timeline).
- Every photo in the cut listed in `SOURCES.md`; no generated image of the offer.
- Every price, date and number on screen compared with `facts.md`; no first-person line in the script.
- Frames at 0, 1, 2 and 3 s of every version: the presenter's face and the hook text on frame 0; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the hook table (version, type, line, score) and, per version, length, size, file, poster, the labels for the upload.
