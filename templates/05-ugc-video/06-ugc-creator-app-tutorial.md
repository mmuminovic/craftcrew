---
name: Creator app tutorial with screen recordings (45 s + 47 s ad)
category: UGC video
description: A real user, creator or employee shows one job in your app or software, talking to camera with real screen recordings as cutaways; for SaaS, apps and small-business tools. The first message writes the creator brief (.docx and .pdf), the hooks and the step list. Once the clips and recordings are in raw/, it edits them in FilmCraft into 45 s cuts (9:16 and 16:9) and 47 s ads.
skills: ugc-video, promo-video, campaign-plan, business-documents, broll-cutaways, social-formats, typography
plan_first: false
generator: false
---
Make a UGC tutorial in which `{{CREATOR}}` shows how to do `{{TASK}}` in `{{PRODUCT}}` by `{{BRAND}}`: their face to camera, each step shown in a real screen recording of a demo account. Use the skill ugc-video (path: real creator, mode: tutorial), hooks from promo-video, the creator brief with campaign-plan and business-documents in WordCraft, and once the footage is in `raw/`, the edit in FilmCraft with the screen recordings laid as cutaways by broll-cutaways.

## Inputs

- `{{PRODUCT}}` — the app or software (required).
- `{{BRAND}}` — the company behind it (required).
- `{{TASK}}` — the one job the video shows, as a user would name it (required).
- `{{CREATOR}}` — who films and their relation to the brand: a customer, a paid creator, an employee or a partner (required; the relation is disclosed).
- `{{PRODUCT_VERSION}}` — the app version the steps are recorded in (optional; default: the current one, named in `brief.md`).
- `{{AUDIENCE}}` — who does this job (optional; default: from the brand).
- `{{CTA}}`, `{{OFFER}}` (such as a free trial), `{{URL}}` — the ad ending (`{{OFFER}}` and `{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels, TikTok and LinkedIn), `{{MARKET}}` (whose ad-disclosure rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{USAGE_RIGHTS}}`, `{{DEADLINE}}`, `{{UPLOAD_LINK}}`, `{{CONTACT}}` — from the user's words (MISSING otherwise).
- `{{SLUG}}` — the short name every file starts with (default: from the product and the task).
- Material in `{{MATERIAL_FOLDER}}`:
  - `facts.md` — the exact steps of the task in the app, the demo account to use, the offer and the price, each with its source (required).
  - `brand/` — the app icon, the logo, `brand.json` or the fonts and colors.
  - `raw/` — the camera clips, and `raw/screen/` the screen recordings of the same steps on the demo account (only once filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, hook lines A, B and C, the four steps, the beats with seconds, the talking points, every claim with its source.
2. `{{SLUG}}_creator-brief.docx` and `.pdf` — the creator brief (below).
3. `handoff.md` — sending the brief, rights and disclosure in writing, the demo account ready, the footage into `raw/`, then this template again for the edit.

When the footage is in `raw/`:

4. `{{SLUG}}_ugc-tutorial_45s_1080x1920.mp4` and `_45s_1920x1080.mp4` — the organic cuts, on hook A.
5. `{{SLUG}}_ugc-tutorial_ad_47s_hookA_1080x1920.mp4`, `_hookB_`, `_hookC_`.
6. A poster PNG per cut; the selects table in `brief.md`; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without the steps of the task, stop and list what is needed.
2. Fit the task to four numbered steps: three actions give the spare slot to the result; more than four fold neighbouring clicks together.
3. Score at least 5 hooks (promo-video), keep 3 the creator can say truthfully. A time claim (how fast the task is) only when `facts.md` states it with a source or the uncut recording shows it.
4. Write the creator brief in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
5. If `raw/` is empty, the job ends here. Otherwise log the camera clips and screen recordings in a selects table; check each recording shows the steps of `facts.md` in this version.
6. Edit in FilmCraft as the skill ugc-video describes (The native edit), the screen recordings as cutaways by broll-cutaways; then the 16:9 sequence and the hook B and C ad sequences.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

The tutorial arc of the skill ugc-video. Organic cut 45.0 s; the ad adds a 2.0 s ending (47.0 s).

| # | Beat | Seconds | What is seen and said |
|---|---|---|---|
| 1 | Setting up | 0.0–6.0 | The creator's face and the laptop or phone in frame, the hook to camera, hook text from frame 1. |
| 2 | Steps 1–4 | 6.0–38.0 | Four steps of 8.0 s, numbered on screen: one sentence to camera, the screen recording of that step (a punch-in on the control they click), back to the face. |
| 3 | Result | 38.0–45.0 | The finished result on screen (demo data), then the creator's last line to camera. |
| 4 | Ad ending | 45.0–47.0 | `{{CTA}}`, `{{OFFER}}`, `{{URL}}`, the app icon. |

45.0 s (6.0 + 4 × 8.0 + 7.0), the ad 47.0 s.

## Layout

- 9:16: the face full frame; the screen as a cutaway, scaled up to the part that matters, never stretched.
- 16:9: the screen full frame through the steps; the face in a circle in a lower corner only while they talk over the screen; the hook and the last line on the face, full frame.
- Never a generated cursor or a mocked-up screen: what is on screen is the recording.

## Creator brief

One or two pages in `{{LANGUAGE}}`, to the creator:

- The ask (for `{{PLATFORM}}`, aimed at `{{AUDIENCE}}`), `{{DEADLINE}}`, the disclosure (paid, or their relation to `{{BRAND}}`) as the platform and `{{MARKET}}` require, `{{USAGE_RIGHTS}}`; their honest view, including anything that feels slow.
- The filming notes of the skill ugc-video (Path A), with the laptop or phone visible beside them.
- Screen recording: the demo account from `facts.md`, never real clients' data; notifications off; text zoomed so it reads on a phone; slow, with a one-second pause after every click; the finished result held 3 s without moving the pointer.
- The shot list: hook lines A, B and C, three takes each; per step, one sentence to camera and the same step on screen (the four steps listed); the last line, what this means for their work; the ad line.
- B-roll: hands on the keyboard, the desk, closing the laptop. `{{UPLOAD_LINK}}`, `{{CONTACT}}`.

## Craft rules

- One job done properly, not a tour of features; every step as it is in the app today.
- Cutaways on the thing being named, never mid-word; the hook, the claims and the last line on the face (broll-cutaways).
- Demo data only; no real customer, invoice, name or number of a real person on screen.
- Step numbers in one style (typography), inside the safe band of social-formats; captions on every spoken word; no music, or very quiet.
- The creator's experience is theirs; an employee or partner is disclosed as such.

## Checks

- Each cut measured on the exported file: 45.0 s and 47.0 s.
- Every step on screen compared with `facts.md`: same order, same controls, in `{{PRODUCT_VERSION}}`.
- Every screen frame read at 100 % in the 9:16 export: the text legible on a phone.
- No real person's data in any frame of the recordings (checked frame by frame at each step).
- Frames at 0, 1, 2 and 3 s: a face and the hook text on frame 0; captions against the transcript; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the disclosure the upload needs.
