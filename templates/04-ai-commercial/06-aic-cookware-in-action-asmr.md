---
name: Frying pan in action with ASMR sound (30 s + 6 s)
category: AI commercial
description: Cookware, kitchen appliances or tools where the proof is the visible result of the product working; sound-led ASMR spot with no narration, 30 s plus a 6 s bumper.
skills: ai-commercial, storyboard, video-prompts, music-for-video
plan_first: false
---
Make a 30 s AI commercial (skill ai-commercial) for {{PRODUCT}} (a frying pan) by {{BRAND}}. Angle: in action: the product does its one job in front of the camera. Natural/lifestyle register: morning light, honest colors. Sound carries the spot (sizzling, a wooden spoon, a plate): ASMR, no narration, very quiet music.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` tava-odozgo.jpg, tava-3-4.jpg, dno.jpg, drska-detalj.jpg, povrsina-makro.jpg
- `packshot/` packshot.png · `brand/` · `facts.md`: material {{MATERIAL}}, diameter {{DIAMETER_CM}} cm, hobs {{HOBS}}, CTA "{{CTA}}"

If you have a real short clip of an egg sliding out of the pan, put it in footage/; it takes priority over generated footage.

=== TRUTH OF THE DEMONSTRATION ===

We show only what the real pan actually does (facts.md). If "the egg slides without oil" is not verified, shot 7 is dropped or filmed for real. The pan is never tossed or flipped in the air, and food is never flipped by tossing.

=== LOOK BIBLE ===

A single kitchen: matte dark green tiles, a walnut cutting board, a gas flame or a matte black induction hob. Morning sun from the left, soft, warm (~4300 K), fill from a white wall, steam always against the light. Palette: the black/dark grey pan, green, warm wood, egg yolk as the accent. Natural saturation, medium contrast. Never: mirror-like stainless steel, glass lids, lettering on jars, other cookware from recognizable brands.

=== SHOT LIST 30 s (total = 30.0 s) ===

- 1) 0.0–2.0 top-down: a cube of butter melts and slides across the hot pan (hook). Super: "{{HOOK_SUPER}}".
- 2) 2.0–4.0 wide: the kitchen in the morning, the pan on the burner.
- 3) 4.0–6.0 macro: oil shimmers across the surface texture.
- 4) 6.0–8.5 top-down: vegetables slide off the board into the pan.
- 5) 8.5–10.5 in hand: a wooden spoon stirs the vegetables (one move).
- 6) 10.5–13.0 macro: steam rises against the light.
- 7) 13.0–16.0 SIGNATURE: an egg slowly slides out of the pan onto a plate (only if true).
- 8) 16.0–18.0 hero three-quarter: the empty, clean pan on the board.
- 9) 18.0–20.5 macro detail: handle, rivets, rim.
- 10) 20.5–23.0 top-down: the table, plates, hands adding bread.
- 11) 23.0–25.5 medium: the pan hanging on a rail, sun across it.
- 12) 25.5–27.5 REAL packshot (push-in, soft light sweep along the rim).
- 13) 27.5–30.0 end card: logo + "{{CTA}}".

6 s bumper: 1 (2.0) · 7 (2.0) · 12+13 (2.0).

=== SOUND ===

The SFX lead: butter sizzles (1), vegetables drop into the pan (4), the spoon across the bottom (5), the egg onto a ceramic plate (7), the pan onto wood (8). Music with music-for-video: acoustic, 80 BPM, −20 dB under the effects, peak on the packshot. In motion prompts: the sound described concretely, "no music".

=== DELIVERY ===

tava_commercial_30s_1080x1920.mp4, _1920x1080.mp4, tava_commercial_6s_1920x1080.mp4; poster; stills + .psd; prompts.md; projects.

=== CHECK ===

The pan has the same diameter and handle shape in every shot; the logo on the handle only from the packshot; the food behaves physically correctly (no floating, no doubled eggs); every SFX on its frame; the spot is understandable without sound.

### AI generator prompt

*Key frame, shot 1 (hook):*

```text
Image 1 = real top-down photo of {{PRODUCT}}: exact shape, diameter ratio, surface texture and handle; show only what Image 1 shows. Product: {{PRODUCT_LOCK}}. Scene: {{LOOK_BIBLE}}.
Straight top-down: the pan sits on the burner, slightly off-center, a cube of butter just placed in its middle, already beginning to melt at the edges, soft morning sun from the left raking across the surface texture, a faint wisp of steam. Natural color, medium contrast, vertical 9:16. No text, letters or logos anywhere (the handle stays plain), no reflections, no other cookware.
```

*Motion, shot 7 (signature, 3 s):*

```text
The pan is already tilted over the plate; the fried egg slides slowly and smoothly out over the rim and settles onto the plate with a slight wobble of the yolk. Camera: side-on medium close-up, one slow lateral track following the egg. Pace: slow, satisfying, continuous. Audio: the soft slide of the egg, a gentle tap as it lands on the ceramic plate, low kitchen room tone, no music. The pan keeps its exact shape and size. Two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Real "proof" footage (the egg, cleaning) always beats generated footage: give it to the agent and it fits it into the same grade.
- Even if your AI tool generates sound, ask the agent to place the key SFX by hand in the edit, exactly on the frame.
- For a blender or an appliance, the same pattern: shot 7 is "the result poured into a glass", never buttons and screens.
