---
name: Creator fit check cut on the beat (15 s, 3 hooks)
category: UGC video
description: A fast outfit check by a real creator, cut on a 120 BPM beat with the reveal on a cut; for clothing, sportswear and shoes, outfit-of-the-day posts and three-hook ad tests. The first message writes the creator brief (.docx and .pdf), the hooks and the shot list. Once the clips are in raw/, it edits them in FilmCraft, with a SoundCraft bed or none, into a 15 s organic post and three 15 s ads.
skills: ugc-video, promo-video, campaign-plan, business-documents, social-formats, typography, music-for-video
plan_first: false
generator: false
---
Make a 15 s UGC fit check of `{{PRODUCT}}` by `{{BRAND}}`, filmed by the real creator `{{CREATOR}}`, cut on the beat. Use the skill ugc-video (path: real creator, mode: try-on, short form), hooks from promo-video, the creator brief with campaign-plan and business-documents in WordCraft, and once the clips are in `raw/`, the edit in FilmCraft on a 120 BPM grid, with a bed made in SoundCraft (music-for-video) or none when the creator adds licensed platform music themselves.

## Inputs

- `{{PRODUCT}}` — the outfit or set and its pieces, as the brand names them (required).
- `{{BRAND}}` — the brand (required).
- `{{CREATOR}}` — who films: name or handle, niche, usual style (required).
- `{{CREATOR_SIZE}}` — the size worn and the creator's height, in their own words (optional; shown only as they say it).
- `{{ACTIVITY}}` — what the outfit is for, which sets the moves (optional; default: from the product).
- `{{CTA}}`, `{{OFFER}}`, `{{URL}}` — the ending (`{{OFFER}}` and `{{URL}}` only from the material).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}` (whose ad-disclosure rules apply), `{{LANGUAGE}}` (default: the user's).
- `{{USAGE_RIGHTS}}`, `{{DEADLINE}}`, `{{UPLOAD_LINK}}`, `{{CONTACT}}` — from the user's words (MISSING otherwise).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of each piece, front and back, and the size chart (required).
  - `facts.md` — material, sizes, price, each with its source.
  - `raw/` — the creator's clips (only once filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, 5 hooks scored, hook lines A, B and C, the beat grid, the one sentence's talking point, every fact with its source.
2. `{{SLUG}}_creator-brief.docx` and `.pdf` — the creator brief (below).
3. `handoff.md` — sending the brief, rights and disclosure in writing, the clips into `raw/`, then this template again for the edit.

When the clips are in `raw/`:

4. `{{SLUG}}_ugc-fitcheck_15s_1080x1920.mp4` — the organic post, on hook A, ending on the smile.
5. `{{SLUG}}_ugc-fitcheck_ad_15s_hookA_1080x1920.mp4`, `_hookB_`, `_hookC_` — the ads, ending on `{{CTA}}`.
6. A poster PNG per cut; the selects table in `brief.md`; the FilmCraft project (and the SoundCraft session and WAV if you made the bed); `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without photos of the pieces, stop and list what is needed.
2. Score at least 5 hooks (promo-video), keep 3; set the moves from `{{ACTIVITY}}`.
3. Write the creator brief in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
4. If `raw/` is empty, the job ends here. Otherwise log the clips in a selects table.
5. Make the bed in SoundCraft on the grid below (music-for-video), or leave the music to the creator and cut to a click track at 120 BPM.
6. Edit in FilmCraft as the skill ugc-video describes (The native edit), every cut on a beat; the organic ending, then a sequence per hook into the same body with the ad ending.
7. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Beat grid

30 fps, 120 BPM: one beat = 0.5 s = 15 frames; 30 beats = 15.0 s = 450 frames.

| # | Beat | Beats | Seconds | Frames | What is seen |
|---|---|---|---|---|---|
| 1 | Hook | 3 | 0.0–1.5 | f0–44 | The face and the hook line, in everyday clothes; hook text from frame 1. |
| 2 | Reveal | 1 | 1.5–2.0 | f45–59 | A cut on the beat to the outfit worn, the same pose and framing. |
| 3 | Moves | 12 | 2.0–8.0 | f60–239 | Four shots of 3 beats: a turn, a squat or stretch, an arm raised, a step toward the camera. |
| 4 | Details | 8 | 8.0–12.0 | f240–359 | Three close-ups of 3, 3 and 2 beats: the material, a seam or waistband, the shoe or a fitting. |
| 5 | Facts | 4 | 12.0–14.0 | f360–419 | `{{CREATOR_SIZE}}` as text, as the creator says it, and their one sentence. |
| 6 | End | 2 | 14.0–15.0 | f420–449 | `{{CTA}}` in the ad; in the organic post, the creator's smile, no outro. |

3 + 1 + 12 + 8 + 4 + 2 = 30 beats; the frames add up to 450.

## Creator brief

One page in `{{LANGUAGE}}`, to the creator:

- The ask (15 s for `{{PLATFORM}}`, energetic, their style), `{{DEADLINE}}`, the disclosure the platform and `{{MARKET}}` require, `{{USAGE_RIGHTS}}`.
- The filming notes of the skill ugc-video (Path A), and for this format: a tripod at waist height that does not move between the before and the reveal; 60 fps for the details if their phone does it; a mirror is fine.
- The shot list: hook lines A, B and C in everyday clothes; standing still 1 s; the same framing, already dressed, still 1 s; each move separately, 3–4 s; close-ups of the material, the waistband or seams, the shoe, the logo of the set if it has one, 2 s each; one sentence: their size, their height, what they wear it for.
- Raw clips, no music or filters. `{{UPLOAD_LINK}}`, `{{CONTACT}}`.

## Craft rules

- The reveal lands exactly on a beat; nothing is taken off after it.
- Every cut on a beat; a punch-in on a beat for energy; captions only on the spoken lines (the hook and the sentence); piece names briefly on screen.
- A mirror is fine in real footage; no other brand's logo in frame.
- Size and height exactly as the creator says them; material and price only from `facts.md`.
- Text in a creator-style font (typography), inside the safe band of social-formats.

## Checks

- Each cut measured on the exported file: 15.0 s, 450 frames.
- Every cut's frame number on the timeline compared with the grid: on a multiple of 15.
- The reveal frame and the frame before it side by side: the same framing.
- Size, height and every fact compared with the creator's words and `facts.md`.
- Frame 0 a face with the hook text; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the disclosure the upload needs.
