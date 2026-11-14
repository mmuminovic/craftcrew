---
name: Seasonal — holiday, season, gift
category: Product scenes
description: The occasion is what sells (Eid, New Year, March 8, summer, back to school, Black Friday); two seasonal shots where one element carries the occasion and the light matches the season.
skills: product-scenes, ad-creative, social-formats
plan_first: false
---
Using the product-scenes skill (mode: seasonal), create 2 seasonal shots of {{PRODUCT}} ({{BRAND}}) for the occasion: {{OCCASION}}. The occasion shows through ONE element that carries it ({{SEASONAL_ELEMENT}}, e.g. "a lantern and dates" for Ramadan, "a pine sprig and warm lights" for New Year, "cherries and strong midday sun" for summer), not through every motif at once.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product, front and three-quarter
- `brand/` logo, brand.json

Brand colors: {{COLORS}} — shift them toward the season (e.g. warmer and deeper for winter), don't take generic "holiday" colors.
Offer (if there is one, real): {{DISCOUNT}} until {{DEADLINE}}. If there is no offer, the shot is purely atmospheric.

=== SHOTS ===

S1 — the product sinking slightly into something soft ({{SOFT_SURFACE}}, e.g. a wool throw, tissue paper, sand), the seasonal element behind it, out of focus; the product is the brightest point.
S2 — the gift moment: the product next to the real packaging I offer ({{PACKAGING}}), or without packaging if I don't offer any. Seasonal props never look as if they come with the product.
The light must be that season's light (winter props under summer sun is the first mistake the agent checks for): {{SEASON_KELVIN}} (e.g. 2700 K warm for winter evenings, 5800 K for summer).

=== FORMAT ===

Shots framed loosely. Finals 1080×1350, 1080×1920 (zone x 180–900, y 250–1420), 1200×628 (link/Facebook).

=== TEXT (FigCraft, only if the offer is real) ===

A headline of 3–6 words about the occasion, below it {{DISCOUNT}} and "until {{DEADLINE}}", CTA {{CTA}}. No invented seals or badges.

=== DELIVERY ===

1. prompts.md — stop.
2. Two .psd masters with the real product.
3. {{PRODUCT}}_seasonal_<channel>_<w>x<h>_<nn>.png for all three formats, in a version without text and one with text.

=== CHECK ===

Is the occasion recognisable within 1 second at phone size? Is the product still the hero in the fuller frame? Does the light match the season? Props without fake lettering (greeting cards, ribbons, boxes).

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*S1, Ramadan evening:*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Theme: a quiet Ramadan evening at home, carried by one element: a pierced brass lantern glowing softly in the background.
Composition: 4:5 vertical, camera slightly above the product's top, three-quarter view; the product rests on the lower right third, sinking a little into a folded deep teal wool throw on a low wooden table; behind it, out of focus on the left, the brass lantern throws small warm light patterns; a small ceramic dish of dates sits behind the product on the right, soft. The upper third is a dim, warm wall in deep teal shadow.
Light: the lantern's warm 2400 K glow from behind left as a practical source, and a soft key from the upper right, 3000 K, so the product is the brightest object; deep warm shadows elsewhere.
Shadow: a soft contact shadow where the product presses into the wool; a gentle shadow falling forward.
Camera: 70 mm lens look, f/2.8, the product sharp, the lantern rendered as soft glowing shapes.
Mood: calm, intimate, generous. Palette: deep teal, brass gold, warm wood, a little cream.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject; no calligraphy, script or letters on any object.
```

*S1, summer (same structure, a different season):*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Theme: a hot summer noon, carried by one element: a small heap of fresh dark cherries.
Composition: 4:5 vertical, camera at the product's height, three-quarter view; the product stands on the right third, its base slightly pressed into fine pale sand on a whitewashed stone ledge; the cherries lie behind it on the left, soft; the upper third is a bright, slightly overexposed whitewashed wall.
Light: hard midday sun from high on the left, 5800 K, crisp short shadows; a white bounce from the ledge fills the shadow side.
Shadow: a crisp contact shadow and a short, hard-edged cast shadow down and to the right.
Camera: 50 mm lens look, f/5.6, product sharp, cherries slightly soft.
Mood: heat, brightness, holiday ease. Palette: chalk white, sand, cherry red.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject.
```

## Going further

- For religious holidays: calligraphy and Quran verses never come from the generator. If you want them, supply the real file or the exact text and font, and have them checked by someone who reads Arabic.
- Make the shot 3–4 weeks before the occasion: that leaves time for other versions.
- Copy the same look into every shot of the campaign (see the seasonal campaign template `scene-seasonal-campaign`).
