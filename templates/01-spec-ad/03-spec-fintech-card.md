---
name: Fintech card reveal (15 s, one-take)
category: Spec ad
description: A bank, neobank or card with a new design or feature; the card is geometric, so it can be built from shapes when there is no photo, and the legal note stays readable on the end card.
skills: spec-ad, music-for-video, typography
plan_first: false
---
Use the spec-ad and music-for-video skills. Build a 15 s one-take spec ad in EffectCraft for the {{CARD_NAME}} card by {{BRAND}}.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `card/` card design, front and back (PNG or SVG, no real card number)
- `brand/` logo, fonts, brand.json if it exists
- `legal.txt` the legal note that must be on screen: "{{LEGAL_NOTE}}"

If there is no photo of the card: build the card from shapes (rounded rectangle 85.6:54, layers a few px thick, chip and embossing as shapes). Card number only as "•••• {{EXAMPLE_4_DIGITS}}".

=== FORMAT ===

1920x1080, 30 fps, 450 frames. Tempo 100 BPM = 18 frames per beat, 25 beats.

=== STATIONS ===

1) HOOK 4 beats, f0–71 (0–2.4 s): macro on the glowing edge of the card, the camera already gliding along the edge. "{{HOOK}}" (e.g. a question about money, 4–6 words).
2) TENSION 4 beats, f72–143 (2.4–4.8 s): planes of bills and paperwork float (near), a city in silhouettes far away. "{{USER_PAIN}}".
   T: push into depth, 3,500 px, f126–162, peak around f144, 2° roll.
3) REVEAL ★ 8 beats, f144–287 (4.8–9.6 s): the card turns (yaw −35° → 0°, f162–216), a light sweep across the embossing f216–252. "{{CARD_NAME}}" on f180.
4) PROOF 5 beats, f288–377 (9.6–12.6 s): three icons + short facts from the proof list on f288, f306, f324: {{FEATURE_1}}, {{FEATURE_2}}, {{FEATURE_3}}. No interest rates, fees or percentages unless they are in the proof list.
5) END CARD 4 beats, f378–449 (12.6–15.0 s): logo, "{{CTA}}", "{{URL}}", with the legal note below in {{BODY_FONT}} ≥ 24 px (16:9) and ≥ 30 px (9:16), visible for at least 2 s.

=== LOOK ===

Cool and precise: {{DARK_COLOR}} background, a metallic sheen as a gradient on a layer above the card, the accent {{ACCENT_COLOR}} only on one word and on the chip. The card's shadow and glow on separate layers 10–50 px behind it.

=== SOUND ===

Tempo 100 BPM, a minimal electronic bed, a metallic "click" on f0, quiet ticks on the facts, a whoosh on the push peak (±2 frames), a riser that stops on f162, impact on f162. One beat of silence before the impact (f144–161, atmosphere only).

=== DELIVERY ===

spot.md (with the proof list and the legal text) → stop. Preview 960x540 → stop. Finals in 4 formats ({{CAMPAIGN}}_spec-ad_15s_<w>x<h>.mp4), posters, mix, projects.

Check: the legal note is legible and inside the safe zone in every format; the card has no invented number and no third-party payment network logos unless they are in card/.

## Going further

- Send the real card design as SVG: the embossing and the chip stay sharp even at 4K.
- Variant: "the same world, but the hook is a result (e.g. a savings notification), not a question". The number only from the proof list.
- For a campaign, also ask for static formats of the same hero shot (social-formats skill).
