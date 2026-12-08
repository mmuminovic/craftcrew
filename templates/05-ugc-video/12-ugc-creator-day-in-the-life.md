---
name: Creator day in the life with an app (45 s + 20 s ad)
category: UGC video
description: A real creator shows one day, ordinary or on an occasion they observe, with your app in it, through real screen recordings and filmed with respect for what they choose to keep private; for apps used through the day. The first message writes the creator brief (.docx and .pdf), the hooks and the moments. Once the footage is in raw/, it edits it in FilmCraft into a 45 s post and two 20 s ads.
skills: ugc-video, promo-video, campaign-plan, business-documents, broll-cutaways, social-formats, typography, music-for-video
plan_first: false
generator: false
---
Make a UGC "day in the life" in which the real creator `{{CREATOR}}` shows one day with `{{PRODUCT}}` by `{{BRAND}}`, each moment of the day told to camera and shown in a real screen recording; when the day is `{{OCCASION}}`, the video follows the creator's own way of keeping it. Use the skill ugc-video (path: real creator; the tutorial structure across the day, each step one moment), hooks from promo-video, the creator brief with campaign-plan and business-documents in WordCraft, and once the footage is in `raw/`, the edit in FilmCraft with the recordings laid as cutaways by broll-cutaways, and a quiet bed from SoundCraft (music-for-video) or none.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{BRAND}}` — the company behind it (required).
- `{{CREATOR}}` — who films: name or handle, niche, and that they really use the app (required).
- `{{MOMENTS}}` — the five moments of the day where the app is used, in order, each with the feature shown (required; from the creator's own day and `facts.md`).
- `{{OCCASION}}` — the holiday, religious or cultural season or national day the day falls on, if any (optional; without one, an ordinary day).
- `{{AUDIENCE}}` — who it is for (optional; default: from the brand).
- `{{CTA}}`, `{{URL}}` — the ad ending (`{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose ad-disclosure rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{USAGE_RIGHTS}}`, `{{DEADLINE}}`, `{{UPLOAD_LINK}}`, `{{CONTACT}}` — from the user's words (MISSING otherwise).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `facts.md` — the features shown, the price or that it is free, each with its source (required).
  - `occasion.md` — with an `{{OCCASION}}`: its dates for the filming year from an official source the user names, the terms the community uses, and what must not be filmed or shown (required with an occasion).
  - `brand/` — the app icon, the logo, `brand.json` or the colors.
  - `raw/` — the camera clips, and `raw/screen/` the creator's own screen recordings from the same day (only once filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, hook lines A and B, the five moments with seconds, the talking points, every claim with its source; with an occasion, its dates and terms with their source.
2. `{{SLUG}}_creator-brief.docx` and `.pdf` — the creator brief (below).
3. `handoff.md` — sending the brief, rights and disclosure in writing, the consent of anyone else in frame, the footage into `raw/`, then this template again for the edit.

When the footage is in `raw/`:

4. `{{SLUG}}_ugc-dayinlife_45s_1080x1920.mp4` — the organic cut, on hook A.
5. `{{SLUG}}_ugc-dayinlife_ad_20s_hookA_1080x1920.mp4` and `_hookB_`.
6. A poster PNG per cut; the selects table in `brief.md`; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. With an `{{OCCASION}}` and no `occasion.md`, stop and list what is needed: its dates are never assumed.
2. The moments come from the creator's real day; never script one they do not have. Score at least 5 hooks (promo-video), keep 2.
3. Lay out the moments (below) as a shot list with seconds; choose the three strongest for the ad.
4. Write the creator brief in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
5. If `raw/` is empty, the job ends here. Otherwise log the clips and recordings in a selects table; check every recording comes from the current app version.
6. Edit in FilmCraft as the skill ugc-video describes (The native edit), the recordings as cutaways by broll-cutaways, the time of day as small text in a corner.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

Organic cut 45.0 s; the time of each moment, taken from the footage, in a corner:

| # | Beat | Seconds | What is seen and said |
|---|---|---|---|
| 1 | Hook | 0.0–4.0 | The creator's face at the start of the day, the hook; hook text from frame 1. |
| 2 | Moment 1 | 4.0–11.0 | The place and what they are doing; the recording of that moment's feature as a cutaway, 2–3 s. |
| 3 | Moment 2 | 11.0–18.0 | The same pattern: a line to camera, the recording on the word that names it. |
| 4 | Moment 3 | 18.0–25.0 | The same pattern. |
| 5 | Moment 4 | 25.0–34.0 | The day's central moment, longer: the setting, the recording, the creator's line. |
| 6 | Moment 5 | 34.0–41.0 | The evening; what the day meant to them, in their words. |
| 7 | End | 41.0–45.0 | Their last line to camera, calm; no outro. |

45.0 s (4.0 + 7.0 + 7.0 + 7.0 + 9.0 + 7.0 + 4.0). Ad, 20.0 s: hook 0–3, the three strongest moments 3–7, 7–12 and 12–17, `{{CTA}}` 17–20 (3 + 4 + 5 + 5 + 3).

## Occasions and beliefs

With an `{{OCCASION}}`:

- Dates, times and names only from `occasion.md` and its official source; times shown on screen are the app's real screens from the day of filming, for the place where it was filmed.
- The community's own terms, as `occasion.md` gives them; no greeting, verse, prayer, sacred text, script or symbol is written or generated by you; any that appears comes from the creator's real footage or a verified source the user gives.
- Worship is never a prop: the creator alone decides what is filmed; prayer, ritual and family can stay out of frame entirely.
- No claim that the app replaces a teacher, a community or a tradition.
- Music: none, or a quiet instrumental bed the creator and `occasion.md` find fitting; never sacred recitation or chant as background.

## Creator brief

One or two pages in `{{LANGUAGE}}`, to the creator:

- The ask (a day in the life for `{{PLATFORM}}`, for `{{AUDIENCE}}`), `{{DEADLINE}}`, the disclosure the platform and `{{MARKET}}` require, `{{USAGE_RIGHTS}}`; film only what they are comfortable with; their words, their day.
- The filming notes of the skill ugc-video (Path A), and for this format: a lamp rather than a ceiling light in the dark hours; quiet.
- Screen recording: the phone's own recorder, notifications off, a clean status bar if possible, slow, 2 s still on every screen, on the same day as the camera footage.
- The shot list: hook lines A and B, three takes each; per moment, a short line to camera and the same moment on screen (the five moments: `{{MOMENTS}}`); the last line, calm; the ad line.
- Others in frame only with their consent; children only with a parent's written consent, or not at all. `{{UPLOAD_LINK}}`, `{{CONTACT}}`.

## Craft rules

- One day as one story: each moment follows from the one before; the recordings are the proof, kept sharp and from that day.
- Cutaways on the word that names the screen; the hook and the last line on the face (broll-cutaways).
- The day's own sounds come first; music quiet, instrumental, or none.
- Captions on every spoken word, the time of day and the numbers in one style (typography), inside the safe band of social-formats.
- The experience is the creator's; claims about the app only from `facts.md`.

## Checks

- Each cut measured on the exported file: 45.0 s and 20.0 s.
- Every screen in the cut comes from `raw/screen/`; the times on screen match the footage's own clock.
- With an occasion: every date, term and name on screen found in `occasion.md`; no generated sacred text or symbol anywhere.
- No person in frame without the consent noted in `handoff.md`.
- Frames at 0, 1, 2 and 3 s: a face and the hook text on frame 0; captions against the transcript; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the disclosure the upload needs.
