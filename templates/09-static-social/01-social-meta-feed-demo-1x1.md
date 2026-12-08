---
name: Meta / Instagram feed 1:1, product demo in action
category: Static social ads
description: A cold-audience feed ad that shows the product at the moment it does its job, in 1:1 and a recomposed 4:5, with the ad copy. It uses a real photo of the product in use; without one, it writes a scene prompt for your own AI image tool and delivers the layout ready for the take.
skills: ad-creative, product-scenes, graphic-design, social-formats
plan_first: false
generator: true
---
Make a 1080×1080 Meta/Instagram feed ad for `{{PRODUCT}}` by `{{BRAND}}` on the Demo layout from ad-creative (templates.md): the picture shows the product at the moment it does what people buy it for, and the headline adds what the picture cannot say. Build it in FigCraft (PhotoCraft for the photo), recompose it at 4:5, and write the ad copy. Use the skills ad-creative (quick mode), product-scenes, graphic-design and social-formats.

## Inputs

- `{{PRODUCT}}` — what is advertised, as it is called on the pack or in the store (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — the person the ad is for (optional; default: from the brand and the proof).
- `{{BENEFIT}}` — what the product does, in one sentence, as the result the buyer sees (optional; default: from the material).
- `{{CTA}}` — the Meta button label, chosen from the platform's list (optional; default: the one that fits the goal).
- `{{URL}}` — the landing page (from the material only).
- `{{LANGUAGE}}` — of the headline and the copy (default: the language of the user's words); `{{MARKET}}` — where it runs (optional).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — real photos of the product, ideally one of it in use at the moment of the result; for an app, `screenshots/` with the real screen at that moment (required: one or the other).
  - `proof/` — reviews, customer messages, comments, facts with their source (for language and claims).
  - `brand/` — the logo (SVG or PNG), `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the filled brief, the reading order and the layout measurements.
2. `proof.md` and `concepts.md` (strategy sentence, five headlines, the chosen one and why).
3. `{{SLUG}}_instagram-feed_1080x1080.png` and `{{SLUG}}_instagram-feed_1080x1350.png`; the FigCraft file.
4. `ad-copy.md` — primary text, headline, description and the button, each with its character count.
5. Only when the scene must be generated: `prompts.md`, `handoff.md`, and layout proofs `{{SLUG}}_instagram-feed_layout_1080x1080.png` and `_layout_1080x1350.png` with the real cut-out in the scene slot.
6. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. If there is neither a real photo of the product nor a real screenshot, stop here and list what is needed: never stand in stock or generated imagery for the product.
2. Write `proof.md` and `concepts.md` with ad-creative in quick mode: the strategy sentence, five headlines from three angles (pain, outcome, demonstration), and one chosen with the reason.
3. The picture. A real photo of the product in use: open it in PhotoCraft, crop to the action, correct exposure only. An app: the real screen, cropped so the UI text reads at phone size. Neither, only product shots: make the cut-out (product-scenes, step 3) and write the scene prompt (below) into `prompts.md`, and `handoff.md`.
4. Build the 1:1 frame in FigCraft (layout below), then the 4:5 as its own frame, recomposed.
5. Write `ad-copy.md` within the limits below.
6. Review against **Checks** (graphic-design › Look, fix, look again), fix, export the PNGs, write `review.md`. With a generated scene pending, export the layout proofs instead of the finals.

## Layout

- 1080×1080, margins 80 px.
- The action picture fills 60–70 % of the frame: the product in use, the moment of the result in the sharpest, brightest place.
- Headline 3–6 words at the top, 96–120 px, `{{HEADLINE_FONT}}` bold, left-aligned on the 80 px margin.
- At most one thin marker (an arrow or a ring) in `{{ACCENT_COLOR}}` on the moment that matters.
- Logo bottom left, about 108 px wide (10 % of the width). No CTA button in the image: Meta adds the button.
- 4:5 (1080×1350): the picture larger, the headline stays at the top, the logo at the bottom left; re-laid out, never stretched.

## Ad copy

- Primary text: the first 125 characters are a hook that works alone; at most 300 characters in total.
- Headline under the image: at most 40 characters. Description: at most 30.
- The button: `{{CTA}}`, from Meta's own list of button labels.

## Scene prompt

Only when there is no real photo of the product in use. Write it in `prompts.md` with product-scenes (Lifestyle mode, its fidelity and avoid blocks from craft.md › Fixed blocks); the real cut-out is Image 1.

- Generate at 4:5 so the square is a crop of the same take.
- The product at the moment of the result, about 45 % of the frame, three-quarter view at the angle of a real photo you have.
- A calm, evenly toned zone in the top 30 % for the headline.
- The setting is where the product is really used, from the brief; any hand is an adult's, fictional, with no face in frame.
- No text, logo or label drawn by the generator. 2–4 takes, named `demo_<n>.png`, into `assets/takes/` in the session's folder.

`handoff.md` says: which prompt, with which image attached, how many takes, where they go, whether the platform asks for an AI-generated label, and that compositing the real product into the chosen take and the final export are the next job.

## Craft rules

- The picture shows the result, not the product on a pedestal; the headline never describes the picture.
- One message, one main visual, one accent.
- The product in the finish is the real photo or cut-out, never the generator's stand-in.
- Headline words from the customers' language in `proof/` where it exists; claims only from `proof.md`.
- No other company's logo, product or packaging in the frame.

## Checks

- One-second test on a 375 px wide export: write down what you saw first, second and third; it must be action, headline, logo.
- The headline adds meaning to the picture (read them apart: neither says what the other says).
- Every character of the copy counted against its limit.
- The missing-fonts check is empty and a zoomed screenshot of the text shows the planned font.
- Every claim in the image and the copy found in `proof.md`.
- Both exports at their exact pixel size.
