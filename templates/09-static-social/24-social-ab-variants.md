---
name: A/B variants of one ad (one change each)
category: Static social ads
description: Four test variants of an existing ad, each changing exactly one thing (headline, visual, CTA, layout), in every size of the master, with falsifiable hypotheses, variants.csv, side-by-side sheets and a test plan. Built in FigCraft from the master as a component.
skills: ad-variants, ad-creative, graphic-design, social-formats, typography
plan_first: false
---
Make four test variants of the master ad in `{{MATERIAL_FOLDER}}/master/` with the ad-variants skill: the master is variant a (the control), and each of b, c, d and e differs from it in exactly one thing. Platform `{{PLATFORM}}`, goal metric `{{METRIC}}`. Build them in FigCraft from the master as a component. Use the skills ad-variants, ad-creative, graphic-design, social-formats and typography.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{PRODUCT}}` — what the ad sells (required).
- `{{PLATFORM}}` — where the test runs, and its placements (required).
- `{{METRIC}}` — what decides the test: click-through rate, cost per purchase, cost per lead (required).
- `{{AUDIENCE}}` — who the test reaches (optional; default: from the master's brief).
- `{{LANGUAGE}}` — the master's language.
- `{{SLUG}}` — the short name every file starts with (default: the master's).
- Material in `{{MATERIAL_FOLDER}}`:
  - `master/` — the control ad as an editable file (FigCraft, or a layered PSD) with its PNG exports and its ad copy (required).
  - `product/` — other real photos of the product, for the visual variant.
  - `proof/` — material for a new headline angle (reviews, messages, sourced facts).
  - `brand/` — `brand.json` and the fonts.

## Deliverables

1. `brief.md` — the control described (angle, visual, CTA, layout, sizes), and the variable of each variant.
2. `{{SLUG}}_<platform>-<placement>_<a|b|c|d|e>_<w>x<h>.png` — every variant in every size of the master.
3. `variants.csv` — variant, file, what changes, the new value, the hypothesis.
4. `{{SLUG}}_side-by-side_<variant>.png` — a next to each variant, per size.
5. `test-plan.md` — how the test is set up and judged, from the ad-variants skill; the FigCraft file.
6. `review.md` — the checks with their results.

## Work plan

1. Read the master and the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No editable master: stop and list what is needed. No second real product photo: variant c is MISSING and the test runs with b, d and e.
2. Write the variants (below) and their hypotheses into `variants.csv`.
3. In FigCraft make the master a component; one instance per variant and size in its own frame, overriding only the tested part.
4. Export every variant, then the side-by-side sheets.
5. Write `test-plan.md`. Review against **Checks**, fix, export again, write `review.md`.

## Variants

In order of how much they usually move results:

- **b — headline or hook:** a new reason from another ad-creative angle (if a is an outcome, b might be a pain), not the same promise in other words; its length within three words of a's.
- **c — visual:** another real image of the same product (on a background against in use, for example); everything else identical.
- **d — CTA:** another wording, not just another color.
- **e — layout:** the text at the bottom instead of the top, or a number in place of the headline, with the same content.

Everything else is the same in all five: size, logo, fonts, colors, image quality, text length.

## Hypotheses

Each one names the metric, the comparison and the direction, so a result can prove it wrong: "b beats a on `{{METRIC}}` among people who already have the problem", never "it will resonate better".

## Craft rules

- One variable per variant; anything else that differs makes the result useless.
- A fallback font is a second difference: fix it before export.
- Every variant in every size of the master, each re-laid out as in social-formats.
- A new headline uses only claims from `proof/`; the copy outside the image stays a's unless the copy is the variable.

## Checks

- Each side-by-side sheet: only the tested part differs (overlay at 50 % opacity in FigCraft).
- The missing-fonts check empty for every variant.
- Every hypothesis has a metric, a comparison and a direction.
- `variants.csv` lists every exported file, and every file exists at its exact pixel size.
