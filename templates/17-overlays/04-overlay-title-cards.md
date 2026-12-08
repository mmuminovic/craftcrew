---
name: Title cards for a video (opening title, chapter cards, end card)
category: Overlays & titles
description: The title graphics of one video or a series as one family: an opening title, a card per chapter and an end card, designed from the brand and animated in EffectCraft, each on screen for its reading time, delivered both with an alpha channel to lay over footage and on the brand's ground as full-frame clips.
skills: motion-direction, typography, brand-kit, lower-thirds
plan_first: false
---
Make the title cards for `{{SHOW}}`: the opening title, a card for each entry of `{{CHAPTERS}}` and an end card, as one family, in EffectCraft. Use motion-direction for how they move and the reading times, typography for the type, brand-kit for the brand's values and the lower-thirds skill for the rules of a graphic that lies over footage (its own backing, title-safe, empty edge frames, alpha).

## Inputs

- `{{SHOW}}` — the video or series (required).
- `{{TITLE_TEXT}}` — the opening title's words, exactly as written (required).
- `{{CHAPTERS}}` — the chapter titles in order, exactly as written (optional; without them no chapter cards).
- `{{CTA}}`, `{{URL}}` — the end card's line and address (optional; MISSING when not given: the end card then carries the logo alone).
- `{{PLATFORM}}` — the size and frame rate (default: 1920 × 1080 at 30 fps; a vertical version when asked).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{LANGUAGE}}` — of the text (default: as written).
- `{{HEADLINE_FONT}}`, `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the show's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (logo as a vector file, fonts, colors, `brand.json`), `frames/` (stills from the footage the cards go over, optional).

## Deliverables

1. `titles.md` — every card: its text, its words, its reading time, its length; the family's font, sizes, place and motion.
2. `{{SLUG}}_title_<width>x<height>.mov`, `{{SLUG}}_chapter-<nn>_<width>x<height>.mov` and `{{SLUG}}_end-card_<width>x<height>.mov`, ProRes 4444 with alpha.
3. The same cards on the brand's ground as `.mp4`, for use as full-frame clips.
4. A hold still of every card over a dark and a bright picture; the saved EffectCraft project; `review.md`.

## Work plan

1. Write `titles.md` from the given text, letter for letter, with each card's reading time (words ÷ 3 + 0.5 s, at least 1.5 s).
2. Design the family as stills with the longest title and the longest chapter title: one layout idea, one accent.
3. Animate the opening title; derive the chapter card and the end card from it with the same way in and out.
4. Duplicate the chapter card per chapter and set its text; export a hold still of each.
5. Render each card with alpha and on the brand's ground.
6. Review against **Checks**, fix, write `review.md`.

## Craft rules

- One family: the same fonts, the same accent, the same way in and out; the chapter card is a quieter relative of the title, not a new design.
- Every card is still while it is read and stays for at least its reading time; the way out is shorter than the way in.
- A card that lies over footage has its own backing and is empty on its first and last frame.
- The opening title comes after the video's first seconds, not before them; a chapter card lasts 1.5–3 s; the end card's frozen picture at most 2.5 s unless it is an end screen.
- At most two type sizes per card; nothing smaller than the smallest size for the format.
- The longest text decides the layout; nothing is shrunk for one card.

## Checks

- Every card's text read against the given text, letter for letter.
- Each card's hold measured against its reading time in `titles.md`.
- The first and last frame of every alpha clip: completely transparent; every pixel of the card at least 5 % in from the edges.
- The hold still over a dark and a bright picture: every word reads.
- The cards side by side on one sheet: the same place, sizes and accent.
- Each file's size, frame rate and length measured; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
