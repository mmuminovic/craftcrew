---
name: Creator try-on with a locked-camera reveal (35 s + 20 s ad)
category: UGC video
description: A real creator wears your clothing, shoes or bag through their own day, with the reveal on a cut from a locked camera. The first message writes the creator brief (.docx and .pdf), the scored hooks and the shot list. Once the clips are in raw/, it edits them in FilmCraft into a 35 s organic post and three 20 s ads, in 9:16 and 4:5.
skills: ugc-video, promo-video, campaign-plan, business-documents, social-formats, typography, music-for-video
plan_first: false
generator: false
---
Make a UGC try-on of `{{PRODUCT}}` by `{{BRAND}}`, filmed by a real creator, `{{CREATOR}}`, who wears it and says how it is for them. Use the skill ugc-video (path: real creator, mode: try-on), hooks from promo-video, the creator brief with campaign-plan and business-documents in WordCraft, and once the clips are in `raw/`, the edit in FilmCraft, with music from SoundCraft (music-for-video) when the cut uses any.

## Inputs

- `{{PRODUCT}}` — the piece or pieces worn, as the brand names them (required).
- `{{BRAND}}` — the brand (required).
- `{{CREATOR}}` — who films: name or handle, niche, usual style (required).
- `{{CREATOR_SIZE}}` — the size the creator wears and their height, in their own words (optional; never estimated, shown only as they say it).
- `{{KEY_MESSAGE}}` — the one thing a buyer should see (optional; default: from `facts.md`, such as the drape, the fit or the material).
- `{{AUDIENCE}}` — who it is for (optional; default: from the brand).
- `{{CTA}}`, `{{OFFER}}`, `{{URL}}` — the ad ending (`{{OFFER}}` and `{{URL}}` only from the material).
- `{{MUSIC_STYLE}}` — the bed under the voice (optional; default: a quiet, warm lo-fi bed, or none).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose ad-disclosure rules apply), `{{LANGUAGE}}` (of captions, text and the brief; default: the user's).
- `{{USAGE_RIGHTS}}` — organic, ads, for how long, as the contract states (otherwise MISSING).
- `{{DEADLINE}}`, `{{UPLOAD_LINK}}`, `{{CONTACT}}` — for the creator (MISSING when not given).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of each piece: front, back, a close-up of the material, and the size chart (required).
  - `brand/` — the logo, `brand.json` or the fonts and colors.
  - `facts.md` — material, care, sizes, price, each with its source.
  - `raw/` — the creator's clips (only once they have filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, at least 5 hooks scored, hook lines A, B and C, the beats with seconds, the talking points, every claim with its source.
2. `{{SLUG}}_creator-brief.docx` and `.pdf` — the creator brief (below).
3. `handoff.md` — sending the brief, the rights and disclosure agreed in writing before filming, the clips into `raw/`, then this template again for the edit.

When the clips are in `raw/`:

4. `{{SLUG}}_ugc-tryon_35s_1080x1920.mp4` — the organic cut, on hook A.
5. `{{SLUG}}_ugc-tryon_ad_20s_hookA_1080x1920.mp4`, `_hookB_`, `_hookC_`; every cut again at `_1080x1350`.
6. A poster PNG per cut; the selects table in `brief.md`; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the product photos are missing, stop and list what is needed.
2. Write at least 5 hook candidates (promo-video), score them, keep 3 the creator can say truthfully.
3. Lay out the beats (below) as a shot list with seconds and talking points.
4. Write the creator brief in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
5. If `raw/` is empty, the job ends here. Otherwise log the clips in a selects table (file, in and out, what it shows, usable, best take of each hook).
6. Edit in FilmCraft as the skill ugc-video describes (The native edit): the organic cut, then the 20 s ad body with a sequence per hook, then the 4:5 reframes.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export the finals and posters, write `review.md`.

## Beats

The try-on arc of the skill ugc-video. Organic cut 35.0 s:

| # | Beat | Seconds | What is seen and said |
|---|---|---|---|
| 1 | Before | 0.0–5.0 | The hook to camera with the piece in hand or over the shoulder; hook text from frame 1; then a still hold in the reveal framing. |
| 2 | Wearing it | 5.0–19.0 | A cut straight to the piece worn, same framing (the jump is the reveal); a full turn, a walk toward the camera, sitting down. |
| 3 | Detail | 19.0–27.5 | The material in daylight: the sleeve, a seam, the hem, the sole, the clasp, whatever a buyer wants closer. |
| 4 | Facts | 27.5–35.0 | `{{CREATOR_SIZE}}` as the creator says it, what they wear it with, the occasion, how it lasted through their day. The organic cut ends on their last line. |

35.0 s (5.0 + 14.0 + 8.5 + 7.5). Ad, 20.0 s: hook 0–3, reveal and turn 3–10, detail 10–14, facts 14–18, `{{CTA}}` and `{{OFFER}}` 18–20 (3 + 7 + 4 + 4 + 2).

## Creator brief

One or two pages in `{{LANGUAGE}}`, to the creator:

- The ask (a try-on for `{{PLATFORM}}` that shows `{{KEY_MESSAGE}}`, for `{{AUDIENCE}}`), `{{DEADLINE}}`, the disclosure of the platform and `{{MARKET}}`, `{{USAGE_RIGHTS}}`; the opinion is theirs.
- The filming notes of the skill ugc-video (Path A), and for this format: the phone on a tripod at chest height for the full-length shots; the tripod does not move between the before and the reveal.
- The shot list: hook lines A, B and C, three takes each, the piece in hand; the before, standing still 2 s; the reveal in the same framing, already dressed, still for 1 s, then moving; a slow full turn and three or four steps toward the camera (a mirror or someone filming); sitting down and standing up once; two or three close-ups in daylight; to camera, their size, their height, what they wear it with and for what; how it was after a day, if they wore it that long; the ad line two or three times.
- B-roll, 3–5 s each: the piece on a hanger, folded, worn while walking outside.
- What not to say: that it fits everyone, comparisons with other brands, prices they have not checked. `{{UPLOAD_LINK}}`, `{{CONTACT}}`.

## Craft rules

- Getting dressed is never shown; the reveal is the cut, on a word or a sound, and the piece is never taken off again in the edit.
- Framed far enough back that the fit reads, close enough that the piece is not lost; details in daylight.
- Size and height on screen exactly as the creator says them; no line about fitting everyone.
- A mirror is fine in real footage; no other brand's logo in frame.
- Captions on every spoken word in a creator-style font (typography), inside the safe band of social-formats; `{{MUSIC_STYLE}}` low under the voice and ducked, or none.
- Claims (material, care, price) only from `facts.md`; the experience and the verdict are the creator's.

## Checks

- Each cut measured on the exported file: 35.0 s and 20.0 s.
- Frames at 0, 1, 2 and 3 s of every cut: a face and the hook text on frame 0.
- The reveal frame and the frame before it side by side: the same framing.
- Captions read against the transcript; no cut mid-word or changing meaning.
- Size, height and every fact on screen compared with the creator's words and `facts.md`.
- Text legible in a frame rendered 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the disclosure the upload needs.
