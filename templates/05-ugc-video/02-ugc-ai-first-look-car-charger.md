---
name: AI presenter first look — magnetic car charger (20 s)
category: UGC video
description: A fictional AI presenter shows what a gadget is built to do, with no claimed experience; pick it for tech or car accessories when you have no creator or want to test a script cheaply first.
skills: ugc-video, storyboard, video-prompts, promo-video, typography
plan_first: false
---
Make a UGC "first look" (skill ugc-video, path: AI presenter, mode: review → first look) for {{PRODUCT}} (a magnetic car mount-charger) by {{BRAND}}. The presenter shows and explains what the product is made to do, from my facts; they never claim experience.

=== FORBIDDEN FOR THE PRESENTER ===

"I've been using this…", "my car", "best purchase", ratings, stars, review counts, results they could not have had. Allowed: "here's how it works", "this is {{PRODUCT}}", "look how it holds", whatever is visible in the shot.

Label: AI-generated content on the platform + a small "AI presenter" tag in the corner wherever the platform or the law requires it.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- product/ drzac-front.jpg, drzac-3-4.jpg, sa-telefonom.jpg, kabl.jpg, packshot.png · facts.md: power {{WATTS}} W, compatibility {{COMPATIBILITY}}, CTA "{{CTA}}"

=== PRESENTER ===

A fictional adult who does not resemble any real person: {{AGE}}, {{DESCRIPTION}}, plain hoodie with no text. Front-camera selfie at arm's length, daylight through the windshield, sensor noise, real skin, empty hands in the reference. One reference image; I generate it, you approve it, and it goes into every still and clip. Setting: the driver's seat of a parked car (no logo on the steering wheel, no screens showing content).

=== PRODUCT LOCK ===

As in the ai-commercial skill: one description, unchanged in every prompt; the real photo as the reference; the words on the product never go in the prompt; the logo only by compositing from the packshot. The phone in the mount: generic, screen off.

=== BEATS 20 s (total = 20.0 s) ===

- 1) 0.0–2.5 selfie, face mid-sentence: "{{HOOK_A}}" / B: "{{HOOK_B}}". Hook text on screen from frame 1.
- 2) 2.5–5.0 holds the mount toward the camera and turns it (one movement). "This is {{PRODUCT}}."
- 3) 5.0–8.0 TEST (cut to the end state): the phone is already against the mount, the presenter lets go, the phone stays. "{{WHAT_IT_DOES}}."
- 4) 8.0–10.5 close-up: the mount with the phone on the air vent, slight car vibration.
- 5) 10.5–13.5 the presenter points at the cable / charging light: "{{FACT_2}}."
- 6) 13.5–16.0 concession stated as a fact: "{{LIMITATION}}" (e.g. it needs a phone with a magnetic case).
- 7) 16.0–18.0 a reason to try it (not a verdict): "{{REASON_TO_TRY}}."
- 8) 18.0–20.0 CTA: product + "{{CTA}}" + small logo.

Speech at ~2.3 words/s, each segment within the seconds of its own clip. On camera only if my tool does lip sync; otherwise narration (voice-over) and the presenter's lips don't move in those shots.

=== PROMPTS ===

Storyboard (one still per shot, look: "phone video in a real car"), stills corrected and approved, then motion prompts (video-prompts): image-to-video, 2–3 takes per shot, one model; everything in prompts.md.

=== EDIT ===

Jump cuts, punch-in to 112 % on "{{KEY_WORD}}", word-by-word captions, b-roll from shot 4 over the end of shot 5, no music or a very quiet beat. One sequence per hook.

=== DELIVERY, CHECK ===

drzac_ugc-review_20s_hookA_1080x1920.mp4, _hookB_; poster; prezenter.png; prompts.md; ugc.md.

Check: the same presenter in every shot; the mount the same shape and color; not a single sentence of experience; AI label noted; never three hands (a selfie leaves only one hand free!).

### AI generator prompt

*Key frame, shot 1 (hook):*
```text
Image 1 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; same face, hair and plain hoodie with no text. Image 2 = real product photo of {{PRODUCT}} (exact shape and color).
Front-camera selfie at arm's length from the driver's seat of a parked car, daylight through the windshield, natural sensor grain, real skin texture; the presenter mid-sentence, eyebrows raised, holding {{PRODUCT}} up beside their face with the free hand (the other hand holds the phone, out of frame). Steering wheel plain with no logo, dashboard screens off. Vertical 9:16. No text or logos anywhere, no mirror showing the presenter, one visible well-formed hand.
```
*Motion, shot 3 (test, 3 s):*
```text
The phone is already resting on the mount; the presenter's hand opens and pulls away slowly, the phone stays firmly in place, and the presenter glances from the phone to the lens with a small satisfied nod. Camera: the presenter's own selfie camera, small natural shake. Real-time pace. Audio: quiet parked-car interior, phone-mic sound; the presenter says on camera "{{LINE_SHOT_3}}" (only if the tool renders lip sync, otherwise no speech); no music. Face clear and natural, two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Use the AI path to test 2–3 scripts cheaply; give the winning script to a real creator later.
- The "test" always starts in the end state (phone already on the mount): pressing it on and the click don't generate well.
- Write the concession as a fact from the spec sheet; that is the only "honest" voice an AI presenter is allowed to have.
