---
name: Serum premium product hero, no people (15 s + 6 s)
category: AI commercial
description: Premium skincare or luxury cosmetics launch where the product sells itself; AI-generated macro and hero shots, real label composited, 15 s spot plus a 6 s bumper.
skills: ai-commercial, storyboard, video-prompts, music-for-video, product-photo
plan_first: false
---
Make an AI commercial (skill ai-commercial) for {{PRODUCT}} by {{BRAND}}: a clean product-hero spot, no people in frame, premium register. I generate the stills and clips in {{AI_TOOL}} (model {{MODEL}}, clips no longer than {{CLIP_LENGTH}} s) from your prompts; you plan, judge the takes, composite the label, edit, grade and do the sound.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `product/` front.jpg (label straight on), three-quarter.jpg, back.jpg, detail-pipeta.jpg (min. 3000 px on the long side)
- `packshot/` packshot.png (transparent or white background); if there is none, build it with the product-photo skill from the photos
- `brand/` logo.svg, brand.json (colors {{BRAND_COLORS}}, font {{FONT}})
- `facts.md` what it does, volume {{ML}} ml, verified claims (only these), CTA: "{{CTA}}"
- `reference/` one commercial I like (for rhythm and light only, do not copy)

If anything is missing, ask before the concept. No product photo, no commercial: never an invented stand-in bottle.

=== BRIEF ===

Audience: {{AUDIENCE}}. The one thing to remember: {{KEY_MESSAGE}}.
Angle: product as hero (+ one sensory shot). Register: premium: low key, deep shadows, near-monochrome with a single accent, slow deliberate moves.
No narration. Text only on the opening (4 words max) and on the end card.

=== LOOK BIBLE (verbatim in every still prompt) ===

Set: a single slab of dark graphite stone with a fine texture, soft haze in the background, nothing else on set.
Palette: graphite, the warm amber of the serum itself, accent {{ACCENT_COLOR}}.
Light: a large soft key at 45° from the left, a weak fill from the right, a rim from behind tracing the edge of the glass, backlight through the liquid so it glows; key warm (~3200 K), rim cooler (~5600 K).
Framing: medium telephoto, shallow depth of field, camera at product height or slightly below.
Grade: high contrast, muted saturation, fine grain.
Never: other brands, legible text, mirror reflections, glass or a polished surface under the product.

=== PRODUCT LOCK ===

Write it once in commercial.md and paste it unchanged into every prompt: material and finish per surface, real height {{HEIGHT_CM}} cm, 2–5 visual anchors from the photos (glass tint, dropper shape, cap rim). Words from the label NEVER go in a prompt. On screen, only the sides the photos show.

=== SHOT LIST 15 s (total = 15.0 s) ===

- 1) 0.0–1.5 macro: a drop gathers at the tip of the dropper and breaks away; backlight. Hook: the shot is moving from the first frame. Super: "{{HOOK_SUPER}}" (4 words max).
- 2) 1.5–3.5 top-down: the drop lands on the stone and slowly spreads (sensory).
- 3) 3.5–5.5 hero three-quarter: bottle turned 35°, slow 15° orbit.
- 4) 5.5–7.5 macro detail: slow slide across the glass and the cap rim.
- 5) 7.5–10.0 SIGNATURE SHOT: the bottle floats in the center of frame, tiny droplets hang motionless in the air around it, slow push-in.
- 6) 10.0–11.5 wide: the bottle small but clear on a stone plinth, haze, light from the left.
- 7) 11.5–13.0 REAL packshot in EffectCraft (push-in 100→106 % + light sweep), label legible.
- 8) 13.0–15.0 end card: the packshot keeps moving, logo + "{{CTA}}" (a verb), at least 2 s.

Rules: shot size changes on every cut; one action and one camera move per shot. Where the label reads (shots 3 and 6), composite it from the packshot in PhotoCraft; if it does not hold, reframe so it does not read.

=== BUMPER 6 s (a new cut, not a trimmed fifteen) ===

0.0–2.0 signature shot with the super · 2.0–4.0 macro drop · 4.0–6.0 packshot + logo + CTA.

=== SOUND ===

Music with the music-for-video skill: minimal ambient, 72 BPM, a hit at 0.0 s, peak on the packshot, ends on the end card (no fade running past the end). SFX: drop on stone, a quiet touch of glass, a whoosh on the light sweep. In motion prompts write "no music".

=== PHASES (stop after each one and wait for my approval) ===

concept (commercial.md + storyboard) → stills (contact sheet) → clips → preview (half resolution) → finals.

=== DELIVERY (this task's folder) ===

serum_commercial_15s_1080x1920.mp4, _1080x1350.mp4, _1920x1080.mp4 and serum_commercial_6s_ in the same three formats; each format framed on its own, nothing stretched. A poster PNG per cut, serum_shotNN.png + .psd, commercial.md, prompts.md (tool, model, prompt, chosen take and why), FilmCraft and EffectCraft projects. H.264, AAC, −14 LUFS.

=== CHECK ===

A frame from the middle of every shot, zoomed in: shape, proportions, color and anchors as in the photo; not a single generated letter; the same light and palette from the first shot to the last; the bottle never bends or melts anywhere; the seconds add up exactly. At the end, a table: cut, length, format, file; which shots were generated and where the label was composited; the AI label each platform requires.

### AI generator prompt

*Key frame, shot 5 (signature, suspended):*

```text
Image 1 = real product photo of {{PRODUCT}}: the exact reference for shape, proportions, glass tint, dropper and cap; show only the sides visible in Image 1. Product: {{PRODUCT_LOCK}}. Scene: {{LOOK_BIBLE}}.
The bottle floats weightless in the center of the frame, upright, turned 30° toward camera, a dozen small amber droplets suspended around it at different depths, soft haze behind. Large soft key light from 45° left, weak fill from the right, a thin cool rim tracing the glass edge from behind, light passing through the liquid so it glows. Medium telephoto framing, shallow depth of field, camera level with the bottle. High contrast, muted saturation, fine grain. Vertical 9:16.
The label area stays plain and unreadable (the real label is composited later). No text, letters, numbers or logos anywhere, no other brands, no mirror reflections.
```

*Motion, shot 5 (image to video from the corrected still, 2.5 s):*

```text
The bottle stays perfectly still and upright while the droplets around it drift slowly upward a few centimeters, each at its own pace. Camera: one slow, steady push-in from medium to medium close-up across the whole clip. The haze drifts gently from left to right behind. Calm, deliberate pace. Audio: no music, a faint low room tone. {{PRODUCT}} keeps its exact shape, size and glass tint in every frame. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Send a close-up photo of the dropper as well: macro shots 1 and 4 are where the product most often gets "invented".
- Ask for 3 takes of the signature shot and only 2 for the rest; the signature shot is what people remember.
- Build the bumper from the same stills, but as a new cut: a hook with no lead-in, straight into the signature shot.
