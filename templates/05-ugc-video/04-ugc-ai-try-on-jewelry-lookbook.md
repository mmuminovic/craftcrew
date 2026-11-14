---
name: AI try-on lookbook — earrings and necklace (15 s)
category: UGC video
description: A quick lookbook with a fictional AI presenter already wearing small pieces (jewelry, watches, glasses, accessories); no shoot needed and no claims about comfort or wear.
skills: ugc-video, storyboard, video-prompts, ai-commercial, typography
plan_first: false
---
Make a short UGC try-on (skill ugc-video, path: AI presenter, mode: try-on) for {{JEWELRY_A}} and {{JEWELRY_B}} by {{BRAND}}. Small pieces, so the presenter is already wearing them from the first shot and reacts (per the skill). The generated body shows the look, not proof of how it wears: no sentence about how it feels to wear, how light or comfortable it is. State in the summary that the wearing is illustrative.

=== MATERIAL ===

- nakit-a/ front.jpg, profil.jpg, makro-kopca.jpg · nakit-b/ the same · packshot/ · facts.md: metal {{METAL}} (per the certificate), chain length {{CM}} cm, price {{PRICE}}, CTA "{{CTA}}"

=== PRESENTER ===

A fictional adult who does not resemble any real person: {{DESCRIPTION}}, hair tucked behind the ear (so the earrings show), plain crew-neck top with no text. Selfie at arm's length in a real room, daylight from a window on the left, real skin, sensor noise. One reference.

=== JEWELRY RULES ===

Every piece identical to the photos: shape, number of links, stones, metal color. A take with an altered design is rejected. Clasps, fastening and putting it on are never generated: the piece is already on her at the cut. No mirrors.

=== BEATS 15 s (total = 15.0 s) ===

- 1) 0.0–2.0 selfie, already wearing {{JEWELRY_A}}, turns her head to the left, the light catches the earring. Hook text "{{HOOK}}". Speech: "{{HOOK_LINE}}" (e.g. "Two combinations for {{OCCASION}}.")
- 2) 2.0–4.5 detail: profile, the earring backlit, her hair moves.
- 3) 4.5–6.5 the presenter looks up at the camera and smiles (a reaction to what is visible: "look how it catches the light").
- 4) 6.5–9.0 CUT: already wearing {{JEWELRY_B}} (necklace), her hand touches the pendant (one movement, no clasp).
- 5) 9.0–11.5 macro: the pendant on the skin, light glides across it.
- 6) 11.5–13.0 facts as text: "{{METAL}} · {{CM}} cm" (only from facts.md).
- 7) 13.0–15.0 CTA: packshot of both pieces + "{{CTA}}".

About 15 words of speech in total; on-screen text carries the rest.

=== COMPOSITE AND EDIT ===

If the jewelry has a visible hallmark or logo: composite it from the packshot in PhotoCraft (ai-commercial, Build step 2). Captions, punch-ins on the details, a quiet acoustic beat at 96 BPM.

=== DELIVERY, CHECK ===

nakit_ugc-tryon_15s_1080x1920.mp4, _1080x1350.mp4; poster; prompts.md.

Check: jewelry design (eyedropper color and shape) = the photo; the same face; not a single sentence of experience or comfort; AI label noted.

### AI generator prompt

*Key frame, shot 2 (detail):*
```text
Image 1 = real photo of {{EARRING}} in profile (exact shape, number of links, stones, metal color). Image 2 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; same face, hair tucked behind the ear, plain crew-neck top.
Close-up profile of the presenter's ear and jawline, the earring hanging naturally, a soft daylight window behind her catching the metal with a small highlight, real skin texture, phone-video look with natural grain. Vertical 9:16. No text or logos, no mirrors, no other jewelry.
```
*Motion, shot 2 (2.5 s):*
```text
She turns her head slowly a few degrees toward the window; the earring swings gently and catches the light twice, a loose strand of hair drifts across her cheek. Camera: handheld phone feel, a slight push-in toward the earring. Calm pace. Audio: quiet room tone, a soft breath, no speech, no music. The earring keeps its exact design in every frame. Face clear and natural. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- A macro photo of the jewelry from the side (not only the front) stops the model from "inventing" the back.
- Keep the speech short and the facts on screen: an AI face should talk less and show more.
- For glasses the same pattern, but no backlight through the lenses (the reflections break).
