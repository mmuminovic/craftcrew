---
name: Fashion collection, lateral pass through looks (15 s)
category: Spec ad
description: A new collection, lookbook or clothing/footwear drop; each look is a station and lateral whips carry the rhythm of a runway, with 9:16 and 4:5 as the main formats.
skills: spec-ad, music-for-video, product-photo
plan_first: false
---
Use the spec-ad and music-for-video skills. Build a 15 s one-take spec ad for the {{COLLECTION}} collection by {{BRAND}}. The camera moves laterally as if along a runway, from look to look; each look is a cut-out photo of a model (with permission) in its own small world of color.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `looks/` 4 photos of the looks, models cut out (PNG), same camera height and lighting; look_04 is the hero
- `fabric/` macro photos of the fabrics (texture for the near layers)
- `brand/` logo, fonts, collection colors {{COLLECTION_COLORS}}

Prices only if they are in prices.txt.

=== FORMAT ===

1920x1080, 30 fps, 450 frames. Tempo 120 BPM = 15 f/beat, 30 beats.

=== STATIONS ===

1) HOOK 4 beats, f0–59 (0–2.0 s): fabric across the whole frame slides away and reveals the first look. "{{COLLECTION_NAME}}".
2) LOOK 1 5 beats, f60–134 (2.0–4.5 s): near, the fabric texture; mid, the model; far, a color block in {{COLOR_1}}.
3) LOOK 2 5 beats, f135–209 (4.5–7.0 s): color block {{COLOR_2}}.
4) LOOK 3 5 beats, f210–284 (7.0–9.5 s): color block {{COLOR_3}}.
5) HERO LOOK ★ 6 beats, f285–374 (9.5–12.5 s): the camera slows, 300 px push, "{{HERO_LINE}}", the price if there is one.
6) END CARD 5 beats, f375–449 (12.5–15.0 s): logo, "{{CTA}}" (e.g. "New collection at {{STORE}} and on {{URL}}").

Transitions: whip to the right, 2,600 px, 2 beats (f45–75, f120–150, f195–225, f270–300), peak in the middle; the transition content is strips of fabric.

=== SOUND ===

music-for-video, pop groove 120 BPM, a camera shutter click (CC0) on every arrival at a look (f60, f135, f210, f285), a whoosh on every whip (measured), the full arrangement on the hero look.

=== DELIVERY ===

spot.md → stop. A contact sheet of the cut-out models (check hair and edges) → stop. Preview → stop. Finals in 4 formats (9:16: the model at full height in the middle, text above), posters from the hero look, mix, projects.

Check: the edges of the cut-out models are clean (hair, fingers), and the clothing colors are exactly as in the photos.

## Going further

- Shoot the looks against the same background with the same lighting: the cut-outs come out clean and the parallax is convincing.
- Knob: for footwear, replace the models with macro photos of the shoes and a push into depth on each.
- Sale variant: the same world, with an end card showing "{{DISCOUNT}}" and the date it is valid until.
