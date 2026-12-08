---
name: Founder video reply to a real customer comment (25 s)
category: UGC video
description: The founder or an employee answers a real, public customer comment on camera, the original comment shown as a card over the video, with real footage of the business as cutaways; for local businesses and online shops. The first message writes the hooks and a shooting guide (.docx and .pdf). Once the footage is in raw/, it builds the card and edits it in FilmCraft into two 25 s versions.
skills: ugc-video, promo-video, business-documents, broll-cutaways, graphic-design, social-formats, typography
plan_first: false
generator: false
---
Make a 25 s UGC reply in which `{{FOUNDER}}` of `{{BRAND}}` answers a real customer comment, shown unchanged as a card over the video the way the platforms' comment replies look, with real footage of the business as cutaways. Use the skill ugc-video (path: real creator, mode: review as a reply), the hook chosen with promo-video, the shooting guide with business-documents in WordCraft, the comment card with graphic-design, and once the footage is in `raw/`, the edit in FilmCraft with the cutaways laid by broll-cutaways.

## Inputs

- `{{BRAND}}` — the business (required).
- `{{FOUNDER}}` — who answers: the founder or an employee, with their role (required).
- `{{COMMENT}}` — the real comment, as a screenshot of the original in `comment/` (required; never written, shortened or polished by you).
- `{{CONSENT}}` — whether the comment's author agreed to be shown, and when (required; without consent, their name and picture are blurred, and the text is used only if it was posted publicly and does not identify them).
- `{{PRODUCT}}` — what the comment is about (optional; default: from the comment).
- `{{CTA}}` — the ending (default: from `facts.md`).
- `{{PLATFORM}}` (default: Instagram Reels and TikTok), `{{MARKET}}`, `{{LANGUAGE}}` (default: the comment's language).
- `{{DEADLINE}}`, `{{UPLOAD_LINK}}` — for the founder (MISSING when not given).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`:
  - `comment/` — the screenshot of the original comment, with where and when it was posted (required).
  - `brand/` — the logo, `brand.json` or the fonts and colors.
  - `facts.md` — the address, opening hours, web address, and any fact the answer states, each with its source.
  - `raw/` — the founder's answer and `raw/broll/` the real footage of the business (only once filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, the comment's source, date and consent, 5 hooks scored, hook lines A and B, the structure with seconds.
2. `{{SLUG}}_shooting-guide.docx` and `.pdf` — the guide (below).
3. `handoff.md` — asking the author for consent and recording it with its date, the shoot, the footage into `raw/`, then this template again for the edit.

When the footage is in `raw/`:

4. `{{SLUG}}_ugc-reply_25s_hookA_1080x1920.mp4` and `_hookB_`; a poster PNG of each.
5. `{{SLUG}}_comment-card.png` — the card as placed; the FilmCraft project; `review.md` with the checks below.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. Without the screenshot of `{{COMMENT}}`, stop and list what is needed: a comment is never invented or reconstructed from memory.
2. Score at least 5 hooks (promo-video) that point at the comment, keep 2.
3. Write the guide in WordCraft (business-documents), export `.docx` and `.pdf`; write `handoff.md`.
4. If `raw/` is empty, the job ends here. Otherwise build the comment card (graphic-design): the original text letter for letter, the author's name and picture blurred unless `{{CONSENT}}` says yes.
5. Edit in FilmCraft as the skill ugc-video describes (The native edit): the card over the founder's video (below), the cutaways by broll-cutaways, a sequence per hook.
6. Export frames at 0, 1, 2 and 3 s, review against **Checks**, fix, export, write `review.md`.

## Structure

25.0 s:

| # | Part | Seconds | What is seen and heard |
|---|---|---|---|
| 1 | Hook | 0.0–3.0 | The founder full frame, pointing up at the card; the hook line. |
| 2 | The comment | 3.0–8.0 | The founder reads the comment aloud; the quoted part highlighted on the card. |
| 3 | Answer | 8.0–19.0 | Their answer, in their words; two or three real cutaways of 1.5–2 s on what they name. |
| 4 | Last line | 19.0–23.0 | Their last sentence on their face; the card gone. |
| 5 | End | 23.0–25.0 | Address, hours or web address as text from `facts.md`, `{{CTA}}`. |

25.0 s (3.0 + 5.0 + 11.0 + 4.0 + 2.0).

## Layout

- The founder's own video full frame, framed from the waist up with room above the head; the card in that space, above the face, never covering it, inside the safe band of social-formats.
- No keying and no backdrop: the background is the founder's real place. Put the founder over the screenshot only if `app_commands` shows that the installed FilmCraft or EffectCraft has a keyer and the footage was filmed against a plain backdrop; otherwise the card layout above.
- No generated or stock imagery anywhere in the video.

## Shooting guide

One page in `{{LANGUAGE}}`, to the founder:

- What the comment says (from the screenshot), and what it is about (`{{PRODUCT}}`); answer honestly, as if the customer were in front of them.
- The filming notes of the skill ugc-video (Path A), and for this format: the phone at eye level in the real place, light from the front, waist up with room above the head.
- The shot list: hook lines A and B, pointing up and to one side (where the card will be); the comment read aloud; the answer, freely, 30–60 s; a last line that invites people to come by or visit.
- The cutaways, 5 s each, of what the answer is likely to name. `{{UPLOAD_LINK}}`, `{{DEADLINE}}`.

## Craft rules

- The comment is real, publicly posted, unchanged: never invented, shortened so it changes meaning, or polished; a negative comment answered honestly is welcome.
- The author's identity protected as `{{CONSENT}}` allows.
- Every cutaway is real footage of the business; facts in the answer and the ending only from `facts.md`.
- Captions on every spoken word (typography); no music, or very quiet.
- An employee is named as one; a paid partner is disclosed as the platform and `{{MARKET}}` require.

## Checks

- Each cut measured on the exported file: 25.0 s.
- The card's text compared letter for letter with the screenshot.
- The author's name and picture blurred unless consent is recorded in `brief.md`.
- Every cutaway's source in `raw/broll/`; no generated frame anywhere.
- Frames at 0, 1, 2 and 3 s: the founder's face and the card on frame 0, the card clear of the face; captions against the transcript; text legible at 360 px wide; loudness normalized to −14 LUFS at export.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, the comment's source and consent.
