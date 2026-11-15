---
name: LinkedIn document carousel (PDF) with real value
category: Static social ads
description: A LinkedIn document post of 8–10 slides at 1080×1350, exported as one PDF and numbered PNGs, that is useful without the product, posted from a real person's profile, with the product as one slide near the end and the post text. Built in FigCraft.
skills: carousel, ad-creative, graphic-design, typography
plan_first: false
---
Make a LinkedIn document carousel for `{{BRAND}}` on `{{TOPIC}}`, posted from the profile of `{{AUTHOR}}`: 8–10 slides at 1080×1350 that are useful even to someone who never buys, with `{{PRODUCT}}` as one slide near the end. Build it in FigCraft from one slide component and export one PDF. Use the skills carousel, ad-creative, graphic-design and typography.

## Inputs

- `{{BRAND}}` — the company (required).
- `{{TOPIC}}` — the promise of the document, with its count of items when it is a list (required).
- `{{AUTHOR}}` — the real person whose profile posts it, with name and role as they want them shown (required).
- `{{PRODUCT}}` — what the brand offers, for its one slide (optional).
- `{{STRUCTURE}}` — the carousel skill's structure: Value stack for a list of tips or tools, Problem and proof for a result and the system behind it (optional; default: chosen from the content).
- `{{CTA}}` (optional; default: follow the author); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{TONE}}` (optional; default: expert and concrete).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `content.txt` — the items or steps from real experience, numbers with their source (required).
  - `author/` — a real photo of the author, used with their consent (required).
  - `screenshots/` — real screens, when a tool or the product is shown.
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md`, `proof.md` and `carousel.md` (the slide-1 hooks scored, the slide list with text).
2. `{{SLUG}}_linkedin-document.pdf` — every slide in order.
3. `{{SLUG}}_linkedin-carousel_01_1080x1350.png` to the last slide; the FigCraft file with the component.
4. `post.md` — the post text above the document and the document's title, with character counts.
5. `handoff.md` — for the author: read and approve the slides and the post before it is posted from their profile.
6. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No real content or no real photo of the author: stop and list what is needed.
2. Write `proof.md` (every number with its source) and `carousel.md` with the carousel skill: 3–5 slide-1 hooks scored, then every slide's text. Slide 1 promises a number only when the slides deliver exactly that number.
3. Build slide 1, the inside-slide component, every slide as an instance (slides below), and the summary slide.
4. Export the PNGs and the PDF (`file.exportFramesPdf`), write `post.md` and `handoff.md`.
5. Review against **Checks**, fix, export again, write `review.md`.

## Slides

1. **Title:** the promise, 110–140 px; the author's name and photo small at the bottom; an arrow as the swipe cue.
2. **Why it matters:** one real problem or sourced number.
3. **Items, 5 to 7 slides,** one component: the item number and title at 72–88 px, 2–3 sentences at 36–40 px, optionally a real screenshot or a small diagram. The product's slide is one of the last items, as useful as the others.
4. **Summary:** every item as a short list, the CTA and the logo.

1 + 1 + 5 to 7 + 1 = 8 to 10 slides. On every inside slide the same grid, the same place for the title, the slide number and the logo. Margins 80 px; nothing under 32 px.

## Post text

- The post above the document works as a standalone post: the hook in the first 210 characters, then context and a question for the comments; 3–5 hashtags at the end.
- A short document title that states the promise.
- Written in the author's voice.

## Craft rules

- Useful without the product: an item that only sells is cut.
- Every number with its source; every example real.
- The author is a real person who agreed to post it; their photo is real.
- One idea per slide; the promised count delivered exactly.

## Checks

- The PDF opened and paged through: the order is right, no blank slide, the page count matches the slide list.
- Every number traced to `proof.md`.
- Every slide readable at 375 px wide; nothing under 32 px (the smallest text layer measured).
- The missing-fonts check empty and a zoomed page of the PDF shows the planned fonts.
- Character counts of the post within the limit.
