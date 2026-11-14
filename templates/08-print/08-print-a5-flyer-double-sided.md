---
name: Double-sided A5 flyer
category: Posters & print
description: Flyer handed out, left on the counter or slipped into a parcel — the front grabs attention with one message, the back carries reasons, prices, contact and a tracked QR. A5 with 3 mm bleed.
skills: ad-creative, graphic-design, typography, product-scenes
plan_first: false
---
Make a double-sided A5 flyer for {{BRAND}} — the front attracts and carries one message, the back gives everything people need to act.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo, brand.json, fonts/
- `photos/` real photos (product, premises, team) — preferred over generated ones
- `info.txt` offer {{OFFER}} (real), 3 reasons why (real), prices {{PRICE}}, address {{LOCATION}}, opening hours, {{PHONE}}, {{URL}}, social accounts, offer deadline {{DEADLINE}}

Brand colors: {{COLORS}}. Font: {{FONT}}.

=== FORMAT ===

A5 148×210 mm portrait, 3 mm bleed, 5 mm safe zone (text 8 mm from the trim), images at 300 ppi. CMYK PDF, 2 pages in one file. Paper: {{PAPER}} (e.g. 170 gsm matte coated) — ask the printer.

=== FRONT ===

- Key visual (photo or generated scene) ~60% of the page.
- Headline of 3–7 words: 36–48 pt, {{FONT}} Bold. Subheadline 14–16 pt.
- The offer, if there is one: prominent, 24–30 pt, with the deadline "until {{DEADLINE}}".
- Logo small.

=== BACK ===

- 3 reasons (icons in one style from VectorCraft, or no icons, never emoji), reason title 14 pt Bold + 1–2 lines at 10–11 pt.
- Price list/offer in a simple table (tabular figures), 10–12 pt.
- Contact block: address, opening hours, {{PHONE}}, {{URL}}; a 25×25 mm QR to {{URL}} with a UTM parameter (e.g. ?utm_source=flyer).
- Smallest text 8 pt (legal notes).

=== DELIVERY ===

1. prompts.md if a generated image is needed — stop.
2. {{BRAND}}_flyer_A5.dcraft, _flyer_A5_print.pdf (2 pages, bleed, crop marks), _front.png and _back.png for online.
3. preflight.md.

=== CHECK ===

Print it at home on A4 at 100% and hold it at arm's length — the headline reads immediately, 10 pt text without strain. Scan the QR from the printout. Every price, phone number and opening hour exactly as in info.txt.

### AI generator prompt

*Key art, example for a bakery:*

```text
Vertical 3:4 photograph for the front of a flyer.
Scene: a wooden bakery counter early in the morning; a large round loaf of crusty sourdough bread, freshly cut, with two thick slices leaning against it, on a floured linen cloth; a ceramic dish of butter and a small knife beside it; behind, softly out of focus, shelves of loaves and a warm-lit window with steam on the glass.
Composition: the bread on the lower half, slightly left of center; the upper third of the frame is the softly blurred warm wall and window glow, calm and bright enough to carry a dark headline.
Light: early morning window light from the right, 4500 K, raking across the crust so it reads crisp; a faint warm bounce from the counter; deep warm shadows on the left.
Camera: 50 mm lens look, f/2.8, the cut face of the bread sharp, the background soft.
Mood: warm, honest, freshly made. Palette: golden crust brown, flour white, oak, a little sage linen.
Professional food photograph, photorealistic, true-to-life texture.
Avoid: any text, letters, numbers, logos, signs, price tags or watermarks; plastic-looking crust; melted or doubled shapes; oversaturated colors; flat flash lighting; hands.
```

Note: generated bread is not your bread. For the menu and the price list, use real photos of your own products; a generated scene may only be atmosphere, or a stand-in until you shoot the real ones.

## Going further

- A flyer that goes home needs a reason to be kept: a coupon, a schedule, a price list.
- The UTM on the QR tells you how many people came specifically through the flyer.
- The front also works as a 1080×1350 Instagram post: have the agent make that too.
