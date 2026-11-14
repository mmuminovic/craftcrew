---
name: Roll-up banner (850×2000 mm)
category: Posters & print
description: Roll-up for a fair, conference, opening or point of sale, beside a table or at an entrance — logo above heads, message at eye level, QR low, nothing important in the cassette zone.
skills: graphic-design, typography, brand-kit
plan_first: false
---
Make a roll-up banner for {{BRAND}} for {{OCCASION}} (fair / conference / point of sale). It is seen from 2–5 m by someone walking past; it must say who we are and what we offer in 3 seconds, and give detail up close.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo.svg, brand.json, fonts/
- `photos/` real photos of the product/service/team
- `info.txt` what we offer in one sentence {{MESSAGE}}, 3 things we offer, {{URL}}, {{PHONE}}, stand number (if any)

Stand: {{WIDTH}}×{{HEIGHT}} mm; printer's spec: {{PRINTER_SPEC}} (how many mm go into the cassette at the bottom, how many under the top rail).

=== FORMAT ===

- Standard 850×2000 mm: the bottom ~100–150 mm goes into the cassette or sits behind the table (background only, no text); the top ~30 mm is under the rail.
- Work at 1:2 scale at 300 ppi or full size at 150 ppi.
- Side safe zone 30 mm.

=== ZONES BY HEIGHT (from the floor) ===

- 1700–1950 mm: logo, large (at least 60% of the width), visible above people's heads.
- 1200–1700 mm (eye level): the message {{MESSAGE}}, cap height 60–90 mm, max 2–3 lines.
- 700–1200 mm: image (product or scene) and/or 3 short items (letter height 30–40 mm).
- 300–700 mm: {{URL}} / QR 120×120 mm / stand number. Below 300 mm: background only (hidden by tables and legs).
- One strong background color, no small text and no paragraphs.

=== DELIVERY ===

1. Zone sketch at 1:10 as PNG — stop.
2. {{BRAND}}_rollup_850x2000.dcraft, _print.pdf (bleed per the printer, the cassette zone marked on a separate layer that is NOT printed), preview.
3. Mockup preview: the banner next to the silhouette of a 175 cm tall person (a preview-only layer).

=== CHECK ===

On the mockup the message must be at eye level; nothing important below 300 mm. Preview at 15 cm tall — logo and message legible. QR test from 1.5 m.

### AI generator prompt

*Vertical scene for the middle band (700–1200 mm):*

```text
Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the same silhouette and proportions, the same colors and finish, the same label and printing, and the same state (what is closed stays closed). Create only the surroundings, the light and the shadows around it.

Composition: a horizontal 4:3 frame that will be cropped into a tall banner; the product stands centered on a low pale ash-wood block, three-quarter view at the product's height, filling about 60% of the frame height. Behind, a seamless soft mint-green backdrop with a gentle gradient that continues evenly to every edge, so the image can blend into a solid mint banner background above and below.
Light: a large soft key from the upper left, 5500 K; a soft white fill from the right; a subtle rim from behind.
Shadow: a crisp contact shadow on the wood block, a soft shadow falling right.
Camera: 90 mm lens look, f/11, everything sharp.
Mood: fresh, friendly, approachable. Palette: soft mint, pale ash wood, the product's colors.

Professional commercial product photograph, editorial quality, crisp and true to life, natural response of every material to the light, photorealistic.

Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging; watermarks, signatures and stray logos; large flat areas of dead color. Also avoid bent, smudged or dissolving letters, words that are not on the reference, a mark repeated where there is one; vignetting or dark corners.
```

## Going further

- The scene's background has to melt into the banner color: that is why the prompt asks for an even background right to the edges.
- If you have two roll-ups side by side, design them as a pair (see prompt 19, series).
- The logo at the top is the most important element at a fair: people look for the stand by it.
