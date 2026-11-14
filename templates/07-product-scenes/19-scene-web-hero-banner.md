---
name: Web hero banner with a mobile version
category: Product scenes
description: A large header image for a website or landing page that works on desktop and on mobile; one wide scene with a calm text zone, recomposed for portrait, clean and mockup versions.
skills: product-scenes, graphic-design, typography
plan_first: false
---
Using the product-scenes skill (mode: hero), create a web hero for {{BRAND}} with the product {{PRODUCT}}, for {{URL}}. One shot must work in a wide desktop format and in an upright mobile one without losing the product.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` the real product, three-quarter
- `brand/` logo, brand.json, fonts

Header text (from me): headline {{HEADLINE}} (max 8 words), subheadline {{SUBHEADLINE}} (max 15 words), button {{CTA}}.

=== COMPOSITION ===

- Desktop 2560×1000: the product on the right third (the product's center at x ~1800), the left 50% is the text zone — calm, a continuation of the scene in the tone {{ZONE_TONE}}.
- Mobile 1080×1350: the product in the lower half, the text in the upper half; the same scene extended up and down (content-aware fill/outpainting), the product composited again, not scaled down from desktop.
- Generate the master in 21:9 or 2:1 at maximum resolution, and extend the canvas separately for the mobile version.

=== LOOK ===

{{LOOK}} (e.g. "a bright morning terrace, white stone, leaf shadows, 5600 K"). Contrast of the text zone: the headline must reach at least 4.5:1 against the background without a scrim, if possible.

=== TEXT (FigCraft, for preview only; on the web the text goes in as HTML) ===

Make a version with text (for preview and for social media) and a CLEAN version without text (for the web, where the text is set on the page). Desktop headline 72–88 px, subheadline 28–32 px, button 20–24 px.

=== DELIVERY ===

1. prompts.md — stop.
2. {{PRODUCT}}_webhero_master.psd. 3. {{PRODUCT}}_webhero_desktop_2560x1000.jpg (clean) and _mockup.png (with text), _1440x560.jpg, _mobile_1080x1350.jpg (clean) and _mockup.png.
4. JPEG under 400 KB at 2560 width (LightCraft, quality ~80), sRGB.

=== CHECK ===

Set the text on the mockup and look at it at 1440 and at 375 px wide. The product must not sit behind the text at any breakpoint. The real product next to the original photo: the same.

### AI generator prompt

Run these in your image tool with the real product photo attached as Image 1, 2–4 takes per shot, saved to `{{MATERIAL_FOLDER}}/takes/` under the shot name (`F1_a.png`, `F1_b.png`…). The agent adapts them to your product in prompts.md; the first paragraph and the last two (fidelity, quality, avoid) are fixed: do not change them.

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: a wide 2:1 horizontal frame, camera at the product's height, three-quarter view; the product stands on a low white limestone ledge on the right third, filling about 50% of the frame height. The left half of the frame continues the same ledge and a sunlit pale limestone wall behind it, with soft, out-of-focus leaf shadows moving across the wall — calm, bright and even in tone, carrying a headline later. The ledge and wall continue naturally beyond every edge of the frame.
Light: morning sun from the upper left, 5600 K, partly filtered through unseen leaves so the wall carries soft dappled shadows; the product sits in a clear patch of direct light and is the brightest, sharpest object; a soft bounce from the limestone fills the shadow side.
Shadow: a crisp contact shadow and a cast shadow falling right, with a soft leaf pattern across it.
Camera: 70 mm lens look, f/5.6, the product sharp, the wall and leaf shadows soft.
Mood: fresh, open, unhurried. Palette: limestone white, warm sand, soft leaf-green shadow, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one. Also avoid rooms tidier than anyone lives in, staging that looks arranged, a background that looks pasted behind the subject.
```

## Going further

- Give the agent the actual page layout (a screenshot) so the text zone matches where the site places the headline.
- The clean version without text is the one that goes on the web: text on the page reads better and can be translated.
- Recomposed, the same shot becomes a Facebook cover (1640×624) and a LinkedIn banner (1128×191).
