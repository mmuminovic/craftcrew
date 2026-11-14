---
name: A/B variants of one ad (one change each)
category: Static social ads
description: You have a master ad (the control) and want to learn what moves results; four variants that each change exactly one thing, with falsifiable hypotheses and a test plan.
skills: ad-variants, ad-creative, graphic-design, social-formats, typography
plan_first: false
---
Using the ad-variants skill, make 4 variants of the ad from the master {{MASTER_FILE}} (variant a = the control). Each variant differs from a in EXACTLY ONE thing. Campaign: {{CAMPAIGN}}, platform {{PLATFORM}}, goal {{METRIC}} (e.g. CTR, cost per purchase).

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `master/` the control ad (.figcraft or .psd + PNG), its ad copy
- `product/` real photos (for the visual variant)
- `proof/` material for the new headline angle
- `brand/` brand.json, fonts/

=== VARIANTS (in order of importance) ===

b — HEADLINE / HOOK: a new REASON (a different angle from ad-creative: e.g. a = outcome, b = pain), not the same message in other words; length ±3 words.
c — VISUAL: a different image of the same product (e.g. a = product on a background, c = product in use with a hand); everything else identical.
d — CTA: a different wording ({{CTA_A}} vs {{CTA_D}}), not just a different color.
e — LAYOUT: text at the bottom instead of the top (or a number instead of the headline), same content.
The same for all: size, logo, fonts, colors, image quality, text length.

=== HYPOTHESES ===

For each: metric, comparison, direction — e.g. "b beats a on CTR among people who already have the problem". Not "it will resonate better".

=== BUILD ===

FigCraft: the master as a component, one instance per variant in its own frame, only the tested part changes. Every variant in all of the master's formats (recomposed).

=== DELIVERY ===

{{CAMPAIGN}}_{{PLATFORM}}-<placement>_<a|b|c|d|e>_<w>x<h>.png for all, variants.csv (variant, file, changes, value, hypothesis), side-by-side.png (a next to each variant), test plan: 3–5 ads in one ad set, budget per concept ~3–5× the target cost per purchase, decision only after ~1,000 impressions per variant.

=== CHECK ===

Side-by-side of each variant with a — only one thing differs (fonts checked: a fallback font would be a second difference). Every hypothesis has a metric, a comparison and a direction. variants.csv lists every file.

### AI generator prompt

*Variant c (visual), if a new scene is needed:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, matching the control ad's camera height and product size: the product on the lower right third, filling about 50% of the frame height; an adult hand enters from the right and holds it naturally at the moment of use, label side to camera. The upper 35% of the frame is the same calm, softly lit backdrop tone as the control ad, in the same position, so the headline sits exactly where it does in the control.
Background: a softly blurred real setting in the brand's background tone (a pale wall and the edge of a table).
Light: the same key direction as the control ad: large soft source from the upper left, 5500 K; soft fill from the right.
Shadow: soft shadows from the hand and product falling right.
Camera: 85 mm lens look, f/4, product and fingers sharp.
Mood: the same as the control ad, with a human moment added. Palette: the control ad's palette.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid warped faces or hands, wrong numbers of fingers, skin without pores, lifeless eyes, impossible poses. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one.
```

## Going further

- Test the headline/hook first: it is the variable that moves results the most.
- Test a new angle with a cheap static (template 2) before an expensive photo shoot or video.
- The winner becomes the new control: the next round tests the next variable.
