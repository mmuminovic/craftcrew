---
name: Narrated app demo with real-world b-roll (40 s, 9:16)
category: B-roll
description: The base is an app screen recording with narration (voice-over or your own voice) and no face, and it needs "air" between screens; situation cutaways with no people.
skills: broll-cutaways, voice-over, video-prompts, typography
plan_first: false
---
Add cutaways (skill broll-cutaways) over my demo video for the app {{APP}}: the base is a screen recording inside a phone frame + narration. There is no face here, so the "on the face" rule means "on the app screen": the hook, the features being shown, the price and the CTA stay on the screen.

=== BASE AND TIMINGS ===

base/app_demo_40s.mp4 (1080x1920, 30 fps, no captions) + narration {{MATERIAL_FOLDER}}/vo/app_vo.srt (timings per sentence; cut on sentence boundaries or on a pause you can hear).

=== WHERE THE CUTAWAYS GO ===

A cutaway shows the SITUATION the voice is talking about, never a different feature:

- "when you're rushing to work" → a street in the morning rush with no recognizable faces (stock) or generated with no people;
- "at home in the evening" → a living room with a lamp, a phone on the table face down;
- "{{PLACE_OF_USE}}" → that place, with no people;
- every sentence that names a feature → the screen (base), no cutaway.

5–7 cutaways, 25–35 % (the screen is the main proof).

People: there is no person in this base, so there are no people in the cutaways (or they are so distant and blurred that they are not a person in the shot); never hands on a generated phone.

=== B-ROLL SOURCES ===

My footage of the city/surroundings (broll/) → licensed stock (general scenes) → generated (no people, phone with a dark screen).

=== DELIVERY, CHECK ===

app_demo_broll_40s_1080x1920.mp4, preview, cutaways.md, SOURCES.md. Captions from app_vo.srt over everything.

Check: 40 s; no cutaway over a feature name; no generated screen with content; captions = narration.

### AI generator prompt

*Key frame, cutaway "evening at home":*
```text
Look matched to the base: warm evening tones, soft lamp light, gentle contrast, fine grain. A cozy living room at night: a plain generic smartphone lying face down on a wooden coffee table next to a mug, a floor lamp glowing in the corner, a knitted blanket on the sofa. Vertical 9:16. No people, no text, screens or logos anywhere, no reflections.
```
*Motion, cutaway (2.5 s, silent):*
```text
Steam rises softly from the mug; the lamp light stays steady. Camera: one slow push-in toward the phone on the table. Calm pace. Audio: none, silent clip. The phone stays face down. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Give the agent the narration .srt: per-sentence timings are more accurate than a transcript of a synthetic voice.
- Situation cutaways give the demo "life" without fake users on screen.
- Never hands on a generated phone: if you need to show use, film your own hands on a real phone.
