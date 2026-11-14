---
name: Dark mode reveal (10 s, 9:16 + 1:1)
category: App ads
description: The app gets a dark mode or you want to feature it; the light-to-dark wipe is the hook on its own.
skills: promo-video, music-for-video
plan_first: false
---
Use the promo-video skill. In EffectCraft, build a 10 s video: {{APP}} switches from light to dark mode before your eyes.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `light/` screenshots or recordings in light mode: {{SCREEN_1}}, {{SCREEN_2}}, {{SCREEN_3}}
- `dark/` the SAME screens in dark mode, pixel-for-pixel identical layout (same demo data, same scroll position)
- `brand/` icon, fonts, colors (light background {{LIGHT_COLOR}}, dark {{DARK_COLOR}})

=== STRUCTURE ===

- 0.0–2.0 s: light {{SCREEN_1}} in the phone on a light background, text "{{HOOK}}" (e.g. "For late nights."). At 1.5 s a hand/cursor taps the toggle (or a toggle sound).
- 2.0–3.0 s: REVEAL: a circular wipe from the toggle point across the whole frame (background and screen turn dark together), 12 frames, ease-in-out; the same wipe on the text (the text color inverts).
- 3.0–8.0 s: {{SCREEN_2}} and {{SCREEN_3}} in dark, each with a wipe running in the opposite direction (dark → light → dark), to keep the rhythm alive; headline "{{BENEFIT}}".
- 8.0–10.0 s: dark outro, icon, "{{CTA}}".

=== SOUND ===

music-for-video 100 BPM, a toggle click (CC0) exactly at the start of each wipe, a low "hum" as the dark falls.

=== DELIVERY ===

Preview → stop. Final: {{APP_SLUG}}_dark-mode_10s_1080x1920.mp4 and _1080x1080.mp4, poster at mid-wipe, project.

Check: the light and dark screens line up (no element jumps on the wipe); text readable on both backgrounds.

## Going further

- Record both modes back to back without moving the scroll: the wipe looks like magic.
- Knob: a wipe shaped like a moon or the app icon instead of a circle.
- Use the same trick for "new theme color" or "larger text" (accessibility).
