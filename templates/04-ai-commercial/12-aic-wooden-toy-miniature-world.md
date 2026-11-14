---
name: Wooden toy in a miniature world, no generated kids (15 s)
category: AI commercial
description: Toys, kids' gear or educational games where children must not be generated; the toy lives in a felt-and-paper miniature world with stop-motion charm, 9:16 and 1:1.
skills: ai-commercial, storyboard, video-prompts, music-for-video, voice-over
plan_first: false
---
Make a playful 15 s AI commercial (skill ai-commercial) for {{PRODUCT}} (a wooden toy) by {{BRAND}}. Angle: conceptual: the toy lives in a miniature world of felt, wood and paper; the moves have a "stop-motion" charm (a 12 fps step in the edit on selected shots). There are no generated children, no children's faces or hands in frame. The only hands are those of one fictional adult, in two shots.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` svi-dijelovi-odozgo.jpg, sastavljeno-3-4.jpg, detalj-drvo.jpg, boje.jpg
- `packshot/` packshot.png (with the box if there is one) · `brand/` · `facts.md`: age {{AGE}}+, material and paints (certificate {{CERTIFICATE}}), CTA "{{CTA}}"

If you want a real child in the spot: only your own footage, with written parental consent; never generated.

=== LOOK BIBLE ===

A miniature landscape: little hills of green felt, cotton-wool clouds on wire, a cardboard sky in {{SKY_COLOR}}, one "house" made of blocks. High-key, soft warm light from top-left like a nursery window, gentle shadows. Palette: the toy colors {{TOY_COLORS}} + cream + pastel green. Shallow focus as in macro photography of miniatures. Never: text, letters on blocks (unless the real toy has them, in which case composite them), plastic, screens.

=== SHOT LIST 15 s (total = 15.0 s) ===

- 1) 0.0–1.5 macro: a wooden car/figure "peeks out" from behind a felt hill (hook, moving from frame 1). Super: "{{HOOK_SUPER}}".
- 2) 1.5–3.5 wide: the whole miniature world, the toy small in the center.
- 3) 3.5–5.5 top-down: the toy's pieces laid out in a circle.
- 4) 5.5–8.0 SIGNATURE: the pieces assemble "by themselves" into the toy (stop-motion step at 12 fps, a cut per piece: each piece already in place on the cut).
- 5) 8.0–10.0 close-up: an adult hand pushes the toy across the felt (one move).
- 6) 10.0–11.5 macro: wood texture and paint, sliding move.
- 7) 11.5–13.0 REAL packshot (toy + box), push-in.
- 8) 13.0–15.0 end card: logo, "{{AGE}}+", "{{CTA}}".

=== SOUND ===

Music: cheerful marimba/xylophone, 112 BPM, a short "pop" on every stop-motion step, ends on the end card. SFX: wood on wood (4), little wheels on felt (5). Optional VO, one sentence at the end: "{{BRAND}}. Play that lasts." only if it is consistent with the facts.

=== DELIVERY, CHECK ===

igracka_commercial_15s_1080x1920.mp4, _1080x1080.mp4; poster; stills; prompts.md; projects.
Check: not a single child or child's body part in the generated shots; every piece of the toy the same shape and color as in the photo; the number of pieces correct; the age from the certificate; the AI labels in the summary.

### AI generator prompt

*Key frame, shot 2 (wide):*

```text
Image 1 = real photo of {{PRODUCT}} assembled, three-quarter: exact shapes, wood grain, paint colors and proportions. Product: {{PRODUCT_LOCK}}. Scene: {{LOOK_BIBLE}}.
Wide shot of a handmade miniature world on a tabletop: rolling hills of green felt, cotton-wool clouds on thin wires, a cardboard sky in {{SKY_COLOR}}, a little house of plain wooden blocks; the toy stands small but clear in the center on a felt path. Soft warm high-key light from top left like a nursery window, gentle shadows, macro-miniature shallow depth of field, vertical 9:16. No people, no hands, no text or letters on blocks, no logos, no plastic, no screens.
```

*Motion, shot 1 (1.5 s):*

```text
The wooden toy rolls slowly forward out from behind the felt hill, nose first, and stops in the light. Camera: low and close at felt level, locked off, a tiny push-in as it stops. Pace: playful but smooth. Audio: small wooden wheels rolling over felt, a soft tap as it stops, no music. The toy keeps its exact shape and paint colors. No people or hands in frame. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- The agent creates the stop-motion effect in the edit (12 fps step); generate smooth clips, not "jerky" ones.
- A top-down photo of all the pieces is the key to shot 4: without it the model invents extra pieces.
- Put the certificate and the age in facts.md; the agent puts them on the end card word for word.
