---
name: Meme-style ad (original, no borrowed memes)
category: Static social ads
description: An original meme-style ad about a situation the audience knows, built from the brand's own photos in one of three formats, with three text versions, in 4:5 and 1:1 with the copy. With no suitable photo, it writes a scene prompt for your own AI image tool and delivers the layout ready for the take.
skills: ad-creative, graphic-design, typography
plan_first: false
generator: true
---
Make a meme-style ad for `{{PRODUCT}}` by `{{BRAND}}` about `{{SITUATION}}`, a moment the audience recognizes. The humor comes from the customer's real problem, never from someone else's meme. Set it in FigCraft from the brand's own photos, or from a generated scene with no recognizable people. Use the skills ad-creative, graphic-design and typography.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — the brand (required).
- `{{SITUATION}}` — the familiar moment the joke is about (required).
- `{{AUDIENCE}}` (optional); `{{CTA}}` (optional; default: from the goal).
- `{{LANGUAGE}}` — the joke is written in it, not translated (default: the language of the user's words); `{{MARKET}}` (optional).
- `{{BODY_FONT}}` — a plain sans (from `brand/` or installed in the apps).
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `photos/` — the brand's own photos for the meme: the team, the product, the situation, a pet of the team (optional).
  - `proof/` — comments and messages where customers describe the situation (optional; the best lines come from there).
  - `product/` — the real product; `brand/` — a small logo, the fonts.

## Deliverables

1. `brief.md` and `concepts.md` (the format, three text versions, the chosen one and why).
2. `{{SLUG}}_meme_1080x1350.png` and `{{SLUG}}_meme_1080x1080.png`; the FigCraft file.
3. `ad-copy.md` — short, playful primary text with the CTA at the end, with character counts.
4. `handoff.md` — for the user: show the chosen version to two or three people from the audience before it runs; and, when the image must be generated, what to generate.
5. Only when the image must be generated: `prompts.md` and layout proofs `{{SLUG}}_meme_layout_1080x1350.png` and `_layout_1080x1080.png`.
6. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. Choose the format (below) and write three versions of the text in `concepts.md`; choose one.
3. The image: a photo from `photos/`, prepared in PhotoCraft; otherwise write the scene prompt (below) into `prompts.md`.
4. Build it in FigCraft at 4:5, then 1:1.
5. Write `ad-copy.md` and `handoff.md`. Review against **Checks**, fix, export (or the layout proofs), write `review.md`.

## Formats

- **a) Caption on top:** the line at 56–64 px, black on a white bar across the top (y 0–300 at 4:5), the image below.
- **b) Two panels:** expectation and reality, or before and after the product; two images stacked, the same camera and framing, each label at 44–52 px.
- **c) A short list:** one image and three short lines.

Deliberately plain: a white bar, a black sans, an unfiltered image. The logo small in a bottom corner, or left to the profile name. The product appears as the payoff: in the second panel or in the copy.

## Scene prompt

Only with no suitable photo. In `prompts.md`: the scene of `{{SITUATION}}` as an ordinary phone photo (flat indoor light, slight noise), in the format's aspect ratio, with nothing recognizable: no people's faces (an animal or objects carry the reaction), no brands, no readable text. 2–4 takes named `meme_<n>.png` into `assets/takes/` in the session's folder. `handoff.md` says which prompt, how many takes, where they go, whether the platform asks for an AI-generated label, and that placing the take and the final export are the next job.

## Craft rules

- No known meme template, no celebrity or real person's face, no third-party character or logo.
- The joke is never at the expense of the customer, a religion, a nation or a vulnerable group.
- The point lands in two seconds; if it needs explaining, cut it.
- Generated scenes show no real or recognizable person.

## Checks

- No third-party photo, character, logo or face in the image (a zoomed screenshot).
- A 375 px wide export: the line reads and the point lands at a glance.
- Panels in format b share the camera and framing (overlay at 50 % opacity).
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
