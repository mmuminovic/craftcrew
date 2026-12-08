---
name: Creator unboxing with one reveal (30 s + 20 s ad)
category: UGC video
description: A real creator opens your sealed package on camera: one reveal, one honest reaction, one item in use; for subscription boxes, gift sets, premium packaging and online orders. The first message writes the creator brief (.docx and .pdf), the hooks and the shot list. Once the clips are in raw/, it edits them in FilmCraft into a 30 s organic post and three 20 s ads.
skills: ugc-video, promo-video, campaign-plan, business-documents, social-formats, typography, music-for-video
plan_first: false
generator: false
---
Make a UGC unboxing of `{{PRODUCT}}` by `{{BRAND}}`: the creator `{{CREATOR}}` opens the real, sealed package on camera. Use the skill ugc-video (path: real creator, mode: unboxing), hooks from promo-video, the creator brief with campaign-plan and business-documents in WordCraft, and once the clips are in `raw/`, the edit in FilmCraft, with music from SoundCraft (music-for-video) when the cut uses any.

## Inputs

- `{{PRODUCT}}` — the package and what is in it, as the brand names it (required).
- `{{BRAND}}` — the brand (required).
- `{{CREATOR}}` — who films: name or handle, niche, usual style (required); whether the package was a gift or paid work is disclosed.
- `{{KEY_MESSAGE}}` — what the unboxing should leave the viewer with (optional; default: from `facts.md`).
- `{{CTA}}`, `{{OFFER}}`, `{{URL}}` — the ad ending (`{{OFFER}}` and `{{URL}}` only from the material).
- `{{MUSIC_STYLE}}` — the bed under the voice (optional; default: light and upbeat, quiet, or none).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose ad-disclosure rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{USAGE_RIGHTS}}`, `{{DEADLINE}}`, `{{UPLOAD_LINK}}`, `{{CONTACT}}` — from the user's words (MISSING otherwise).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the closed package, the inside, and every item (required).
  - `facts.md` — the contents list, price, offer, each with its source.
  - `raw/` — the creator's clips (only once filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, hook lines A, B and C, the beats, the talking points, every claim with its source.
2. `{{SLUG}}_creator-brief.docx` and `.pdf` — the creator brief (below).
3. `handoff.md` — sending the package sealed and marked not to be opened before filming, rights and disclosure in writing, the clips into `raw/`, then this template again for the edit.

When the clips are in `raw/`:

4. `{{SLUG}}_ugc-unboxing_30s_1080x1920.mp4` — the organic cut, on hook A.
5. `{{SLUG}}_ugc-unboxing_ad_20s_hookA_1080x1920.mp4`, `_hookB_`, `_hookC_`.
6. A poster PNG per cut (the reveal frame); the selects table in `brief.md`; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without photos of the package and items, stop and list what is needed.
2. Score at least 5 hooks (promo-video), keep 3; pick the two strongest items for the ad.
3. Lay out the beats (below) as a shot list with seconds.
4. Write the creator brief in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
5. If `raw/` is empty, the job ends here. Otherwise log the clips in a selects table.
6. Edit in FilmCraft as the skill ugc-video describes (The native edit): the organic cut, then the ad body with a sequence per hook.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

The unboxing arc of the skill ugc-video. Organic cut 30.0 s:

| # | Beat | Seconds | What is seen and said |
|---|---|---|---|
| 1 | The package | 0.0–4.5 | The closed package on the table, the creator beside it, the hook; nothing of the contents visible. |
| 2 | The reveal | 4.5–15.0 | The only reveal: the lid up on a cut, the items lifted out one by one, each held 2 s toward the lens with its name briefly on screen. |
| 3 | The reaction | 15.0–19.5 | The creator's face reacting to one specific detail. |
| 4 | What it does | 19.5–30.0 | One item put to use on camera, not talked about; the organic cut ends on the creator's last line. |

30.0 s (4.5 + 10.5 + 4.5 + 10.5). Ad, 20.0 s: package 0–3, reveal of the two strongest items 3–10, reaction 10–13, use 13–18, `{{CTA}}` and `{{OFFER}}` 18–20 (3 + 7 + 3 + 5 + 2).

## Creator brief

One or two pages in `{{LANGUAGE}}`, to the creator:

- The ask (an unboxing for `{{PLATFORM}}` that leaves `{{KEY_MESSAGE}}`), `{{DEADLINE}}`, the disclosure the platform and `{{MARKET}}` require (and whether it was a gift), `{{USAGE_RIGHTS}}`; do not open the package before filming; the reaction is theirs, they need not love everything.
- The filming notes of the skill ugc-video (Path A), and for this format: a clear table by a window, nothing unrelated on it; the phone on a tripod slightly above table height; a second phone for a top-down angle if they have one.
- The shot list: hook lines A, B and C, three takes each, the closed package in front of them; the closed package with their face, saying what they expect; the opening, as hard or easy as it really is, from their angle and from above; each item held 2 s, named in their words; a reaction to the one detail they liked most (or least); one item tried on camera; the ad line.
- B-roll: inserts and cards, the packing material close, all items laid out top-down. `{{UPLOAD_LINK}}`, `{{CONTACT}}`.

## Craft rules

- One reveal. No glimpse of the contents before it; the package is shut, then empty, then never seen again; whatever opened it is put down and forgotten.
- One reaction to one detail, not a list of superlatives.
- Every item named on screen is from the contents list in `facts.md`.
- A sound effect only on the lid's cut; `{{MUSIC_STYLE}}` quiet under the voice and ducked, a short drop on the reaction.
- Captions on every spoken word in a creator-style font (typography), inside the safe band of social-formats.

## Checks

- Each cut measured on the exported file: 30.0 s and 20.0 s.
- The frames before the reveal checked one by one: no item visible.
- Every item name on screen compared with `facts.md`.
- Frames at 0, 1, 2 and 3 s: a face and the hook text on frame 0; captions against the transcript; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the disclosure the upload needs.
