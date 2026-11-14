---
name: Fitness gear high-energy spot, almost wordless (15 s)
category: AI commercial
description: Sports gear, training apparel or energy drinks launching to a young audience; hard light, fast beat-cut edit, one fictional athlete, kinetic supers and 2 hook variants.
skills: ai-commercial, storyboard, video-prompts, music-for-video, promo-video
plan_first: false
---
Make a high-energy 15 s AI spot (skill ai-commercial) for {{PRODUCT}} (a set of resistance bands in a pouch) by {{BRAND}}. Register: high energy: saturated color, hard light, fast cuts; the energy lives in the edit, not in chaotic movement inside the frame. One fictional athlete, almost wordless: three kinetic supers.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` set-sve-boje.jpg, traka-detalj.jpg, torbica-front.jpg, traka-u-ruci.jpg (the real thickness)
- `packshot/` set-packshot.png · `brand/` logo, brand.json · `facts.md`: resistance levels {{RESISTANCE_LEVELS}}, material, CTA "{{CTA}}"

=== PRESENTER ===

A fictional adult who does not resemble anyone real: athletic build, {{AGE}}, hair tied back, plain sportswear in {{OUTFIT_COLOR}} with no lettering or logos at all. One reference image, approved, in every shot.

=== LOOK BIBLE ===

An empty concrete hall, a matte floor, one hard key from top-left through a high window (sharp shadows), a strong rim from the right, dust in the beam. Palette: concrete, black, and the band colors {{BAND_COLORS}} as the only color. High contrast, saturated, fine grain. Never: mirrors, glossy floors, machines with lettering, other gear from well-known brands.

=== SHOT LIST 15 s @ 120 BPM (cuts on 0.5 s / 1 s; total = 15.0 s) ===

The generated clips are 2–3 s; in the edit they are cut to the durations below.

- 1) 0.0–1.0 macro: a fist pulls the band taut, the rubber stretches (hook). Super A: "{{HOOK_A}}" / Super B: "{{HOOK_B}}".
- 2) 1.0–2.5 wide: a silhouette in the hall, a shaft of light.
- 3) 2.5–3.5 low: a squat with the band around the knees.
- 4) 3.5–4.5 top-down: the bands fanned out on the floor.
- 5) 4.5–6.0 lateral tracking: side steps with the band.
- 6) 6.0–8.5 SIGNATURE: pulling the band apart overhead, backlight; speed ramp 100→40→100 % (clip.speedDuration).
- 7) 8.5–9.5 macro: the band's texture under tension.
- 8) 9.5–11.5 medium: sits down on a bench, a breath, a late smile; the pouch beside them.
- 9) 11.5–13.0 REAL packshot of the set (push-in + hard light sweep).
- 10) 13.0–15.0 end card: logo + "{{CTA}}".

Supers (kinetic, in promo-video style): 0.0 hook · 4.5 "{{SUPER_2}}" · 9.5 "{{SUPER_3}}". My facts only.

=== RULES ===

No jumps, flips or throwing the band (generated motion breaks). The band bends and stretches (it is soft); the pouch is never opened on camera: in shot 8 it is already open. Always count two hands. No claims about results ("lose 5 kg") unless they are in facts.md with a source.

=== SOUND ===

music-for-video: a hard electronic beat at 120 BPM, a hit at 0.0, a whoosh on every faster move, a riser into shot 6, peak on the packshot, stop on the end card. SFX: the snap of taut rubber (1), a footstep (5), a breath (8).

=== DELIVERY ===

trake_commercial_15s_hookA_1080x1920.mp4, _hookB_1080x1920.mp4, trake_commercial_15s_1080x1080.mp4; poster; prompts.md; projects.

=== CHECK ===

Frames at 0.0, 0.5, 1.0, 1.5, 2.0 s: does the hook stop the thumb, even without sound? The band the same color and thickness in every shot; the same face; no extra fingers in shots 1 and 6; cuts on the beat; no shot sits still.

### AI generator prompt

*Key frame, shot 6 (signature):*

```text
Image 1 = real photo of the {{PRODUCT}} band in {{BAND_COLOR}} (exact color, width and thickness). Image 2 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; same face, hair and plain {{OUTFIT_COLOR}} sportswear with no text or logos. Scene: {{LOOK_BIBLE}}.
Low angle, medium-wide: the athlete stands centered, both arms raised overhead holding the band at shoulder width, the band slightly stretched, a hard shaft of light from a high window behind them so their outline glows and dust hangs in the beam. High contrast, saturated band color, fine grain, vertical 9:16. No text, letters or logos anywhere, two well-formed hands, no mirrors.
```

*Motion, shot 6 (3 s, slowed in the edit):*

```text
Both arms pull the band apart overhead in one strong, controlled motion, shoulders opening, chest lifting with a deep breath, the band stretching wide and then holding at full tension; dust in the light beam swirls slightly with the movement. Camera: one slow push-in from the low angle. Pace: powerful but continuous, no jerk. Audio: a sharp exhale, the band creaking under tension, empty hall reverb, no music. Face clear and natural, two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- The two hook variants (A/B) share the same body of the spot: test them in ads before you make a new spot.
- Ask the agent for frames in 0.5 s steps for the first 2 s: the first second decides.
- For an energy drink, use the same prompt but replace shot 6 with a "pour" shot (pouring into a glass with ice, backlight).
