---
name: Fashion collection lifestyle with AI model (30 s + 10 s)
category: AI commercial
description: Clothing, modest fashion, shoes or bags; a collection launch or seasonal lookbook in motion with one fictional model, a garment-swap match cut, 30 s plus a 10 s teaser.
skills: ai-commercial, storyboard, video-prompts, music-for-video, social-formats
plan_first: false
---
Make an aspirational 30 s AI fashion spot (skill ai-commercial) for the {{COLLECTION}} collection by {{BRAND}}. Angle: aspirational life, lifestyle register (golden hour, warm truthful tones). One fictional adult model wears two pieces from the collection: {{GARMENT_A}} and {{GARMENT_B}}. No narration, only music and two supers.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `komad-a/` front.jpg, back.jpg, detalj-tkanina.jpg, detalj-dugme.jpg, na-lutki.jpg (the real cut and length)
- `komad-b/` the same
- `packshot/` flatlay-a.png, flatlay-b.png (real, photographed) · `brand/` logo.svg, brand.json
- `facts.md`: fabric {{FABRIC}}, sizes {{SIZES}}, price from {{PRICE}}, CTA "{{CTA}}"

=== MODEL (PRESENTER) ===

A fictional person who does not resemble any real person: {{AGE}} years old, {{HAIR}}, {{BUILD}}, a calm self-assured walk, minimal makeup. For the modest line: {{HIJAB_OR_NOT}}. First write me the prompt for ONE reference image (full body, even light, neutral background); once I approve it, it goes in as the reference for every shot. Never "the same woman" in words alone.

=== LOOK BIBLE ===

A single old stone alley with no recognizable landmarks and no signage, golden hour, the sun low behind the model (backlight), warm bounce fill off the stone walls. Palette: the collection colors {{COLLECTION_COLORS}} + sandy stone + deep shadow. Medium telephoto, shallow focus, soft grain, natural saturation. Never: shop windows, glass, wet pavement, signage, logos on clothing.

=== GARMENT RULES ===

In every shot the piece is exactly as in the photos: color, pattern, length, cut, buttons and seams. Discard any take in which the cut changes. Dressing is never shown: piece B appears on the cut (match cut) and A never returns. No claims about how it "fits" or "wears all day": the model's body illustrates the look.

=== SHOT LIST 30 s (total = 30.0 s) ===

- 1) 0.0–2.0 medium: the model already walking toward camera, the fabric of piece A swaying. Super: "{{HOOK_SUPER}}".
- 2) 2.0–4.5 wide: the alley, the model small in frame, the sun behind her.
- 3) 4.5–6.5 macro: fabric in the wind against the light (detail).
- 4) 6.5–9.0 profile, tracking alongside her: walking along a stone wall.
- 5) 9.0–11.0 detail: a hand passes over a button/seam (without unbuttoning).
- 6a) 11.0–13.0 SIGNATURE MATCH CUT: the model turns toward camera in piece A, framed knee-up...
- 6b) 13.0–15.5 ...the same shot, the same pose on the cut, now in piece B; the turn completes.
- 7) 15.5–18.0 wide: she sits down on stone steps, the sun at the edge of frame.
- 8) 18.0–20.0 close-up: her face, a smile that arrives late, a glance over the shoulder.
- 9) 20.0–22.5 top-down: a bag/scarf beside her on the stone (if it is part of the collection; otherwise hold shot 3 longer).
- 10) 22.5–25.0 from behind: she walks away down the alley, piece B against the light.
- 11) 25.0–27.0 REAL flatlays A and B as cut-out layers, parallax in EffectCraft.
- 12) 27.0–30.0 end card: logo, "{{COLLECTION}}", "{{CTA}}".

10 s teaser: 1 (1.5) · 3 (1.5) · 6a+6b (4.0) · 11 (1.0) · 12 (2.0).

=== SOUND ===

music-for-video: warm groove, 96 BPM, cuts on the beat, a hit at 0.0 s and on the 6a→6b cut, ending exactly on the end card. SFX: a footstep on stone, fabric rustling in the wind.

=== DELIVERY ===

kolekcija_commercial_30s_1080x1920.mp4, _1080x1350.mp4, kolekcija_commercial_10s_1080x1920.mp4; poster PNG; kolekcija_presenter.png; stills + .psd; commercial.md, prompts.md; projects.

=== CHECK ===

The same model (face, hair, build) in every shot as on the reference; pieces A and B identical to the photos in every shot (compare the color with the eyedropper in PhotoCraft); no extra fingers, floating objects or reflections; the seconds add up; the spot works without sound. In the summary, state that the person is generated and that the fit on her is illustrative, and which AI labels each platform requires.

### AI generator prompt

*Key frame, shot 6b (match-cut half):*

```text
Image 1 = real photo of {{GARMENT_B}} (exact color, pattern, length, cut, buttons and seams). Image 2 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; keep her face, hair and build identical. Image 3 = approved key frame of shot 6a: copy its framing, her pose and position exactly. Scene: {{LOOK_BIBLE}}.
Knee-up framing, she is mid-turn toward camera wearing {{GARMENT_B}}, the hem swinging slightly outward, low golden sun directly behind her, warm bounce from the stone walls on her face. Shallow depth of field, soft grain, vertical 9:16. No text, letters or logos on clothing or walls, two well-formed hands, no shop windows or reflections.
```

*Motion, shot 6b (2.5 s):*

```text
She completes the turn toward camera in one smooth motion, weight settling onto her front foot; the hem of the garment swings out and falls back with real fabric weight; her gaze lands on the lens and a small smile arrives late. Camera: locked off, a very slight push-in. Pace: unhurried, natural. Audio: one footstep on stone, soft wind, no music. The garment keeps its exact cut, length and color throughout. Face clear and natural, two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- A photo of the piece "on a mannequin" stops the model from shortening or narrowing the cut: that is the most common mistake in AI fashion shots.
- Generate 6a and 6b from the same reference pose; approve them as a pair, otherwise the match cut "jumps".
- For the modest line, include the exact way the headscarf is worn in the model reference; the agent keeps it in every shot.
