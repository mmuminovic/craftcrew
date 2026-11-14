---
name: One-take spec-ad app launch, real recordings (15 s)
category: App ads
description: A big launch (new app or 2.0) that should look like a TV spot; the phone floats in a 2.5D world built from the app's own colors and shapes, and the camera follows it without cuts.
skills: spec-ad, music-for-video
plan_first: false
---
Use the spec-ad and music-for-video skills. In EffectCraft, build a 15 s one-take spec ad for the launch of {{APP}}. The world is built from the app's design (its colors, card shapes, icons as 3D planes); the phone with a real recording is in every station, and the screen changes as the camera travels.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `video/` screen recordings ({{RECORDING_1}}, {{RECORDING_2}}, {{RECORDING_3}}, in/out for each), clean status bar
- `ui/` the app's icons and cards exported as separate PNG/SVG (from FigCraft), for the layers of the world
- `brand/` app-icon, fonts, colors {{COLORS}}; proof.txt (facts with sources)

=== FORMAT ===

1920x1080, 30 fps, 450 frames, tempo 120 BPM = 15 f/beat, 30 beats.

=== STATIONS ===

1) HOOK 4 beats, f0–59 (0–2.0 s): the app's icons float at 3 depths, the camera passes through them from f0; "{{HOOK}}".
   T1 push into depth f45–75 (peak ~f60) through the icons.
2) PHONE + FEATURE 1, 8 beats, f60–179 (2.0–6.0 s): the phone (rounded rectangle, {{DARK_COLOR}} frame) with {{RECORDING_1}}, cards from ui/ around it; "{{BENEFIT_1}}".
   T2 lateral whip 2,600 px f165–195 (peak ~f180), roll 2°; the phone travels with the camera, the screen changes mid-whip (hidden by motion blur).
3) FEATURE 2 ★ 8 beats, f180–299 (6.0–10.0 s): {{RECORDING_2}}, the phone turns 15° toward camera, impact at f195; "{{BENEFIT_2}}".
4) FEATURE 3, 5 beats, f300–374 (10.0–12.5 s): {{RECORDING_3}}, the camera rises (tilt); "{{BENEFIT_3}}".
5) END CARD 5 beats, f375–449 (12.5–15.0 s): pull back, large icon at f390, "{{CTA}}" + "{{AVAILABILITY}}" (e.g. "Now on the App Store and Google Play", only if true) at f405, rest at f449.

=== SOUND ===

music-for-video 120 BPM, a whoosh on the measured peaks of T1 and T2 (±2 frames), a half-beat drop-out before f195, impact at f195, a tick on every card that appears.

=== DELIVERY ===

spot.md (stations, cue sheet) → stop. Preview 960x540 → stop. Final in 4 formats ({{APP_SLUG}}_spec-ad_15s_<w>x<h>.mp4; in 9:16 the phone larger, text above), posters from f195, mix, projects.

Check: the screens in the phone are sharp in every station (focus on the phone's plane); no invented UI; the camera never stops before f449.

## Going further

- Export the UI elements from FigCraft as layers: the world then looks like the "inside" of the app.
- Knob: tempo 100 BPM and 25 beats for a calmer app (meditation, prayer, reading).
- From the same world, ask for a 6 s bumper (see the 6 s bumper template in the Spec ad category).
