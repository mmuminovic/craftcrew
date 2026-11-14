---
name: Coffee morning ritual, vertical steam climb (12 s)
category: Spec ad
description: Coffee, tea, bakery or café; a warm, short spot where the camera climbs vertically with the steam, planned first for 9:16.
skills: spec-ad, music-for-video, product-photo
plan_first: false
---
Use the spec-ad and music-for-video skills. Build a 12 s one-take spec ad for {{PRODUCT}} ({{BRAND}}, e.g. a coffee pack or a cup from the café {{VENUE}}). The twist: the camera does not move sideways but vertically, upward, following the steam from the cup.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` the pack cut out (PNG), the cup cut out
- `photos/` a real photo of the café/the beans (if there is one)
- `brand/` logo, fonts; colors {{COLORS}} (warm palette)

=== FORMAT ===

Master per the skill at 1920x1080, 30 fps, 360 frames (12.0 s), but 9:16 is the main format: plan the vertical path so it looks best in 1080x1920. Tempo 100 BPM = 18 f/beat, 20 beats.

=== STATIONS (bottom to top) ===

1) HOOK 4 beats, f0–71 (0–2.4 s): macro on falling beans (near, blurred), the cup in the middle, the camera starts climbing on f0. "{{HOOK}}" (e.g. "The first 5 minutes of the day.").
2) RITUAL 5 beats, f72–161 (2.4–5.4 s): the steam rises (layers of steam near and far), two words about the feeling: "{{FEELING}}".
   Transition: fast climb, 3,000 px, f144–180, peak ~f162, through the steam (near steam layers fade out before the lens).
3) PRODUCT ★ 6 beats, f162–269 (5.4–9.0 s): at the top of the steam the {{PRODUCT}} pack lands on f180, a warm glow behind it, "{{PRODUCT_NAME}}" f198, one fact from the proof list f234: {{FACT}} (origin, roastery, variety; only if true).
4) END CARD 5 beats, f270–359 (9.0–12.0 s): logo f288, "{{CTA}}" (e.g. an address or "Order at {{URL}}") f306, the camera stops on f359.

=== LOOK ===

Warm light from the left, a creamy background {{BACKGROUND_COLOR}}, grain heavier than usual (film look). Headline font {{FONT}} Medium, not Bold.

=== SOUND ===

music-for-video, lo-fi 100 BPM (soft piano/rhodes). The sound of coffee pouring and a cup clinking as SFX on f0 and f180 (take a free CC0 sound if needed and cite the source). The whoosh is soft (steam), peak on f162.

=== DELIVERY ===

spot.md → stop; preview 960x540 → stop; finals {{CAMPAIGN}}_spec-ad_12s_1080x1920.mp4 + 1920x1080 + 1080x1080 + 1080x1350, posters, mix, projects.

Check: in 9:16 the text sits in the safe band (x 180–900, y 250–1420), nothing in the bottom 500 px.

### AI generator prompt

*Key frame (reference: the real cup):*

```text
Key frame (reference: {{MATERIAL_FOLDER}}/product/cup.png as the cup): The exact cup from the reference on a dark walnut table, thick wisps of steam rising, warm window light from the left, dark warm background, cinematic, photorealistic. No text, no logos, no hands, nothing printed on the cup unless it is in the reference.
```

*Motion prompt (start frame = key frame):*

```text
Motion prompt (start frame = key frame): Steam rises slowly and curls upward, drifting slightly to the right. Locked-off camera. Calm pace, 4 seconds. The cup and table stay completely still. Avoid: the cup changing shape, liquid appearing or disappearing, flicker.
```

## Going further

- Film 5 s of steam above a real cup against a dark background on your phone: real steam beats generated steam.
- Knob: for a bakery, swap the steam for falling flour (the camera then travels downward).
- Ask for a Ramadan/winter variant: the same path, a warmer palette, a different fact.
