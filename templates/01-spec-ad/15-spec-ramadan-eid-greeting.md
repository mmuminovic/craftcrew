---
name: Ramadan / Eid brand greeting (20 s, 2 text versions)
category: Spec ad
description: A shop, patisserie, bank or company wants a warm, unobtrusive Ramadan or Eid greeting; the camera travels from sunset to the crescent moon, with no sales pressure.
skills: spec-ad, music-for-video, voice-over
plan_first: false
---
Use the spec-ad and music-for-video skills. Build a 20 s one-take greeting for {{BRAND}}: version A for the start of Ramadan, version B for Eid (the same world, different text). Tone: quiet, warm, dignified. No sales pressure; the product is only part of the iftar table.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` {{PRODUCT}} cut out (e.g. a box of baklava, dates, a gift pack), only if the brand wants it in the greeting
- `elements/` lanterns, a dusk sky, a geometric oriental ornament (generated from the prompt below, with no letters and no calligraphy)
- `brand/` logo, fonts, colors {{COLORS}} (plus gold and a deep navy night)
- `text.txt` the exact, approved text of greetings A and B (e.g. "{{RAMADAN_GREETING}}", "{{EID_GREETING}}")

=== FORMAT ===

1920x1080, 30 fps, 600 frames. Tempo 90 BPM = 20 f/beat, 30 beats.

=== STATIONS ===

1) SUNSET 6 beats, f0–119 (0–4.0 s): the sky shifts from orange to deep navy, a silhouette of the city/minarets far away, the camera glides laterally. No text for the first 2 beats, then "{{LINE_1}}" (e.g. "When the sun goes down…").
2) LANTERNS 7 beats, f120–259 (4.0–8.67 s): lanterns at 3 depths (the near ones blurred), lighting up one by one on the beats f140, f180, f220.
3) IFTAR TABLE ★ 7 beats, f260–399 (8.67–13.33 s): a table with {{PRODUCT}}, dates and a glass of water, warm light; the camera rises gently.
4) CRESCENT MOON 5 beats, f400–499 (13.33–16.67 s): tilt upward (the bigger picture), the crescent moon and a star far away, the ornament turning slowly.
5) GREETING 5 beats, f500–599 (16.67–20.0 s): the text of greeting A or B, a small logo below (≤ 12% of the width), the camera stops on f599.

=== SOUND ===

music-for-video: calm/ambient 90 BPM, a soft pad, pizzicato or piano, no drums. No melodies imitating an ilahi or the adhan, and no recordings of a voice reciting. A quiet wind and a lantern chime (CC0, cite the source).
Voice-over: {{YES_NO}}; if yes, one line in station 5, a calm voice.

=== DELIVERY ===

spot.md → stop. Preview A → stop. Finals A and B in 4 formats: {{CAMPAIGN}}_ramadan_20s_<w>x<h>.mp4 and {{CAMPAIGN}}_eid_20s_<w>x<h>.mp4, posters, mix, projects.

Check: not a single generated "Arabic" letter or fake calligraphy in the images; the greeting text letter for letter as in text.txt; the logo discreet.

### AI generator prompt

*Key frame 1, lanterns (no reference, element sheet):*

```text
Key frame 1 (no reference, element sheet): Five ornate brass Ramadan lanterns with geometric cut-out patterns, glowing warm amber from inside, each isolated on a seamless deep navy background for cut-out, soft glow, photorealistic, high detail. No text, no letters, no calligraphy, no logos.
```

*Key frame 2, dusk sky (no reference):*

```text
Key frame 2 (no reference): A wide dusk sky over a low city silhouette with a distant minaret, gradient from warm orange at the horizon to deep navy at the top, a thin crescent moon and one star, calm and peaceful, cinematic. No text, no people, no signs.
```

*Motion prompt (start frame = key frame 1, one lantern):*

```text
Motion prompt (start frame = key frame 1, one lantern): The flame inside the lantern flickers gently and the lantern sways a few degrees on its chain. Locked-off camera. 4 seconds, calm. Avoid: the pattern changing, extra lanterns appearing, flicker of the whole frame.
```

## Going further

- If you want calligraphy, supply a real vector file from a calligrapher (SVG). Generated calligraphy is always wrong.
- Knob: for a bank or company, drop station 3 (no product) and give the moon 10 beats.
- Ask for a static post and a Story from the last frame as well (social-formats skill).
