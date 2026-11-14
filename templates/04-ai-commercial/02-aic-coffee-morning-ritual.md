---
name: Coffee beans sensory morning ritual with VO (30 s + 15 s)
category: AI commercial
description: Roastery, coffee, tea or cocoa sold through aroma, texture and ritual; hands-only AI shots, a bean-to-crema match cut, narration, 30 s with a 15 s cut.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video
plan_first: false
---
Make a 30 s AI commercial in FilmCraft (skill ai-commercial) for {{PRODUCT}} from the {{BRAND}} roastery. Angle: sensory (bean, grinding, steam, crema), lifestyle register: natural window light, warm but truthful color. Only the hands of one fictional person appear in frame, the face is never seen. I want narration (skill voice-over), in {{LANGUAGE}}.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` kesica-front.jpg, kesica-3-4.jpg, kesica-ventil-detalj.jpg, zrno-makro.jpg (the real bean of this coffee)
- `packshot/` packshot.png · `brand/` logo.svg, brand.json
- `facts.md`: origin {{ORIGIN}}, roast level {{ROAST}}, tasting notes {{NOTES}}, CTA "{{CTA}}", offer {{OFFER}}

Hands: one reference image of the hands (skin tone, the sleeve of a knitted sweater in {{SWEATER_COLOR}}, no rings and no lettering); I generate it, you approve it, and it goes into every shot with hands.

=== LOOK BIBLE ===

A single kitchen at dawn: a matte-finish oak counter, sand-colored ceramics, linen. Palette: dark coffee brown, cream, {{BRAND_ACCENT}}. Light: one large soft source through a window on the right (~4500 K), bounced fill from the left, the room falling into shadow. Steam always against the light. Shallow depth of field, fine grain, warm medium contrast. Never: a glass surface, legible text on cups, other brands, mirrors.

=== SHOT LIST 30 s (total = 30.0 s) ===

- 1) 0.0–2.0 macro: beans pour into a hand grinder (moving from the first frame). VO 1 starts at 0.3 s.
- 2) 2.0–4.0 wide: the kitchen at dawn, steam above the džezva/machine, the window.
- 3) 4.0–6.0 top-down: ground coffee in the filter, a flat surface.
- 4) 6.0–8.5 macro: water pours, the coffee "blooms" and rises.
- 5) 8.5–10.5 in hand: the cup is lifted off the counter in both palms.
- 6) 10.5–13.0 medium: the bag on the counter in a strip of morning light (label composited).
- 7a) 13.0–14.5 SIGNATURE MATCH CUT, part 1: a single roasted bean, macro, slowly turning in the center of frame.
- 7b) 14.5–16.0 part 2: same position and size: the circle of crema on top of the cup, from above.
- 8) 16.0–18.5 POV: a look out the window, the cup in hand in the lower part of frame.
- 9) 18.5–21.0 top-down: breakfast table, the bag, two cups.
- 10) 21.0–23.5 macro: steam over the cup against the light.
- 11) 23.5–26.0 hero three-quarter: the bag, slow dolly to the left.
- 12) 26.0–28.0 REAL packshot (EffectCraft: parallax of the bag + beans as cut-out layers).
- 13) 28.0–30.0 end card: logo + "{{CTA}}" + {{OFFER}}.

15 s cut: shots 1, 4, 7a, 7b, 10, 12, 13 (adjust the durations, total 15.0).

=== NARRATION (2–2.5 words/s, about 60 words max for 30 s) ===

A warm, calm voice, one voice for the whole spot, never a clone of a real person. Draft (my facts only, nothing invented):

- VO1 (0.3–3.8) "Before the city wakes..."
- VO2 (4.5–9.5) "{{ORIGIN}}. Roasted {{ROAST}}, for {{NOTES}}."
- VO3 (13.0–18.0) "One bean. One cup. Your morning."
- VO4 (21.0–26.5) "{{BRAND}}. We roast every week." (only if true)

0.3–0.5 s of air between sentences and before the end card. Record VO1 first, play it for me, then the rest. Subtitles from the .srt.

=== SOUND ===

Music (music-for-video): warm lo-fi, 84 BPM, quiet from the first frame, peak on the packshot, 12–18 dB under the voice. SFX tied to the shot: beans in the grinder (1), water onto the coffee (4), cup on oak (5), the paper of the bag (6).

=== DELIVERY ===

kafa_commercial_30s_1080x1920.mp4, kafa_commercial_30s_1920x1080.mp4, kafa_commercial_15s_1080x1920.mp4, a poster PNG per cut, stills + .psd, narration WAV + .srt, commercial.md, prompts.md, projects saved.

=== CHECK ===

The same hands (sleeve, skin) in every shot as on the approved reference; the bag the same as in the photo, valve and seams in place; no generated letters on the bag; the VO fits inside its shots (3 words/s max); the spot works without sound (subtitles). For 9:16 and 16:9, check one frame from every shot.

### AI generator prompt

*Key frame, shot 7b (match cut):*

```text
Image 1 = real photo of the roasted beans of {{PRODUCT}} (color and texture reference). Image 2 = approved key frame of shot 7a (match the position and size of the round shape exactly). Scene: {{LOOK_BIBLE}}.
Straight top-down view of a ceramic cup, the round surface of fresh coffee crema exactly centered and the same size in frame as the bean in Image 2, a fine ring of bubbles at its edge, warm window light from the right, the oak counter falling into shade at the corners. Shallow depth of field, fine grain, vertical 9:16. No text, letters or logos anywhere, no other brands, no reflections of people or windows in the coffee.
```

*Motion, shot 4 (the bloom, 2.5 s):*

```text
A thin, steady stream of hot water is already falling into the center of the ground coffee; the grounds swell and rise slowly into a soft dome with small bubbles opening on its surface. Camera: locked off, then a very slow push-in in the last second. Steam drifts up and to the left through the window light. Unhurried pace. Audio: the soft pour of water onto coffee, a faint kettle hiss, quiet kitchen room tone, no music. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Provide a real close-up photo of the beans: without it the model makes a "generic" bean with the wrong roast color.
- If your tool generates sound, keep the SFX in the clip; if not, the agent adds them in the edit on the exact frames.
- The match cut (7a/7b) only works if both stills have the circle in the same place: approve them together, side by side.
