---
name: Problem / solution ad
category: Static social ads
description: Warm or problem-aware audience — tension at the top in the customer's own words, relief below with the real product and one sentence; 4:5 and 9:16.
skills: ad-creative, graphic-design, product-scenes
plan_first: false
---
Make an ad using the Problem / solution template for {{PRODUCT}} ({{BRAND}}). The problem is written in the customer's words (from proof/); the solution is the product and one sentence.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `proof/` messages, reviews, comments in which customers describe the problem (verbatim)
- `product/` or `screenshots/` the real product / screen
- `brand/` logo, brand.json, fonts/

Problem (working version): {{PROBLEM}}. Solution in one sentence: {{SOLUTION}}.

=== LAYOUT 1080×1350 ===

- Top 40% (0–540 px): the problem. Muted background (a darker shade of the brand color or a warm grey), text at 72–96 px, as a sentence the customer would say; in quotation marks if it is a verbatim quote from a message (with permission), without them if it is a dramatization.
- Bottom 60%: the solution. Background in the brand color, the product (real cut-out or screen) large, the solution sentence at 56–72 px, logo.
- A clear border between the zones (a straight line or a change of color), no gradient.
- 9:16: the same logic, problem in y 250–750, solution in y 750–1420.

=== AD COPY ===

Primary text: open with a picture of the problem (a concrete moment, time, place), then the solution, then the CTA. A 125-character hook. Headline max 40.
No "Tired of…?" and no "Say goodbye to…".

=== DELIVERY ===

concepts.md (3 phrasings of the problem from proof/), {{CAMPAIGN}}_problem-solution_1080x1350.png, _1080x1920.png, ad-copy.md.

=== CHECK ===

Would the customer say that problem sentence in those exact words? If not, take a real one from proof/. Problem and solution read in order within 2 seconds on a phone.

### AI generator prompt

Optional: the moment of the problem, without faces (top zone). Run it in your image tool (e.g. ArtCraft); the generator never draws text, a logo or a label.

*Problem moment, top band:*

```text
Horizontal 2:1 photograph for the top band of an ad.
Scene: a tangle of charging cables, a dead phone face down and a cold half-finished coffee on a kitchen table at night; one small ceiling light; no people.
Composition: the objects in the center, spread horizontally; the frame darker toward the edges.
Light: one dim overhead 2900 K bulb, slightly harsh; deep shadows around; a cool 6500 K glow from an unseen window on the right.
Camera: 35 mm lens look, f/4, the cables sharp.
Mood: small, familiar frustration. Palette: muted, desaturated warm grey and cold blue.
Photorealistic, natural grain.
Avoid: any text, letters, numbers, logos, screens with interface, or watermarks; people or hands; brand marks on objects; melted or doubled shapes.
```

## Going further

- The best problem is a concrete moment ("Sunday evening, and the deadline is tomorrow"), not an abstract pain.
- If the problem makes the image depressing, keep it in the text and give the image to the solution only.
- Test 2 phrasings of the problem in `ad-variants` (headline as the variable).
