---
name: AI presenter UGC – same-person or no-people cutaways (20 s)
category: B-roll
description: The base is an AI presenter video (from the UGC templates) that needs b-roll, under a strict rule that no "new" person ever appears in a cutaway; 20 s, 9:16.
skills: broll-cutaways, video-prompts, ai-commercial, typography
plan_first: false
---
Add cutaways (skill broll-cutaways) over the finished AI-presenter video base/ai_presenter_20s.mp4 (1080x1920, 30 fps, approved). Every cutaway is either the product/space with NO people, or the SAME presenter (frames from the base as reference). Never anyone else's hands or skin.

=== BASE AND TRANSCRIPT ===

No captions. Transcript from FilmCraft (or my {{SRT}} from the narration).

=== WHERE THE CUTAWAYS GO ===

- 0–2.5 s hook: face.
- product name → product close-up (generated, no people).
- "here's how it works" / an action → the same presenter's hands (generated, reference = 2 frames from the base: face and hands, same clothing).
- "{{FACT}}" → the product in use with no people, or on the face if there is no clean shot.
- CTA on the face.

4–5 cutaways, 35–45 %.

=== GENERATED CLIPS ===

Only once I approve cutaways.md: for each window a still prompt + a motion prompt (video-prompts), clip ~1 s longer than the window, silent, the same model as the base, the same look (phone video in the same room, same light). References in order: Image 1 = real product photo, Image 2 = presenter frame from the base (face), Image 3 = frame from the base showing the hands. Label composited from the packshot.

=== PLACEMENT, DELIVERY, CHECK ===

V2 overwrite, color matched to a base frame, captions last.

ai_presenter_broll_20s_1080x1920.mp4, preview, cutaways.md, prompts.md.

Check: exactly 20 s; hands in the cutaway = the presenter's hands (skin, sleeve, jewelry); product = the photo; the AI label still applies to the whole video.

### AI generator prompt

*Key frame, cutaway "presenter's hands with product":*
```text
Image 1 = real product photo of {{PRODUCT}} (exact shape, colors). Image 2 = frame from the base video showing the presenter's face (a fictional, non-identifiable person, not resembling any real individual). Image 3 = frame from the base video showing the presenter's hands and sleeves: keep the same skin tone, sleeve color and fabric exactly. Look: the same phone-video room and light as in Image 2.
Close-up from above: the same presenter's two hands holding {{PRODUCT}} at chest height over the same table seen in the base, soft window light from the left, natural grain. Vertical 9:16. No other people, no text or logos except the product's own label area (plain for compositing), two well-formed hands, no mirrors.
```
*Motion, cutaway (2.5 s, silent):*
```text
The hands tilt {{PRODUCT}} slowly toward the window so the light slides across it, then hold still. Camera: handheld phone feel, one small push-in. Calm pace. Audio: none, silent clip. The hands keep the same sleeves and skin tone; {{PRODUCT}} keeps its exact shape. Two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Send the agent two clean frames from the base (face and hands): it is the only reliable way to keep the hands the same.
- When you cannot guarantee the same hands, take a cutaway with no people; the agent will suggest exactly that.
- Same model and same room as the base, otherwise the cutaway "reads" as a different video.
