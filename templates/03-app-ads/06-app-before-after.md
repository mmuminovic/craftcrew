---
name: Before / after split screen, chaos vs. the app (15 s)
category: App ads
description: The app replaces a mess (sticky notes, spreadsheets, five apps, forgotten deadlines); a split screen shows the difference without words. 9:16 + 1:1.
skills: promo-video, music-for-video
plan_first: false
---
Use the promo-video skill. In EffectCraft, build a 15 s ad for {{APP}}: left/top is "before" (the old way), right/bottom is "after" (the app).

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `before/` footage/photos of the old way ({{OLD_WAY}}: sticky notes on the fridge, a spreadsheet, a group chat), filmed or generated from the prompt below ("before" scene only, never UI)
- `video/` a recording of the app doing the same thing in a few taps ({{RECORDING}}, in {{IN}} → out {{OUT}})
- `brand/` icon, fonts, colors

=== STRUCTURE ===

- 0.0–1.5 s HOOK: split screen (9:16 top/bottom), labels "BEFORE" / "AFTER" (or "{{OLD_NAME}}" / "{{APP}}"), text "{{HOOK}}" (e.g. "Same week. Same work."). Both halves already in motion.
- 1.5–9.0 s: the same task in parallel, 3 rounds of 2.5 s: the left side drags and stalls, the right side is done in one tap (punch-in on the result). A timer in the corner of each half only if it was actually measured.
- 9.0–12.0 s: the "before" half folds away (wipe), the app takes the whole frame, "{{PROMISE}}".
- 12.0–15.0 s: outro, icon, "{{CTA}}".

=== SOUND ===

music-for-video 110 BPM: the "before" half has dissonant ticks, "after" a clean pluck; on the wipe, a whoosh and a resolving chord.

=== DELIVERY ===

Plan → stop. Preview → stop. Final: {{APP_SLUG}}_instagram-reel_15s_before-after_1080x1920.mp4 and _1080x1080.mp4 (left/right), poster on the wipe, project.

Check: the comparison is fair (same task, same amount of data); no third-party app logos in the "before" scene.

### AI generator prompt

*Key frame, "before" scene (no reference):*

```text
A cluttered kitchen fridge door covered in handwritten sticky notes, receipts and a paper calendar with many crossed-out days, morning light, slightly chaotic but realistic home, shot straight-on at eye level. The notes contain only scribbles and abstract marks, no readable words, no numbers, no logos, no brand names, no phones or screens.
```

*Motion prompt (start frame = key frame):*

```text
One sticky note slowly peels off and drifts down out of frame; the others flutter slightly as if a door just closed. Locked-off camera. 3 seconds. Avoid: readable text appearing, notes multiplying, flicker.
```

## Going further

- A real "before" filmed on your own desk is more convincing than a generated one.
- Knob: left/right in 1:1, top/bottom in 9:16; also ask for a version where "before" has no text at all.
- Variant: "before" is your old version of the app (for a redesign).
