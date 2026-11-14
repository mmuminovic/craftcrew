---
name: Creative shot that breaks the category's look
category: Product scenes
description: A scroll-stopping shot (wrong scale, impossible place, transformation) for an ad, a launch or a poster, built on one true idea from what the product is made of or does.
skills: product-scenes, ad-creative, graphic-design
plan_first: false
---
Using the product-scenes skill (mode: creative), create one creative shot of {{PRODUCT}} ({{BRAND}}). Before the prompt, write in prompts.md (this does not go into the prompt):
- the idea in one sentence, derived from what the product is made of, how it works or what it does;
- how the category is usually shown (that is what we avoid);
- 3 candidate ideas and why you pick one. Stop so I can confirm the idea before the prompt.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product, front and three-quarter

What the product does or is made of (this is where the idea grows from): {{PRODUCT_ESSENCE}} (e.g. "it's as light as paper", "it keeps coffee hot for 12 hours — measured: {{MEASUREMENT_SOURCE}}")
Brand colors: {{COLORS}}.

=== SHOT RULES ===

- One impossible thing, described as a physical fact (e.g. "the product stands on the summit of a mountain of stacked paper, at the scale of a boulder"), never the word "surreal".
- The product recognisable and the most saturated element; props smaller, simpler, less saturated.
- 2–3 tones in the palette and clear contrast between them.
- The light is part of the idea: the color of every source, where the highlights fall, what stays dark. Anything that floats gets an offset shadow, no contact shadow.

=== FORMAT ===

A 4:5 master at maximum resolution with room to extend to 9:16. Finals 1080×1350, 1080×1920.

=== TEXT ===

The headline is set later (ad-creative + graphic-design). Headline and image must make the meaning together; the headline doesn't describe the image.

=== DELIVERY ===

1. prompts.md with the idea and 3 candidates — stop; then the prompt — stop.
2. A .psd master with the real product.
3. {{PRODUCT}}_creative_instagram-feed_1080x1350_01.png, …_instagram-story_1080x1920_01.png

=== CHECK ===

The competitor-logo test — if the shot would work with another product from the category, the idea is too generic. Does the idea land within 1 second on a phone? Is the product still clearly the real one (silhouette, label)?

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

*Example "as light as paper":*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Idea as a physical fact: the product rests on the very tip of a tall, delicate mountain made of folded and stacked plain white paper sheets, and the paper peak does not bend under it.
Composition: 4:5 vertical, camera low and slightly below the summit, looking up; the paper mountain rises from the bottom of the frame, its folded ridges in sharp crisp layers; the product sits at the summit on the upper third, at a scale where it looks like a boulder on a peak. Above and around it, a wide pale sky-blue backdrop.
Set: plain matte white paper with crisp creases; a seamless pale sky-blue background with a soft gradient to a slightly deeper blue at the top.
Light: hard morning sun from the right at 5600 K, raking across the paper folds so their ridges throw long clean shadows to the left; a cool bounce from the blue backdrop on the shadow sides; the product catches the warmest highlight.
Camera: 35 mm lens look, f/8, the summit and the product sharp, the base of the mountain slightly soft.
Mood: weightless, witty, precise. Palette: three tones only — paper white, pale sky blue, and the product's own color as the single saturated accent.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; printed words or patterns on the paper.
```

## Going further

- The idea must be true at the level of the metaphor: "as light as paper" only if the product really is lighter than the competition.
- The creative shot is great for a poster (Posters & print) and for video later: have the agent note the tool, model and settings of the good take.
- Test it against the hero shot with `ad-variants` (the visual as the only variable).
