---
name: Founder story from real answers (60 s + 30 s ad)
category: UGC video
description: The founder films themselves answering six questions where they work, and the story is built from their real words, hands at work and archive photos; for small brands, makers and family businesses. The first message writes the questions and a shooting guide (.docx and .pdf). Once the footage is in raw/, it edits it in FilmCraft into a 60 s story in 9:16 and 4:5 and two 30 s ads.
skills: ugc-video, promo-video, campaign-plan, business-documents, broll-cutaways, social-formats, typography, music-for-video
plan_first: false
generator: false
---
Make a UGC founder story for `{{BRAND}}`, told by the founder `{{FOUNDER}}` in their own words where they make `{{PRODUCT}}`. You write the structure and the questions; the story is theirs, true, and never read from a script. Use the skill ugc-video (path: real creator, mode: review as a story: claim = why they started, test = how it is made, evidence = the place and the product, concession = what is hard, verdict = why they keep going), hooks chosen from the transcript with promo-video, the guide with campaign-plan and business-documents in WordCraft, and once the footage is in `raw/`, the edit in FilmCraft with the hands at work and the archive laid as cutaways by broll-cutaways, and a quiet bed from SoundCraft (music-for-video).

## Inputs

- `{{BRAND}}` — the business (required).
- `{{FOUNDER}}` — who tells the story (required; it is their own video, with their consent to use it as an ad).
- `{{PRODUCT}}` — what they make or offer (required).
- `{{AUDIENCE}}` — who it is for (optional; default: from the brand).
- `{{CTA}}`, `{{URL}}` — the ad ending (`{{URL}}` only from the material).
- `{{MUSIC_STYLE}}` — the bed (optional; default: warm and acoustic, quiet, or none).
- `{{PLATFORM}}` (default: Instagram Reels, TikTok and Facebook), `{{MARKET}}`, `{{LANGUAGE}}` (of the guide and the captions; default: the user's).
- `{{DEADLINE}}`, `{{UPLOAD_LINK}}` — for the founder (MISSING when not given).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `facts.md` — the year founded, what is made and how, certifications, each with its source (required).
  - `archive/` — old photos of the first products and the place, each with its year (optional, the strongest cutaway there is).
  - `raw/` — the founder's answers, the hands at work, the place wide (only once filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, the six questions, the structure with seconds, every claim with its source.
2. `{{SLUG}}_shooting-guide.docx` and `.pdf` — the guide (below).
3. `handoff.md` — the shoot, the archive photos to photograph straight on with their years, the footage into `raw/`, then this template again for the edit.

When the footage is in `raw/`:

4. `{{SLUG}}_ugc-story_60s_1080x1920.mp4` and `_60s_1080x1350.mp4`.
5. `{{SLUG}}_ugc-story_ad_30s_hookA_1080x1920.mp4` and `_hookB_`, the hooks being the founder's own strongest sentences.
6. A poster PNG per cut; the transcript and the chosen sentences in `brief.md`; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. Fit the six questions (below) to `{{PRODUCT}}` and the founder; write the guide in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
3. If `raw/` is empty, the job ends here. Otherwise run `transcript.generate` on every answer; score at least 5 of the founder's own sentences as hooks (promo-video) and keep 2.
4. Pick the strongest sentences per part of the structure; never join parts of two sentences into a new claim.
5. Edit in FilmCraft as the skill ugc-video describes (The native edit): the 60 s story, the hands at work and the archive as cutaways (broll-cutaways), then the 30 s ad per hook, then the 4:5 reframe.
6. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Questions

The founder answers to camera; nothing is read.

1. When did you make your first `{{PRODUCT}}`, and why? (a specific moment)
2. What was hardest in the first year?
3. What does making one look like, step by step?
4. What would you never do or put in it, and why?
5. What has a customer told you, unprompted, that you still remember? (no customer's name)
6. Why do you keep doing this?

## Structure

60.0 s:

| # | Part | Seconds | What is seen and heard |
|---|---|---|---|
| 1 | Hook | 0.0–5.0 | The founder's strongest sentence from the transcript, on their face. |
| 2 | The beginning | 5.0–17.0 | Answer 1, with an archive photo and its year as a cutaway. |
| 3 | How it is made | 17.0–33.0 | Answer 3, their hands at work as cutaways, the face in between. |
| 4 | Honestly | 33.0–42.0 | Answer 2 or 4. |
| 5 | Why | 42.0–54.0 | Answer 6, the place wide, the finished products. |
| 6 | End | 54.0–60.0 | Their last sentence on their face; no outro. |

60.0 s (5.0 + 12.0 + 16.0 + 9.0 + 12.0 + 6.0). Ad, 30.0 s: hook 0–3, how it is made 3–15, why 15–26, `{{CTA}}` 26–30 (3 + 12 + 11 + 4).

## Shooting guide

One or two pages in `{{LANGUAGE}}`, to the founder:

- What it is for: a story for `{{PLATFORM}}`, for `{{AUDIENCE}}`. This is not a script: answer as if to a friend; there are no wrong answers.
- The filming notes of the skill ugc-video (Path A), and for this format: the phone on a tripod at eye level, facing the window, machines off while they talk; look into the lens.
- Each question answered at least twice: once freely, once shorter.
- Hands at work, 5–10 s each, every stage of making; the place wide, 10 s, a slow pan; the finished products.
- Archive photos photographed straight on in daylight, each year written down.
- The ad line two or three times. `{{UPLOAD_LINK}}`, `{{DEADLINE}}`.

## Craft rules

- Every sentence used is the founder's, whole, and keeps its meaning; the hook is a real sentence of theirs.
- Everything is real: the place, the hands, the product, the archive; no generated or stock imagery behind or around the founder.
- Every claim verifiable from `facts.md` (certifications, "handmade", origins); no customer's name or face without consent.
- Archive photos with a slow push-in and their real years; cutaways on what the founder names.
- Captions on every spoken word in a calm style (typography), inside the safe band of social-formats; `{{MUSIC_STYLE}}` quiet under the voice, or none. Any ad disclosure `{{MARKET}}` requires is noted for the upload.

## Checks

- Each cut measured on the exported file: 60.0 s and 30.0 s.
- Every sentence in the cut found whole in the transcript; no two half-sentences joined.
- Every year on screen matches the one written for its archive photo; every claim found in `facts.md`.
- Frames at 0, 1, 2 and 3 s: the founder's face on frame 0; captions against the transcript; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster.
