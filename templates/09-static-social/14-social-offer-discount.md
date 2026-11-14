---
name: Offer / discount ad (big number and native note)
category: Static social ads
description: A real, time-limited offer (seasonal sale, Black Friday, launch price, free shipping); two directions, a big-number offer and a native hand-written note, with clear terms.
skills: ad-creative, graphic-design, typography, product-scenes
plan_first: false
---
Make an offer ad for {{BRAND}}: {{DISCOUNT}} on {{OFFER_ITEMS}} from {{START_DATE}} to {{DEADLINE}}. The offer is real, the terms are clear and the prices are exact. Show a struck-through price {{OLD_PRICE}} only if the product was actually sold at that price before the sale.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `offer.txt` the discount, what it applies to, exclusions, deadline, discount code {{PROMO_CODE}} (if any), new price {{PRICE}}
- `product/` the real product(s) on sale
- `brand/` logo, brand.json, fonts/

=== TWO DIRECTIONS (make both) ===

A — Big offer: the discount at 300–400 px in Black weight on a solid accent color, below it "on {{OFFER_ITEMS}}" at 56–64 px, "until {{DEADLINE}}" at 44 px, the real product (cut-out) bottom right, logo.
B — Note: an unpolished "note" (in a handwriting-style font I own, or plain text on a paper backing) over a real photo of the product: "{{DISCOUNT}} until {{DEADLINE}}. {{PROMO_CODE}}" — it looks native, as if written by a person.

=== LAYOUT ===

- 4:5 master, 9:16 with all text within y 250–1420, 1:1.
- Terms (exclusions) at 28–32 px, visible, not hidden in fine print.
- CTA: "{{CTA}}" (e.g. "Grab it by Sunday"), 44–48 px, button in the accent color.

=== AD COPY ===

Primary text: the offer and the deadline in the first sentence, the code (if there is one), the terms briefly. Headline 40 characters max ("{{DISCOUNT}} until {{DEADLINE}}"). Description 30 max.

=== DELIVERY ===

{{CAMPAIGN}}_offer-A_1080x1350.png, _offer-B_1080x1350.png, _1080x1920, _1080x1080 for both, ad-copy.md; plus a "Last day" version (prepared now, exported only on the actual last day).

=== CHECK ===

Compare every number, date and code with offer.txt. Use "Up to X%" if the discount does not apply to everything. The offer in the ad = the offer on the landing page {{URL}}.

### AI generator prompt

*Direction B, backing for the "note":*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: 4:5 vertical, camera directly overhead; the product lies on the lower right of a worn wooden workbench; in the upper left, a single blank square sticky note in pale yellow lies flat on the wood, slightly rotated, completely empty, with a faint curl at one corner; a plain pencil beside it.
Light: soft daylight from the upper left, 5200 K, short soft shadows to the lower right; the sticky note evenly lit.
Shadow: contact shadows under the product, the note's curled corner and the pencil.
Camera: 35 mm lens look, f/8, everything sharp.
Mood: casual, personal, honest. Palette: warm wood, pale yellow, graphite, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; any writing or marks on the sticky note.
```

The note's text is set afterwards in FigCraft, never generated in the image.

## Going further

- An offer only works in a short window: for an always-on ad, use a benefit or proof, not a discount.
- Direction B (the unpolished note) often beats the polished A during a sale period: test them against each other.
- Prepare the "Last day" version in advance, but export it only if it really is the last day.
