---
name: Expert talking head with tips – nutritionist (45 s, 9:16)
category: B-roll
description: An expert talks to camera (nutrition, fitness, finance, law, beauty) and the video is just a face; adds problem and solution cutaways over a locked 45 s 9:16 base.
skills: broll-cutaways, video-prompts, typography
plan_first: false
---
Add b-roll cutaways (skill broll-cutaways) over my finished talking-head video. Do not change the base.

=== BASE VIDEO ===

{{MATERIAL_FOLDER}}/base/savjeti_45s_clean.mp4: {{NAME}} ({{PROFESSION}}) talks about "{{TOPIC}}" (e.g. 3 breakfast mistakes), 1080x1920, 30 fps, WITHOUT burned-in captions (if I only have a captioned version, tell me and stop). Approved, picture locked.

Transcript: generate it in FilmCraft (transcript.generate, language {{LANGUAGE}}); if no speech model is available, use my {{SRT}}.

=== WHERE THE CUTAWAYS GO ===

Plan in cutaways.md; show it to me BEFORE placing anything. Roughly (tie each one to exact words from the transcript and quote them):

- the first ~3 s (hook) stay on the face, no exceptions;
- every "mistake" = one problem cutaway (e.g. "sugary cereal" → bowl of cereal from above, 1.2 s) + one solution cutaway ("eggs and vegetables" → plate, 1.5 s);
- numbers ("20 grams of protein") and recommendations stay on the face;
- the last sentence and the call to follow the profile stay on the face.

Target: 10–14 cutaways, 35–45 % coverage; at least 1 s of face between any two.

=== B-ROLL SOURCES (in this order) ===

1. My footage: {{MATERIAL_FOLDER}}/broll/ (food she prepared, the kitchen, her at the market; if something is missing, ask me).
2. Free stock video only for general shots of food and ingredients: fetch_file with source and license, logged in SOURCES.md; never stock faces or another person's hands.
3. Generated clips (my AI tool): at most 3, food only with no people, silent, each ~1 s longer than its window; write the prompts (video-prompts) only once I approve the plan.

=== PLACEMENT ===

Base on V1/A1, lock both. Cutaways on V2 as overwrite, no audio, fillFrame (reframe on the subject, never stretched or letterboxed), color matched to the base (lumetri.applyMatch to a face frame), stills get a push-in 100→108 %. Straight cuts, no dissolves.

Captions last, above everything: transcript.createCaptions, 1–2 lines, font from typography, anchor bottom, above the platform buttons.

=== DELIVERY ===

savjeti_broll_45s_1080x1920.mp4 (captions burned in), savjeti_broll_45s_preview.mp4 (half resolution, first), cutaways.md, SOURCES.md, project saved. Offer 2 variants (fewer cutaways; a different shot on one claim).

=== CHECK ===

Final duration = base duration to the frame (sequence.inspect + export). V1/A1 untouched. A frame from the middle of every cutaway and of every return to the face. No cutaway starts mid-word. At the end, a table: window, quoted words, shot, source, coverage in %.

### AI generator prompt

*(cutaway with no people)*

*Key frame, cutaway "sugary cereal":*
```text
Look matched to the base video: soft daylight from a window on the left, warm-neutral home kitchen tones, natural phone-video grain. Straight top-down close-up of a white ceramic bowl of brightly colored sugary cereal rings with milk, on a light wooden table, a spoon resting at the rim. Vertical 9:16. No people, no hands, no text, packaging or logos anywhere, no reflections.
```
*Motion, cutaway (2.5 s, a little longer than the 1.2 s window, silent):*
```text
Milk slowly soaks into the cereal and a few rings drift and turn on the surface. Camera: top-down, one slow push-in. Calm pace. Audio: none, silent clip. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Shoot 15 minutes of your own food shots in advance (top-down, close-up, 5 s each): they make the best cutaways.
- Ask for the plan (cutaways.md) before placement; that is when changing your mind is cheap.
- Supply a version of the base without captions: captions always go on last, over the cutaways.
