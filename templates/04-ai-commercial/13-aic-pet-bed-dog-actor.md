---
name: Pet bed comedy with one dog actor (15 s)
category: AI commercial
description: Pet gear, food or dog and cat toys with warm humor; a dog hogs the owner's sofa until it gets its own bed, then the twist. One consistent dog reference, 2 hook variants.
skills: ai-commercial, storyboard, video-prompts, music-for-video
plan_first: false
---
Make a funny 15 s lifestyle AI commercial (skill ai-commercial) for {{PRODUCT}} (a dog bed) by {{BRAND}}. The story in one sentence: the dog stubbornly takes over the owner's sofa until it gets its own bed; the last shot flips it: the owner tries to lie down in the dog bed. Angle: problem→product with humor, natural register.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` krevet-3-4.jpg, krevet-odozgo.jpg, tkanina-makro.jpg, krevet-sa-psom-prava-fotografija.jpg (if you have it: the real size!)
- `pas/` if you want your own dog: 3 photos of your dog (side, front, lying down); otherwise a fictional dog: breed {{BREED}}, coat color {{COAT_COLOR}}, size {{DOG_SIZE}}. One approved dog reference goes into every shot.
- `vlasnik/` (owner) a fictional adult who does not resemble anyone real, a grey tracksuit with no lettering, one approved reference.
- `packshot/` · `brand/` · `facts.md`: sizes {{SIZES}}, washable at {{TEMP}} °C (only if true), CTA "{{CTA}}"

=== LOOK BIBLE ===

A single living room: a mustard-colored sofa, a light wooden floor (matte), a rug, a plant. Afternoon sun from the left through a curtain, warm tones, natural saturation, light grain, the camera at dog height whenever the dog is the lead. Never: mirrors, a TV showing a picture, lettering, other animals.

=== DOG RULES ===

Only simple actions: lies down, sighs, raises its head, turns in a circle and lies down, wags its tail. Never: eats, jumps over, runs through the frame, "talks". Paws and ears counted in every take; the coat the same color and length.

=== SHOT LIST 15 s (total = 15.0 s) ===

- 1) 0.0–2.0 medium, sofa height: the dog sprawled across the whole sofa looks into the camera (hook). Super A "{{HOOK_A}}" / B "{{HOOK_B}}".
- 2) 2.0–3.5 wide: the owner stands beside the sofa with a mug, no room.
- 3) 3.5–5.5 close-up: the dog sighs and does not move a millimeter.
- 4) 5.5–7.5 top-down: the new bed on the rug (cut, already unpacked).
- 5) 7.5–10.0 SIGNATURE: the dog turns in a circle and lies down in the bed, curls up.
- 6) 10.0–11.5 macro: the bed fabric, a paw relaxes on the rim.
- 7) 11.5–13.0 twist: the owner crouches and tries to fit into the bed, the dog watches (medium, low).
- 8) 13.0–15.0 REAL packshot of the bed + logo + "{{CTA}}".

=== SOUND, DELIVERY, CHECK ===

Music: a light comic pizzicato theme at 100 BPM, a pause (0.4 s of silence) before shot 7. SFX: the dog's sigh (3), soft pattering of paws (5).
pas_commercial_15s_hookA_1080x1920.mp4, _hookB_1080x1920.mp4, pas_commercial_15s_1080x1350.mp4; poster; pas-reference.png; prompts.md.
Check: the same dog (markings, color, size) in every shot; the bed the right size relative to the dog (per facts.md); no extra paws; no "vets recommend" without a source.

### AI generator prompt

*Key frame, shot 5 (signature, start state):*

```text
Image 1 = real photo of {{PRODUCT}} (exact shape, fabric color and rim height). Image 2 = approved dog reference: same breed, coat color, markings and size. Scene: {{LOOK_BIBLE}}.
Low camera at dog height, medium shot: the dog stands inside the new bed on the rug, mid-turn, head lowered and sniffing the cushion, warm afternoon sun from the left through a sheer curtain. Natural color, soft grain, vertical 9:16. The bed's size matches a {{DOG_SIZE}} dog as in Image 1. No text or logos anywhere, four legs, no mirrors, no other animals.
```

*Motion, shot 5 (2.5 s):*

```text
The dog finishes one slow circle inside the bed, lowers its hindquarters first, then its front, and curls into a ball with its chin resting on the rim; a long, contented exhale lifts its side. Camera: locked off at dog height, a very slow push-in. Pace: unhurried, natural animal weight. Audio: soft paws on the cushion, a deep dog sigh, quiet living room tone, no music. The dog keeps four legs and the same markings throughout. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Photos of your real dog (with your consent) give a more consistent "actor" than a fictional dog.
- A real photo of the dog in the bed helps the agent hold the exact size relationship.
- The twist in shot 7 is what gets shared: give it 3 takes.
