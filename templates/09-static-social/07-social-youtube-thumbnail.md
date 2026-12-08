---
name: YouTube thumbnail (three test variants)
category: Static social ads
description: Three 1280×720 thumbnails for one video, each differing in one thing, with a real face or object and at most three words that open a question the title does not answer, plus notes on what each variant tests. Built in PhotoCraft and FigCraft from real photos or video frames.
skills: youtube-package, graphic-design, typography, ad-creative, social-formats
plan_first: false
---
Make three 1280×720 thumbnails for the video `{{VIDEO_TITLE}}` on the `{{BRAND}}` channel. The thumbnail and the title work together: the thumbnail does not repeat the title, it opens a question the video answers. Cut out the face or object in PhotoCraft and lay out the thumbnails in FigCraft. Use the skills youtube-package (the title and thumbnail rules), graphic-design, typography, ad-creative and social-formats.

## Inputs

- `{{VIDEO_TITLE}}` — the video's title (required).
- `{{BRAND}}` — the channel (required).
- `{{KEY_MESSAGE}}` — what the video really shows or answers (required: the thumbnail promises only that).
- `{{EXPRESSION}}` — the emotion the face shows, when there is a face (optional; default: from the photos).
- `{{LANGUAGE}}` — of the words (default: the language of the title).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}` — from `brand/` or `brand.json`; a strong, condensed headline font.
- `{{SLUG}}` — the short name every file starts with (default: from the video title).
- Material in `{{MATERIAL_FOLDER}}`:
  - `face/` — real photos of the host who agreed to be shown: sharp, well lit, a clear expression, looking toward the side where the text goes; several takes (one of `face/`, `frames/` or `product/` required).
  - `frames/` — frames exported from the video (optional).
  - `product/` — the real object from the video (optional).
  - `brand/` — the fonts and colors.

## Deliverables

1. `brief.md` — the filled brief and the question each variant opens.
2. `{{SLUG}}_youtube-thumbnail_a_1280x720.jpg`, `_b_1280x720.jpg`, `_c_1280x720.jpg`, each under 2 MB; the PhotoCraft cut-outs and the FigCraft file.
3. `thumb-notes.md` — what each variant tests (the one thing that differs) and why.
4. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. With no real face, frame or object, stop and list what is needed: never a generated face or a face of someone who did not agree.
2. Write 8–10 word options (at most three words each, none of them a word of the title) that open the question; pick the variable the three variants will differ in (the words, or the expression or object).
3. Cut out the face or object in PhotoCraft (select subject, refine the edge, a mask), save the PSD and a PNG.
4. Build variant a in FigCraft (layout below), then b and c from it, changing only the chosen variable.
5. Review against **Checks**, fix, export the JPGs, write `thumb-notes.md` and `review.md`.

## Layout

- 1280×720, margins 48 px.
- Face or object on one side, 40–50 % of the frame height; a face from chin to the top of the head, a thin light edge to separate it from the background.
- The other side: at most three words, 110–180 px, at most two lines, a heavy weight, high contrast (light on dark or the reverse).
- Background: one color, or a blurred frame from the video, with no detail competing with the face.
- Keep the bottom-right corner (about 200×80 px) empty: the duration badge covers it.
- At most one element in `{{ACCENT_COLOR}}` (an arrow, a ring around an object).

## Craft rules

- The thumbnail promises only what the video shows.
- The words never repeat the title; together they make one question.
- One focal point: the face or the object; one accent.
- The three variants differ in exactly one thing, so the test teaches something.
- No other person's face without their permission; no generated face that looks like a real person.

## Checks

- Exports at 320 px wide (next to the title, as in a feed) and at 168×94 px: face or object and the words still clear.
- A grayscale copy: the contrast holds without color.
- The bottom-right corner empty in all three.
- Each file under 2 MB (write the size) and exactly 1280×720.
- The three side by side: only the chosen variable differs; the missing-fonts check empty.
