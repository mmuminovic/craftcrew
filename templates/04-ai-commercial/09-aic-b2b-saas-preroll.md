---
name: B2B SaaS YouTube pre-roll, brand before Skip (30 s + 15 s)
category: AI commercial
description: SaaS, team tools or B2B services; a 16:9 pre-roll where the brand must land in the first 5 s, conceptual chaos-to-order metaphor with real UI recordings, plus 1:1 for LinkedIn.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, promo-video
plan_first: false
---
Make a 30 s AI pre-roll (skill ai-commercial) for {{SAAS}} ({{WHAT_IT_DOES}}). Angle: conceptual + problem→product: the chaos of teamwork shown as a metaphor (blank sticky notes floating around a desk), then order in the real interface. The actor plays a team lead; not a real client and not giving a testimonial. The brand and the problem must be clear by second 5.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `ui/` rec-board.mp4, rec-automation.mp4, rec-dashboard.mp4 (1920x1080, 30 fps, a demo workspace with no real client names)
- `brand/` logo.svg, brand.json · `facts.md`: 3 features, free trial {{TRIAL}}, CTA "{{CTA}}", URL {{URL}}

Figures (e.g. "X teams") only if they are in facts.md with a source; otherwise there are none.

=== CHARACTER AND LOOK BIBLE ===

A fictional adult who does not resemble anyone real: {{DESCRIPTION}}, a plain {{COLOR}} sweater with no lettering; one approved reference. Colleagues only as soft out-of-focus silhouettes.
A modern office, concrete and light wood, large windows on the left (soft daylight, ~5000 K), fill from white walls, the brand accent color {{BRAND_COLOR}} on the sticky notes. Sticky notes are always BLANK. Laptop screens: matte black or a composite of the real UI. Cool-neutral grade, medium contrast.

=== SHOT LIST 30 s (total = 30.0 s) ===

- 1) 0.0–2.0 medium: the team lead in front of a board full of blank sticky notes, one falls off (hook). VO1 at 0.2 s.
- 2) 2.0–4.5 wide: the office, busy silhouettes; logo small in the corner 3.0–4.5 s (brand before the skip).
- 3) 4.5–7.0 conceptual: sticky notes float in the air around the desk, slow camera orbit.
- 4) 7.0–9.5 medium: a laptop on the desk, the real UI (rec-board) composited on the screen, push-in.
- 5) 9.5–13.0 fullscreen rec-board ({{IN}} → {{OUT}}): the sticky notes become columns.
- 6) 13.0–15.5 SIGNATURE MATCH CUT: floating sticky notes (generated) → the same layout as the columns in the UI (design the still from a frame of rec-board).
- 7) 15.5–18.5 fullscreen rec-automation.
- 8) 18.5–21.0 medium: the team at the table, the lead nods, laptop closed.
- 9) 21.0–23.5 wide: the office at dusk, the lead leaves on time.
- 10) 23.5–26.0 fullscreen rec-dashboard.
- 11) 26.0–28.0 logo animation on the brand color (EffectCraft).
- 12) 28.0–30.0 end card: "{{CTA}}" + {{URL}} + {{TRIAL}}.

15 s cut: 1 (1.5) · 2 (2.0, logo) · 6 (2.5) · 5 (3.0) · 7 (2.0) · 11+12 (4.0).

=== NARRATION (≈ 2.3 words/s, about 65 words max) ===

A confident, warm business voice. VO1 "{{PROBLEM_IN_FIVE_WORDS}}" · VO2 (4.5–9.5) "{{BRAND}} {{WHAT_IT_DOES_SHORT}}." · VO3 (13.0–18.5) "{{FEATURE_1}}. {{FEATURE_2}}." · VO4 (21.0–26.0) "{{TEAM_BENEFIT}}." · VO5 (26.0–28.0) "{{CTA}}." VO1 first, as a test.

=== SOUND, DELIVERY ===

Music: optimistic minimal synth-pop, 108 BPM, peak on the logo. SFX: a sticky note falling (1), paper rustling in the orbit (3).
saas_commercial_30s_1920x1080.mp4, saas_commercial_15s_1920x1080.mp4, saas_commercial_30s_1080x1080.mp4 (reframed); poster; stills; WAV + .srt; commercial.md, prompts.md; projects.

=== CHECK ===

Logo visible before 5.0 s; not a single sticky note with letters; UI only from real recordings; the composite on the laptop does not slide; no figure without a source; the 1:1 version keeps the UI and the face whole (not cropped).

### AI generator prompt

*Key frame, shot 3 (conceptual):*

```text
Image 1 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; same face, hair and plain {{SWEATER_COLOR}} sweater. Scene: {{LOOK_BIBLE}}.
Medium-wide: she sits at a light wood desk, looking up calmly, while dozens of blank square sticky notes in {{BRAND_COLOR}} and white hang motionless in the air around her at different depths, soft daylight from large windows on the left, colleagues as soft out-of-focus silhouettes behind. Cool-neutral grade, medium contrast, horizontal 16:9. Every sticky note completely blank; no text, letters, numbers or logos anywhere; the laptop closed; two well-formed hands.
```

*Motion, shot 3 (2.5 s):*

```text
The sticky notes drift very slowly in a gentle circular current around the desk; she follows one with her eyes and lets out a short, amused breath. Camera: one slow orbit of about 15° around her, steady. Calm, controlled pace. Audio: a soft rustle of paper in the air, quiet office ambience, no music. Every note stays blank. Face clear and natural, two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Give the agent a frame from rec-board for the still of shot 6: the match cut only works when the generated layout resembles the real UI.
- The logo in the first 5 s is not optional for a pre-roll: the agent checks it with a frame at 4.0 s.
- For fintech/B2B finance, add the legal disclaimer to the end card and remove every figure without a source.
