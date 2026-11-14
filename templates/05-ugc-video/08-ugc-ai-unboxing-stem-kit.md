---
name: AI unboxing — educational STEM kit, no children (25 s)
category: UGC video
description: An adult AI presenter unboxes a kids' product when the packaging must be shown and children are never generated; for toys, educational kits and books, with a cut from closed to open.
skills: ugc-video, storyboard, video-prompts, ai-commercial, typography
plan_first: false
---
Make a UGC unboxing (skill ugc-video, path: AI presenter, mode: unboxing) for {{KIT}} by {{BRAND}} (a STEM kit for ages {{AGE_RANGE}}+). The presenter is a fictional adult; no generated children or children's hands appear in frame. The reaction is acted in an ad, so it stays a reaction to what is visible ("look how many parts"), never a claim of experience ("my son loves it" is a NO).

=== MATERIAL ===

- paket/ kutija-zatvorena.jpg (the real packaging), kutija-otvorena-odozgo.jpg, dijelovi.jpg, uputstvo-naslovna.jpg · facts.md: number of experiments {{EXPERIMENT_COUNT}}, age range, certificate {{CERTIFICATE}}, CTA "{{CTA}}"
- No photo of the packaging? Then a plain unbranded cardboard shipping box.

=== PRESENTER ===

Fictional, does not resemble any real person: {{DESCRIPTION}}, plain sweater with no text; a real living room, a table by the window, afternoon light. One reference. No selfie: the phone is on a tripod (she needs both hands).

=== BEATS 25 s (total = 25.0 s) ===

- 1) 0.0–3.0 medium: the closed box on the table, the presenter beside it, says the hook. Text: "{{HOOK}}". Nothing from inside the box is visible.
- 2) 3.0–5.0 close-up: palms on the lid (still closed).
- 3) 5.0–8.0 CUT TO THE STATE: the box already open, top-down, parts in their compartments (packaging and print composited from the photo).
- 4) 8.0–10.5 she lifts one part (test tube/magnet) toward the camera, holds it for 2 s.
- 5) 10.5–12.5 reaction: her eyes widen at a detail she sees ("there's even {{DETAIL}}").
- 6) 12.5–15.0 she lifts the cover page of the instructions (the pages are not read; composite the cover if needed).
- 7) 15.0–20.0 WHAT IT DOES: one simple experiment in its end state (e.g. a color changes in a glass), close-up, then her face.
- 8) 20.0–23.0 facts as text: "{{EXPERIMENT_COUNT}} experiments · {{AGE_RANGE}}+ · {{CERTIFICATE}}".
- 9) 23.0–25.0 CTA: packshot of the box + "{{CTA}}".

Tearing tape and opening the lid are never generated: closed → cut → open; the closed box never appears again after shot 3.

=== SPEECH, EDIT, DELIVERY ===

~45 words, warm, calm; lip sync or VO. Captions; punch-in on the reaction; a quiet upbeat beat.

stem_ugc-unboxing_25s_1080x1920.mp4; poster; prompts.md; ugc.md.

=== CHECK ===

No children; packaging = the photo (not a single generated letter); the experiment shown only as it really looks (check with me); age range and certificate from facts.md; AI label.

### AI generator prompt

*Key frame, shot 3 (opened, top-down):*
```text
Image 1 = real top-down photo of the opened {{KIT}} box with its compartments and parts (exact layout, colors, part shapes). Look: phone video on a tripod over a real wooden table by a window, soft afternoon light, natural grain.
Straight top-down: the opened box fills the center of the frame, parts sitting in their compartments exactly as in Image 1, the lid leaning beside it, the presenter's two hands resting at the edges of the box. Vertical 9:16. No children, no text or letters on the box or parts (print areas plain for compositing), no logos, two well-formed hands.
```
*Motion, shot 7 (result, 2.5 s of the 5 s beat):*
```text
In the small glass the clear liquid is already mixed; its color shifts slowly from pale yellow to deep blue, swirling once. Camera: locked off close-up, a slight push-in. Calm, wondering pace. Audio: a faint fizz, quiet living room tone, no music. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Provide a top-down photo of the open box: without it the model invents parts and compartments.
- Show the experiment in shot 7 only if the kit really works that way; ideally film it on your phone in 30 s.
- Children in an ad only with real footage and the parents' written consent, never generated.
