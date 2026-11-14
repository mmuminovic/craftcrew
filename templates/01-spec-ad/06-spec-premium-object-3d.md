---
name: Premium object with a 3D model (30 s, one-take)
category: Spec ad
description: A product whose form is the story (vehicle, e-bike, watch, furniture); details are revealed in the dark first and the whole form only at 15 s, built from a real 3D model.
skills: spec-ad, product-3d, music-for-video
plan_first: false
---
Use the spec-ad skill (with product-3d for the model and music-for-video). Build a 30 s one-take spec ad for {{PRODUCT}} ({{BRAND}}), an object with a strong form. Details in the dark first; the whole form only at the 15th second.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `3d/` {{PRODUCT}}.glb (if it is missing but I have a STEP/STL or a sketch, build it with the product-3d skill and show me a render before the spot)
- `photos/` reference photos for colors and materials
- `brand/` logo, fonts; specs.txt with the exact specifications (a source for each)

=== FORMAT ===

1920x1080, 30 fps, 900 frames. Tempo 120 BPM = 15 f/beat, 60 beats. A 3D model means Advanced 3D and lighting in the scene.

=== STATIONS ===

1) HOOK 6 beats, f0–89 (0–3.0 s): darkness, a single line of light slides along the edge of the form. "{{HOOK}}".
2) SILHOUETTE 8 beats, f90–209 (3.0–7.0 s): only the rim of the form in backlight, the camera moves laterally (speed).
3) DETAIL 1 8 beats, f210–329 (7.0–11.0 s): {{DETAIL_1}} (e.g. a light, a wheel, a watch crown) close up, shallow focus.
4) DETAIL 2 8 beats, f330–449 (11.0–15.0 s): {{DETAIL_2}}, the material ({{MATERIAL}}) in a light sweep.
5) FULL FORM ★ 12 beats, f450–629 (15.0–21.0 s): a pull back reveals the whole object on f450, impact; a slow 20° turn of the model across the station.
6) SPECIFICATIONS 10 beats, f630–779 (21.0–26.0 s): three numbers from specs.txt, each on its own beat (f630, f660, f690), counting up to their value (tabular figures): {{SPEC_1}}, {{SPEC_2}}, {{SPEC_3}}.
7) END CARD 8 beats, f780–899 (26.0–30.0 s): logo f795, "{{CTA}}" f825, the camera at rest on f899.

=== CAMERA ===

Lateral transitions mean speed: between stations 1–4, whips of 120–160 px/f with light streaks as the transition content (never empty space). The 4→5 transition is a pull back (the bigger picture). Roll up to 3° on the whips, back to 0 on arrival. Motion blur must produce a smooth streak, not stepped copies.

=== SOUND ===

music-for-video, energetic electronic 120 BPM. A whoosh on every velocity peak (measured, ±2 frames), a sub-bass "rumble" on station 2, half a beat of silence before f450, impact + full arrangement on f450, ticks on the numbers, a final hit on f795 and a tail to f899.

=== DELIVERY ===

Model render (3 angles) → stop. spot.md → stop. Preview 960x540 → stop. Finals in 4 formats (in 9:16 the object in the upper third, the specifications stacked one under another), posters from f450, mix + stems, projects.

Check: look at the frame on the fastest whip in the final zoomed in; if the trail is stepped, raise the motion blur sample count and re-render that shot.

## Going further

- A model with real materials (product-3d skill + MaterialCraft) is the difference between "OK" and "TV".
- Knob: if the audience is luxury, soften the whips to glides and extend station 5 to 16 beats (take the beats from stations 2 and 6).
- Ask for a 15 s version as well, as its own table: silhouette, detail, full form, end card.
