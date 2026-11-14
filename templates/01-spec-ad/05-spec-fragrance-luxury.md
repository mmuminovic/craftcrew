---
name: Fragrance luxury film (30 s, glide-only one-take)
category: Spec ad
description: Fragrance, jewellery or premium cosmetics; a slow, sensual one-take with glide moves only, a single fast transition into the bottle and a whispered voice instead of a narrator.
skills: spec-ad, music-for-video, voice-over
plan_first: false
---
Use the spec-ad, music-for-video and voice-over skills. Build a 30 s one-take spec film for the fragrance {{FRAGRANCE_NAME}} by {{BRAND}}. Tone: calm, sensual, expensive. The camera only glides; one whip is allowed, and only in the transition into the bottle.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` the bottle cut out (high-resolution PNG, front and 3/4), ideally the box as well
- `ingredients/` the fragrance notes cut out (generated from the prompt below or photographed): {{NOTE_1}}, {{NOTE_2}}, {{NOTE_3}}
- `brand/` logo, fonts ({{SERIF_FONT}} for headlines if the brand has one)

=== FORMAT ===

1920x1080, 30 fps, 900 frames. Tempo 90 BPM = 20 frames per beat, 45 beats.

=== STATIONS ===

1) HOOK 6 beats, f0–119 (0–4.0 s): silk/fabric in {{COLOR_1}} ripples close to the lens, the camera glides through it. One word: "{{WORD_1}}".
2) FIRST NOTE 8 beats, f120–279 (4.0–9.33 s): {{NOTE_1}} floats on the station plane, droplets and particles near, warm light far away.
3) SECOND NOTE 8 beats, f280–439 (9.33–14.67 s): {{NOTE_2}}, the light cools. The 2→3 transition is lateral and slow (glide 30–40 px/f).
   WHIP f420–460 (2 beats), the only one in the film, 2° roll, peak around f440.
4) BOTTLE ★ 10 beats, f440–639 (14.67–21.33 s): the bottle in a dark space, a light sweep across the glass f480–560, caustics (refracted light) on the surface as a separate layer.
5) NAME 7 beats, f640–779 (21.33–25.97 s): "{{FRAGRANCE_NAME}}" letter by letter, blur-in, the camera rises gently.
6) END CARD 6 beats, f780–899 (26.0–30.0 s): logo f800, "{{CTA}}" f840, at rest only on f899.

=== VOICE-OVER (voice-over skill) ===

A quiet, warm female or male voice ({{VOICE}}), language {{LANGUAGE}}. Three lines at most, each in its own station, recorded before the music: st. 2 "{{VO_1}}", st. 3 "{{VO_2}}", st. 5 "{{VO_3}}". Nothing over the whip or over f440. Subtitles in the body font, no animation.

=== SOUND ===

music-for-video: cinematic/ambient, 90 BPM, a pad with a long attack, piano. A reverse swell that ends on f440, a soft impact (not a drum, but a low chord with reverb). Music 12–18 dB below the voice while the voice is speaking.

=== DELIVERY ===

spot.md → stop. vo-script.md + the first recorded line → stop (check the voice and the pronunciation of the name). Preview 960x540 → stop. Finals of the 30 s in 4 formats, plus a 15 s cut if I ask for it (its own station table: hook, bottle, end card), posters, mix, projects.

Check: no sharp jolt anywhere except the single whip; the bottle sharp in every frame of station 4; serif text no lighter than Regular over the brighter areas.

### AI generator prompt

*Key frame 1, fragrance note (no reference, cut-out element):*

```text
Key frame 1 (no reference, cut-out element): A single {{NOTE_1}} (e.g. a halved bergamot with glistening zest), isolated on a seamless matte black background, low-key studio lighting from the left with a soft rim light, tiny droplets on the surface, macro 100mm look, shallow depth of field, photorealistic. No text, no labels, no logos, no bottle.
```

*Key frame 2, fabric (no reference):*

```text
Key frame 2 (no reference): Flowing silk fabric in {{COLOR_1}}, filling the frame, soft folds catching a warm highlight, seamless dark background, elegant and minimal. No text, no logos, no people.
```

*Motion prompt (start frame = key frame 2):*

```text
Motion prompt (start frame = key frame 2): The silk ripples slowly from left to right in a gentle wave, as if moved by a light breeze; the highlight travels along the folds. Locked-off camera, no zoom. Slow, calm pace, 4 seconds. Nothing else moves. Avoid: flicker, morphing fabric, sudden changes of light.
```

## Going further

- A real photo of the bottle shot on a black background with two strip lights gives the best reflections; send the RAW too if you have it (product-photo skill).
- Knob: 80 BPM does not give a whole number of frames per beat; stay at 90 or 100.
- Holiday variant: the same path, but with the fragrance notes replaced by winter elements.
