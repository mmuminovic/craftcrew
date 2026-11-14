---
name: AI presenter "3 things it does" — fintech app (30 s)
category: UGC video
description: A fictional AI presenter explains three features of an app with real demo-account screen recordings as cutaways; for apps, SaaS and services, framed as "3 things it does", never "3 reasons I love it".
skills: ugc-video, storyboard, video-prompts, broll-cutaways, typography, voice-over
plan_first: false
---
Make a UGC "3 things {{APP}} does" (skill ugc-video, path: AI presenter, mode: review → first look) for {{APP}} ({{CATEGORY}}). The presenter shows and explains the features; they never say they use them. Everything on the phone screen is REAL screen recordings (demo account), as cutaways over the presenter, never generated screens. The title is "3 things it does", not "3 reasons why I love it".

=== MATERIAL ===

- screen/ rec-{{FEATURE_1}}.mp4, rec-{{FEATURE_2}}.mp4, rec-{{FEATURE_3}}.mp4 (demo data) · brand/ app-icon.png · facts.md: features, price, CTA "{{CTA}}", legal disclaimer "{{DISCLAIMER}}"

=== PRESENTER ===

A fictional adult who does not resemble any real person: {{DESCRIPTION}}, plain shirt with no text; an apartment, sitting on a sofa by the window; selfie at arm's length. One reference. The phone in hand is generic, its screen turned away from the camera.

=== BEATS 30 s (total = 30.0 s) ===

- 1) 0.0–3.0 selfie, mid-sentence: "{{HOOK}}" (e.g. "Three things this app does for your budget."). Text: "3 things".
- 2) 3.0–5.0 the presenter lifts the phone (screen away from camera): "First."
- 3) 5.0–10.0 "1" on screen: cutaway rec-{{FEATURE_1}} 3.5 s + back to the face 1.5 s: "{{EXPLANATION_1}}".
- 4) 10.0–16.0 "2": face 1.5 s ("Second.") → cutaway rec-{{FEATURE_2}} 3.0 s → face 1.5 s.
- 5) 16.0–22.5 "3": face 1.0 s → cutaway rec-{{FEATURE_3}} 3.5 s → face 2.0 s (re-hook: "and this third one is…").
- 6) 22.5–26.5 face: a fact about the price/free trial from facts.md.
- 7) 26.5–30.0 CTA: app icon + "{{CTA}}" + disclaimer.

~65 words of speech, ~2.2 words/s; each part in its own clip; lip sync or VO.

=== EDIT ===

Cutaways per the broll-cutaways rules (on the noun, between words, hook and price on the face). Screen in a phone frame (rounded corners, shadow) or fullscreen. Numbers "1/2/3" in one style. Captions. No music, or quiet.

=== DELIVERY, CHECK ===

app_ugc-review_30s_1080x1920.mp4, _1080x1350.mp4; poster; prompts.md; ugc.md.

Check: not a single "I use it" or "I saved"; not a single generated screen; demo amounts obviously made up; disclaimer readable; AI label.

### AI generator prompt

*Key frame, shot 1 (hook):*
```text
Image 1 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; same face, hair and plain shirt.
Front-camera selfie at arm's length on a sofa by a window, soft daylight from the left, real skin, natural sensor grain; the presenter leans slightly toward the lens mid-sentence, three fingers of the free hand raised. Vertical 9:16. No text or logos anywhere, no phone visible in frame, no mirrors, one visible well-formed hand.
```
*Motion, shot 2 (2 s):*
```text
The presenter lifts a plain phone into frame with the free hand, its screen turned away from the camera, and says on camera "{{LINE_SHOT_2}}" with a quick confident nod. Camera: selfie at arm's length, small natural shake. Upbeat pace. Audio: quiet apartment room tone, phone-mic voice, no music. Face clear and natural, two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Record 3 short screen recordings (4–5 s each, one feature each, no wandering mouse).
- "3 things it does" is honest for an AI presenter; "3 reasons why I love it" is not.
- The same pattern works for SaaS, an education platform or an online store (3 product categories).
