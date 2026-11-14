---
name: Travel brand film in three acts (60 s + 15 s)
category: AI commercial
description: Travel agencies, boutique hotels, tours or carriers for YouTube and the website; real destination footage carries the place, AI shots only the fictional traveler's neutral moments.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video
plan_first: false
---
Make a 60 s brand film (skill ai-commercial) for {{BRAND}} (travel to {{DESTINATION}}). Three acts, each opening with its own re-hook. IMPORTANT: the destination is never generated. Every shot that shows a real place (beach, city, hotel, room) is a REAL photo or clip from my material, with a camera move in EffectCraft. Only what is not "proof" of the place is generated: a fictional traveler in neutral moments (packing, a train window, hands on a cup), close-ups with no recognizable background.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `destinacija/` 20+ real photos and clips (ownership or license in SOURCES.md), `hotel/` real photos of the rooms
- `brand/` logo, brand.json · `facts.md`: offer {{OFFER}}, price from {{PRICE}}, dates {{DATES}}, CTA "{{CTA}}"

Stock only for general textures (sky, sea in close-up) and only with a source and a license; never stock in place of "our" hotel.

=== TRAVELER ===

A fictional adult who does not resemble anyone real: {{DESCRIPTION}}, a linen shirt in {{COLOR}}, a canvas backpack with no logos. One approved reference. An actor in a role, not a client.

=== LOOK BIBLE (for the generated shots, matched to the real material) ===

Warm natural light, golden hour or early morning, a palette taken from the real destination photos ({{PALETTE}}), soft grain, natural saturation. The grade of every shot is matched to the hero real photo (lumetri.applyMatch). Never: legible signage, passports and tickets in close-up (text!), aircraft of recognizable airlines.

=== STORYBOARD 60 s (total = 60.0 s) ===

ACT I: LONGING (0.0–20.0)

- 1) 0.0–2.5 G close-up: the traveler on a city bus, rain behind a fogged window (no reflections), the gaze drifts. VO1.
- 2) 2.5–5.0 R a single real photo of the destination "flashes" like a thought (push-in 100→110 %).
- 3) 5.0–8.0 G top-down: the backpack fills up (things already inside on the cut).
- 4) 8.0–11.0 G medium: the traveler closes the apartment door, light from the hallway.
- 5) 11.0–14.0 G macro: a hand on the train window, landscape in bokeh.
- 6) 14.0–17.0 R a wide shot of the road toward the destination (real material).
- 7) 17.0–20.0 G POV: a look through the train window, the light flickers.

ACT II: ARRIVAL (20.0–42.0), re-hook: VO "{{REHOOK_2}}"

- 8) 20.0–23.0 R real footage of the arrival (street, harbor, square).
- 9) 23.0–26.0 G medium: the traveler pauses, a smile that arrives late.
- 10) 26.0–29.0 R a real photo of the hotel, parallax from cut-out layers.
- 11) 29.0–32.0 R the real room, slow dolly.
- 12) 32.0–35.0 G close-up: hands around a cup on a terrace (background unrecognizable).
- 13) 35.0–38.0 R SIGNATURE: real footage of the finest view (sunset), slow push-in.
- 14) 38.0–42.0 R/G a real shot of local food or a market + G hands pick up one item.

ACT III: STILLNESS (42.0–60.0), re-hook: VO "{{REHOOK_3}}"

- 15) 42.0–46.0 R a calm wide real shot (sea, mountain), ambience only, no music for 1.5 s.
- 16) 46.0–50.0 G the traveler's silhouette at sunset, backlight (no recognizable background).
- 17) 50.0–54.0 R a montage of 3 real shots at ~1.33 s each (the music builds).
- 18) 54.0–56.5 R the best real photo + the logo comes in.
- 19) 56.5–60.0 end card: logo, "{{OFFER}}", "{{CTA}}".

(G = generated, R = real material.) 15 s 9:16 cutdown: 1, 2, 9, 13, 16, 19, every shot reframed for vertical.

=== NARRATION (about 120 words max, air in act III) ===

A warm storytelling voice; the agent writes the text from my facts, never promises we do not offer ("the best beach in the world": no).

=== SOUND, DELIVERY, CHECK ===

Music: cinematic ambient, 76 BPM, quieter in act III, peak on shot 18. SFX: rain, train, sea, footstep.
putovanja_commercial_60s_1920x1080.mp4, putovanja_commercial_15s_1080x1920.mp4; poster; SOURCES.md with every real shot and its license; commercial.md, prompts.md.
Check: no generated shot shows a real location; the same traveler; a single unified grade; the three re-hooks in place; in the summary, a G/R table per shot and the AI labels.

### AI generator prompt

*Key frame, shot 12:*

```text
Image 1 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; same hands, skin tone and linen shirt cuff in {{SHIRT_COLOR}}. Image 2 = real destination photo, for color and light only (do not reproduce its location). Scene: {{LOOK_BIBLE}}.
Close-up: two hands wrapped around a small ceramic cup on a weathered wooden terrace table, early morning sun low from the right, steam rising, the background a soft warm blur with no recognizable landmark. Palette taken from Image 2, natural saturation, fine grain, horizontal 16:9. No text or logos anywhere, two well-formed hands, no reflections.
```

*Motion, shot 9 (3 s):*

```text
The traveler, already standing still in the street, lets the backpack strap slide a little on their shoulder, breathes in, and a slow smile breaks late as their eyes move across something off-camera to the right. Camera: medium shot, one gentle handheld-feel drift to the left. Unhurried pace. Audio: distant street ambience, a few birds, no music. Face clear and natural, two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- The more real destination material, the more honest and stronger the film: the generated shots are only the "connective tissue".
- Ask the agent to match the grade of everything to one real hero photo.
- The 15 s cutdown is not a shortened film but a new vertical story from the same shots.
