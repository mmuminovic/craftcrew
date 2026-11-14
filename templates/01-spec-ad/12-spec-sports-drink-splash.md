---
name: Sports drink, fast and loud with splashes (15 s)
category: Spec ad
description: Energy or sports drinks, supplements, sports gear; more whips, a harder roll and the shortest hook, with 9:16 first.
skills: spec-ad, music-for-video
plan_first: false
---
Use the spec-ad and music-for-video skills. Build an aggressive 15 s one-take spec ad for {{PRODUCT}} ({{BRAND}}), flavour {{FLAVOR}}. Tone: fast, loud, sweat and ice.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` can/bottle cut out (PNG, front + 3/4)
- `elements/` cut-out splash elements, droplets, ice cubes, pieces of fruit ({{FLAVOR}}), generated from the prompt below or photographed
- `brand/` logo, fonts (a heavy display font), colors {{COLORS}}

=== FORMAT ===

1920x1080, 30 fps, 450 frames. Tempo 120 BPM = 15 f/beat, 30 beats.

=== STATIONS ===

1) HOOK 3 beats, f0–44 (0–1.5 s): water droplets fly toward the lens, one huge word: "{{WORD}}" (e.g. "Again."). Impact on f0.
2) EFFORT 5 beats, f45–119 (1.5–4.0 s): abstract speed lines, ice cubes far away, "{{EFFORT_LINE}}". Whip to the right f105–135 (2 beats), 3° roll.
3) CAN ★ 8 beats, f120–239 (4.0–8.0 s): the can flies in from the depth and stops on f135 (impact), ice and fruit around it, a light sweep across the condensation f165–195. "{{PRODUCT_NAME}}".
4) SPLASH 6 beats, f240–329 (8.0–11.0 s): a whip upward through the splash (f225–255, peak ~f240), splash elements at 3 depths, two facts from the proof list: {{FACT_1}} (f255), {{FACT_2}} (f285).
5) END CARD 8 beats, f330–449 (11.0–15.0 s): the can smaller, logo f345, "{{CTA}}" f375, the camera stops on f449.

=== CAMERA ===

Whips 140–160 px/f, roll up to 3° and back, motion blur with full streaks. Between the whips the camera keeps drifting (2 px/f), it never stops.

=== SOUND ===

music-for-video, energetic electronic 120 BPM, bass from the first frame. SFX: a can opening (CC0) on f135 instead of a classic impact, ice clinking on f165, a whoosh on both whips (measured, ±2 frames). A drop-out half a beat before f135.

=== DELIVERY ===

spot.md → stop. Preview → stop. Finals in 4 formats (9:16: the can in the upper half, words larger than in 16:9), posters from f135, mix, stems, projects.

Check: no generated droplet or piece of fruit has an odd shape or fake lettering; the can carries only the real label from product/.

### AI generator prompt

*Key frame, splash elements (no reference, element sheet):*

```text
Key frame (no reference, element sheet): A high-speed splash of clear water with ice cubes and fresh {{FLAVOR}} slices frozen mid-air, isolated on a seamless pure black background for cut-out, hard rim light from behind, crisp droplets, 1/8000 s freeze look, photorealistic. No can, no bottle, no text, no logos.
```

*Motion prompt (start frame = key frame):*

```text
Motion prompt (start frame = key frame): The splash continues outward in slow motion, droplets and ice spinning slowly away from the center. Locked-off camera. 3 seconds. Avoid: new objects appearing, fruit changing shape, flicker.
```

## Going further

- A real shot of the can with condensation (water spray + glycerine) makes the best hero.
- Knob: 128 BPM does not give whole frames per beat; stay at 120 and shorten the stations instead.
- Ask for a hook A/B: "one word" vs. "a question" (the same world, a different station 1).
