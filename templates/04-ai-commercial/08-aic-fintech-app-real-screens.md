---
name: Fintech app life-benefit spot with real screens (20 s)
category: AI commercial
description: Mobile apps (fintech, savings, budgeting, banking) where screens must never be generated; AI shots show the benefit in life, every screen is a composite of real recordings.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: false
---
Make a 20 s AI commercial (skill ai-commercial) for the {{APP}} app ({{CATEGORY}}, e.g. budgeting and savings). The generated shots show the benefit in the life of a fictional character; everything on the phone screen comes from REAL recordings of the app, composited in EffectCraft. Not a single screen is generated. Narration: yes.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `screen/` rec-01-{{FEATURE_1}}.mp4, rec-02-{{FEATURE_2}}.mp4 (1206x2622 or similar, 30 fps, a demo account with fictional data), screenshots/*.png
- `brand/` app-icon.png, logo.svg, brand.json
- `facts.md`: what the app does (existing features only), price/free, CTA "{{CTA}}", regulatory disclaimer "{{LEGAL_DISCLAIMER}}" (e.g. who the issuer is, risk)

Demo data on screen must not look like a real user's result; no amounts like "I saved 2,000 KM".

=== CHARACTER ===

A fictional adult from the audience {{AUDIENCE}} who does not resemble anyone real: {{DESCRIPTION}}, a plain jacket with no lettering. One approved reference. The character is an actor in a role, not a user giving a testimonial.
The phone in generated shots: generic, no logos, screen off and matte (it gets content by composite or stays turned away from camera). A finger never "taps" on a generated screen.

=== LOOK BIBLE ===

An apartment and a café in the same neighborhood, late afternoon, soft light through a window from the left, warm neutral tones + the accent {{APP_COLOR}} (only on props: scarf, cup). Natural saturation. Never: banknotes in close-up, cards with numbers, bank logos, legible receipts.

=== SHOT LIST 20 s (total = 20.0 s) ===

- 1) 0.0–2.0 close-up: the character frowns over a pile of paper receipts with no legible text (hook). Super: "{{HOOK_SUPER}}". VO1 at 0.2 s.
- 2) 2.0–4.0 top-down: receipts scattered over the table, the phone among them, screen down.
- 3) 4.0–6.5 medium: the character turns the phone toward themselves (screen toward them, not the camera).
- 4) 6.5–9.5 SIGNATURE: match cut from the phone in hand to the fullscreen real screen recording of {{FEATURE_1}} (rec-01, in {{IN_1}} → out {{OUT_1}}).
- 5) 9.5–12.0 wide: the character in a café with a friend, relaxed, the phone on the table screen down.
- 6) 12.0–14.0 macro: the phone on the table next to a cup; composite: rec-02 corner-pinned onto the screen.
- 7) 14.0–16.5 fullscreen rec-02 {{FEATURE_2}} (in {{IN_2}} → out {{OUT_2}}).
- 8) 16.5–18.0 REAL "packshot": the app icon on the brand color, scale 85→100 %.
- 9) 18.0–20.0 end card: logo, "{{CTA}}", legal disclaimer (legible, inside the safe band).

Fullscreen screen recordings: rounded corners, a soft shadow; clean status bar.

=== NARRATION (~40 words) ===

VO1 (0.2–3.8) "{{HOOK_VO}}" · VO2 (6.5–9.5) "{{FEATURE_1_IN_ONE_SENTENCE}}" · VO3 (12.0–16.5) "{{FEATURE_2_IN_ONE_SENTENCE}}" · VO4 (16.5–18.0) "{{APP}}." Only features that exist.

=== SOUND ===

Light pop, 110 BPM, ducked under the voice, a "whoosh" on the match cut (4). SFX: rustling paper (1–2), cup (5).

=== DELIVERY ===

app_commercial_20s_1080x1920.mp4, _1080x1350.mp4; poster; EffectCraft project with the screen composites; stills; WAV + .srt; commercial.md, prompts.md.

=== CHECK ===

Not a single generated screen with content; the screen composite tracks the phone without sliding (check frame by frame); no amount that looks like a real result; the disclaimer legible for ≥ 2 s; the same character in every shot.

### AI generator prompt

*Key frame, shot 6 (for the screen composite):*

```text
Image 1 = approved presenter reference (only for continuity of the setting; the presenter is out of frame in this shot). Scene: {{LOOK_BIBLE}}.
Close-up on a café table: a plain generic smartphone with no logos lies flat, screen up, angled 20° toward camera, its screen completely matte black with no reflection, next to a ceramic cup in {{ACCENT_COLOR}}, soft window light from the left, warm neutral tones, shallow depth of field, vertical 9:16. No text, numbers, cards, banknotes or logos anywhere, no reflections on the screen.
```

*Motion, shot 6 (2 s):*

```text
Steam rises gently from the cup; the phone and the cup stay perfectly still. Camera: one slow push-in toward the phone, steady, no shake. Calm pace. Audio: soft café ambience, a faint cup clink in the distance, no music. The phone screen stays matte black and unlit throughout. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Record the screens on a demo account with "round" but obviously fictional data and no personal names.
- Ask for a matte black phone screen in the still: the agent can then paste the real recording cleanly, with no glare that "drifts".
- Get the legal disclaimer word for word from a lawyer or the regulator; the agent only places it, it does not write it.
