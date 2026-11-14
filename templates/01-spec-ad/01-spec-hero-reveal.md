---
name: Hero product reveal (15 s, one-take 2.5D)
category: Spec ad
description: A new physical product (cosmetics, gadget, drink, packaging) needs one premium launch spot; the camera travels through a layered 2.5D world and the product lands mid-spot.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Use the spec-ad skill (with music-for-video, typography and social-formats). Build a 15 s one-take spec ad in EffectCraft for {{PRODUCT}} by {{BRAND}}: one camera travelling through a 2.5D world, with the product revealed in the middle of the spot.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` {{PRODUCT}} cut out, PNG with a transparent background (front and 3/4 angle)
- `brand/` logo.svg (or PNG), fonts {{HEADLINE_FONT}} and {{BODY_FONT}} (.ttf/.otf)
- `proof.txt` the facts we are allowed to show, each with its source

Colors: {{PRIMARY_COLOR}}, {{ACCENT_COLOR}}, dark {{DARK_COLOR}}, light {{LIGHT_COLOR}}.
If there is no cut-out PNG of the product, stop and ask for one. Never stock imagery in place of my product.

=== BRIEF (in spot.md; mark anything you are guessing as ASSUMPTION) ===

Audience: {{AUDIENCE}}. One message: "{{KEY_MESSAGE}}" (no "and"). Tone: {{TONE_1}}, {{TONE_2}}, {{TONE_3}}. Avoid: {{AVOID}}.
Proof list: only what is in proof.txt. Do not invent numbers, ratings or quotes.

=== FORMAT ===

Master "{{CAMPAIGN}}_16x9": 1920x1080, 30 fps, exactly 450 frames (15.0 s), 180° shutter, 3D camera with depth of field.
Tempo 120 BPM = 15 frames per beat, 30 beats in total. Derive every frame number from the beats, never by eye.

=== STATIONS (beat grid) ===

1) HOOK, 4 beats, f0–59 (0.0–2.0 s): the camera is already moving on f0, slow 300 px push. Text "{{HOOK_WORD_1}}" on f0, "{{HOOK_WORD_2}}" on f15. Near: blurred particles in {{ACCENT_COLOR}}; far: large soft shapes.
   T1, lateral whip to the right, 2,400 px, f45–75, peak velocity around f60, 1.5° roll and back. Fragments of the product's packaging/material fly through the transition.
2) TENSION, 6 beats, f60–149 (2.0–5.0 s): "{{PROBLEM_IN_4_WORDS}}", 150 px drift. Near: fragments; far: a dark horizon.
   T2, push into depth, 3,600 px, f112–157, peak around f135. Near layers fade out before they reach the lens.
3) REVEAL ★, 10 beats, f150–299 (5.0–10.0 s): a dark space, {{PRODUCT}} lands on f165, a glow behind it, a light sweep across it f195–225. Title "{{PRODUCT_NAME}}" on f180. This is the hero shot (poster).
4) PROOF, 5 beats, f300–374 (10.0–12.5 s): closer to the product, three facts from the proof list, one per beat (f315, f330, f345): {{FACT_1}} / {{FACT_2}} / {{FACT_3}}.
5) END CARD, 5 beats, f375–449 (12.5–15.0 s): 300 px pull back, logo on f390, "{{CTA}}" and "{{URL}}" on f405; the camera comes to rest only on f449.

=== LOOK ===

Headlines in {{HEADLINE_FONT}} Bold ~96 px (16:9), tight letter spacing; body text in {{BODY_FONT}} ~40 px. One accent word per station in {{ACCENT_COLOR}}. Background is a 2D gradient ({{DARK_COLOR}} → a shade lighter), no motion blur on it. Grain and a gentle vignette on top. Every frame has a near, a mid and a far layer.

=== SOUND (SoundCraft, music-for-video skill) ===

Same tempo, 120 BPM, with a marker for every station at the same seconds. Style: {{MUSIC_STYLE}} (e.g. cinematic build). A hit on f0; a whoosh whose peak lands on the measured velocity peak of T1 and T2 (2 frames of deviation at most); a riser that ends exactly on f165; half a beat of silence before f165 (f158–164); impact and the full arrangement on f165; a tick for each fact; the last chord rings out to f449. Mix around −14 LUFS, true peak ≤ −1 dBTP.

=== DELIVERY (everything into this task's folder) ===

1. spot.md with the station table and the cue sheet. Show me that first and stop until I approve.
2. {{CAMPAIGN}}_spec-ad_15s_preview_960x540.mp4 (half resolution, no motion blur, rough mix)
3. After approval: {{CAMPAIGN}}_spec-ad_15s_1920x1080.mp4, _1080x1920.mp4, _1080x1080.mp4, _1080x1350.mp4 (each format composed on its own: in 9:16 the product sits in the upper third, text in the middle, nothing in the bottom band)
4. A poster PNG per format from the hero shot, the mix as WAV + stems, the saved EffectCraft project and SoundCraft session, review.md.

Check: measure the camera velocity frame by frame through every transition (no frame with velocity 0 before the end, the path never runs backwards). Save frames at every arrival, departure and transition peak and look at them side by side. Before handover, four passes: design, legibility at phone size, rhythm and motion, brand and claims. Finish with a table: format, length, file, poster, measured peaks and whoosh deviation, mix loudness.

## Going further

- Add a 3D model of the product (a GLB from the product-3d skill): a product turn in the reveal looks far more expensive than a flat PNG.
- Change only the camera path and you get a new spot: ask for "a different station order, reveal from above (tilt) instead of a push into depth".
- Ask for a 6 s bumper from the same world as well (see the 6 s bumper template), but as its own station table.
