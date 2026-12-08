---
name: Creator comparison against the old way (30 s)
category: UGC video
description: A real creator runs a fair, filmed split-screen test of your product against a generic, unbranded alternative, never a named competitor; for products that replace a habit (reusables, containers, filters, tools). The first message writes the test protocol, the creator brief (.docx and .pdf) and the hooks. Once the clips are in raw/, it edits them in FilmCraft into 30 s cuts in 9:16 and 4:5.
skills: ugc-video, promo-video, campaign-plan, business-documents, social-formats, typography
plan_first: false
generator: false
---
Make a UGC comparison in which the real creator `{{CREATOR}}` tests `{{PRODUCT}}` by `{{BRAND}}` against `{{OLD_WAY}}`, a generic, unbranded alternative, on camera, under the same conditions, and shows the outcome as it is. Use the skill ugc-video (path: real creator, mode: review with a test), hooks from promo-video, the creator brief with campaign-plan and business-documents in WordCraft, and once the clips are in `raw/`, the split-screen edit in FilmCraft.

## Inputs

- `{{PRODUCT}}` — the product (required).
- `{{BRAND}}` — the brand (required).
- `{{OLD_WAY}}` — what people use instead, described generically and filmed with no brand, logo or packaging (required).
- `{{DIFFERENCES}}` — the one or two differences the test shows, each from `facts.md` with its source (required).
- `{{TEST_1}}` and `{{TEST_2}}` — the two tests, each safe for both sides (required; `{{TEST_2}}` may be run on the product alone when the old way must not do it, with the reason said).
- `{{CREATOR}}` — who films: name or handle, niche (required).
- `{{CTA}}`, `{{URL}}` — the ending (`{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose ad-disclosure and comparative-advertising rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{USAGE_RIGHTS}}`, `{{DEADLINE}}`, `{{UPLOAD_LINK}}`, `{{CONTACT}}` — from the user's words (MISSING otherwise).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the product (required).
  - `facts.md` — the differences, with their sources, the price (required).
  - `raw/` — the creator's clips (only once filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, hook lines A, B and C, the beats, every claim with its source, and the test protocol: what, how much, for how long, from which angle, the same for both sides.
2. `{{SLUG}}_creator-brief.docx` and `.pdf` — the creator brief (below).
3. `handoff.md` — sending the brief, rights and disclosure in writing, an unbranded alternative bought or its labels removed, the clips into `raw/`, then this template again for the edit.

When the clips are in `raw/`:

4. `{{SLUG}}_ugc-comparison_30s_hookA_1080x1920.mp4`, `_hookB_`, `_hookC_`; and hook A at `_1080x1350`.
5. A poster PNG per cut (the split on the evidence); the selects table and the test's outcome as filmed in `brief.md`; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without a source for each difference, stop and list what is needed.
2. Write the test protocol: the same quantity, the same time, the same framing and light for both sides; a test that is unsafe for either side is replaced.
3. Score at least 5 hooks (promo-video), keep 3; lay out the beats (below).
4. Write the creator brief in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
5. If `raw/` is empty, the job ends here. Otherwise log the clips and write the outcome as filmed. If the outcome does not show the difference, do not edit it into one: write that in `review.md` and stop.
6. Edit in FilmCraft as the skill ugc-video describes (The native edit), with the split screen (below); a sequence per hook; then the 4:5 reframe.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

30.0 s:

| # | Beat | Seconds | What is seen and said |
|---|---|---|---|
| 1 | Hook | 0.0–3.0 | The creator holding one of each, the hook; hook text from frame 1. |
| 2 | Setup | 3.0–6.0 | The same start for both, split screen, top-down. |
| 3 | Test 1 | 6.0–14.0 | `{{TEST_1}}` on both sides at the same moment, the seconds counted on screen. |
| 4 | Evidence 1 | 14.0–19.0 | The outcome close on both sides, the creator pointing. |
| 5 | Test 2 | 19.0–25.0 | `{{TEST_2}}`; on the product alone when the old way must not do it, with the reason said. |
| 6 | Verdict | 25.0–30.0 | The creator's own verdict, including one drawback of the product, product in hand; in the ads, `{{CTA}}` and `{{URL}}` as text over its last 2 s. |

30.0 s (3.0 + 3.0 + 8.0 + 5.0 + 6.0 + 5.0).

## Split screen

- 9:16 side by side: two halves of 540×1920; or stacked: two halves of 1080×960.
- Both halves graded alike, the same scale, the same moment; labels "the old way" and `{{BRAND}}` (no name of anyone else's product).
- 4:5: stacked halves of 1080×675.

## Creator brief

One or two pages in `{{LANGUAGE}}`, to the creator:

- The ask (a comparison for `{{PLATFORM}}`), `{{DEADLINE}}`, the disclosure the platform and `{{MARKET}}` require, `{{USAGE_RIGHTS}}`; whatever happens is what we show, so the test is never repeated until it works.
- The alternative: generic, no brand, logo or sticker in frame.
- The filming notes of the skill ugc-video (Path A), and for this format: the phone on a tripod, the same framing and height for both sides (side by side, or one after the other without moving the tripod), a plain surface.
- The shot list: hook lines A, B and C, three takes each; the setup, top-down; test 1 on both, the seconds counted aloud; the outcome close, held 3 s; test 2, and why if it is run on one side only; the verdict, with one thing they do not like.
- `{{UPLOAD_LINK}}`, `{{CONTACT}}`.

## Craft rules

- A fair test: the same conditions on both sides, written in the protocol and visible on screen.
- The outcome in the edit is the outcome in the footage; nothing is sped, cropped or re-timed to change it.
- No competitor's name, logo, packaging or shape that identifies one; `{{DIFFERENCES}}` only as `facts.md` states them, with their source.
- The drawback stays in the verdict.
- Only real sound effects; no music, or quiet. Captions on every spoken word (typography), inside the safe band of social-formats.

## Checks

- Each cut measured on the exported file: 30.0 s.
- Every frame of the alternative checked for a logo, label or brand mark.
- The outcome in the cut compared with the raw clip, frame by frame at the evidence beat.
- The protocol in `brief.md` matches what the footage shows (quantity, time, framing).
- Frames at 0, 1, 2 and 3 s: a face and the hook text on frame 0; captions against the transcript; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the disclosure the upload needs.
