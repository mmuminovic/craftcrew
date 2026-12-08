---
name: Creator haul of five items (45 s + 25 s ad)
category: UGC video
description: A real creator unpacks five items from one store or collection and puts each one where it belongs; for shops with several products (home, kitchen, beauty, clothing) and new collections. The first message writes the creator brief (.docx and .pdf), the hooks and the shot list. Once the clips are in raw/, it edits them in FilmCraft into a 45 s organic post and three 25 s ads.
skills: ugc-video, promo-video, campaign-plan, business-documents, social-formats, typography, music-for-video
plan_first: false
generator: false
---
Make a UGC haul of five items from `{{BRAND}}`'s `{{PRODUCT}}`, filmed by the real creator `{{CREATOR}}`: each item revealed once, put in its place and given one sentence in the creator's own words. Use the skill ugc-video (path: real creator; each item follows the unboxing rules: one reveal, then use), hooks from promo-video, the creator brief with campaign-plan and business-documents in WordCraft, and once the clips are in `raw/`, the edit in FilmCraft, with music from SoundCraft (music-for-video).

## Inputs

- `{{PRODUCT}}` — the collection or range the items come from (required).
- `{{BRAND}}` — the brand or store (required).
- `{{ITEMS}}` — the five items, by the names the store uses (required; from `facts.md`).
- `{{CREATOR}}` — who films: name or handle, niche, usual style (required).
- `{{ROOM}}` — where the items go (optional; default: the creator's own home, as it fits the items).
- `{{CTA}}`, `{{OFFER}}`, `{{URL}}` — the ad ending (`{{OFFER}}` and `{{URL}}` only from the material).
- `{{MUSIC_STYLE}}` — the bed (optional; default: upbeat, quiet under the voice).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose ad-disclosure rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{USAGE_RIGHTS}}`, `{{DEADLINE}}`, `{{UPLOAD_LINK}}`, `{{CONTACT}}` — from the user's words (MISSING otherwise).
- `{{SLUG}}` — the short name every file starts with (default: from the collection).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — a folder per item with its front photo (required).
  - `facts.md` — per item: name, price with the date it was checked, link; the offer; each with its source.
  - `raw/` — the creator's clips (only once filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, hook lines A, B and C, the order of the items, the beats, the talking points, every price with its source and date.
2. `{{SLUG}}_creator-brief.docx` and `.pdf` — the creator brief (below).
3. `handoff.md` — sending the items and the brief, rights and disclosure in writing, the clips into `raw/`, the prices to re-check on the day of posting, then this template again for the edit.

When the clips are in `raw/`:

4. `{{SLUG}}_ugc-haul_45s_1080x1920.mp4` — the organic cut, on hook A.
5. `{{SLUG}}_ugc-haul_ad_25s_hookA_1080x1920.mp4`, `_hookB_`, `_hookC_`.
6. A poster PNG per cut; the selects table in `brief.md`; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without a photo of every item, stop and list what is needed.
2. Order the items: the strongest first and last, the last one introduced as a re-hook. Pick the three strongest for the ad.
3. Score at least 5 hooks (promo-video), keep 3; lay out the beats (below).
4. Write the creator brief in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
5. If `raw/` is empty, the job ends here. Otherwise log the clips in a selects table; an item the creator did not like may be dropped, and its slot shared by the others.
6. Edit in FilmCraft as the skill ugc-video describes (The native edit): the organic cut, then the ad body with a sequence per hook.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beats

Organic cut 45.0 s:

| # | Beat | Seconds | What is seen and said |
|---|---|---|---|
| 1 | Hook | 0.0–4.0 | The creator with the closed parcels, the hook, the text naming five things for `{{ROOM}}`. |
| 2 | Five items | 4.0–40.0 | 7.2 s each, the same mini-arc: out of the parcel on a cut (1.5 s), carried to its place and set down (2.5 s), one sentence on why it goes there (2.0 s), its name and price on screen (1.2 s). |
| 3 | End | 40.0–45.0 | The room with all five in place; which one the creator would buy again, their choice. The organic cut ends on that line. |

45.0 s (4.0 + 5 × 7.2 + 5.0); each item 1.5 + 2.5 + 2.0 + 1.2 = 7.2 s. With four items, 9.0 s each. Ad, 25.0 s: hook 0–3, the three strongest items 3–21 (6.0 s each), the room 21–23, `{{CTA}}` and `{{OFFER}}` 23–25 (3 + 18 + 2 + 2).

## Creator brief

One or two pages in `{{LANGUAGE}}`, to the creator:

- The ask (a haul for `{{PLATFORM}}`), `{{DEADLINE}}`, the disclosure the platform and `{{MARKET}}` require, `{{USAGE_RIGHTS}}`; they need not praise everything, and an item they dislike can be left out.
- The filming notes of the skill ugc-video (Path A), and for this format: the phone on a tripod for the shots with them, handheld to follow each item to its place; no other brands' logos in frame where they can avoid it.
- The shot list: hook lines A, B and C, three takes each, among the parcels; per item, out of the parcel and held 2 s, carried to its place and set down, one sentence on why there, the item in place, still, 3 s; the room wide with all five, a slow pan; which one they would buy again; the ad line.
- The five items by name: `{{ITEMS}}`. `{{UPLOAD_LINK}}`, `{{CONTACT}}`.

## Craft rules

- Each item revealed once; the strongest first and last.
- A counter (1/5 … 5/5) in one style (typography), the name and price briefly on screen, inside the safe band of social-formats.
- Prices only from `facts.md`, with their date; `handoff.md` says to check them again before posting.
- The opinions are the creator's; no forced praise.
- Cuts on the word that names the item; captions on every spoken word; `{{MUSIC_STYLE}}` under the voice, ducked, with a drop before the last item.

## Checks

- Each cut measured on the exported file: 45.0 s and 25.0 s.
- Every name and price on screen compared with `facts.md`; the counter in order.
- Every item revealed once (the timeline read through item by item).
- Frames at 0, 1, 2 and 3 s: a face and the hook text on frame 0; the last line on the creator's face; captions against the transcript; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the disclosure the upload needs.
