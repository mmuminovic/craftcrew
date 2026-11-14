---
name: Reels/TikTok app ad, 3 hooks + 6 s bumper (15 s, 9:16)
category: App ads
description: Paid and organic Instagram/TikTok ad for a mobile app, cut from real screen recordings; one shared body with three different first 3 seconds to test, plus a 6 s bumper.
skills: promo-video, ad-variants, social-formats
plan_first: false
---
Use the promo-video skill (with ad-variants and social-formats). In EffectCraft, build a 15 s vertical ad for the {{PLATFORM_OS}} app {{APP}} ({{APP_DESCRIPTION}}), in {{LANGUAGE}}, from the screen recordings in the material. Three hook variants (A, B, C) share the same body from 3.0 s to the end, plus a 6 s bumper.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `video/` {{CLIP_COUNT}} recordings from the {{DEVICE}} simulator (e.g. iPhone 18 Pro), {{WIDTH}}x{{HEIGHT}} (e.g. 1206x2622), 30 fps, H.264, no audio
- `screenshots/` {{SCREENSHOT_COUNT}} PNG, {{WIDTH}}x{{HEIGHT}} (list any crop with a different size, e.g. a cropped dial at 860x860)
- `brand/` app-icon.png, app-icon-transparent.png, fonts/{{FONT}}_400Regular.ttf, {{FONT}}_500Medium.ttf, {{FONT}}_700Bold.ttf

Colors: accent {{ACCENT_COLOR}}, background {{BACKGROUND_COLOR}}, dark {{DARK_COLOR}}, white #FFFFFF. Font: {{FONT}} (Bold headlines, Medium subheads). If EffectCraft cannot use these .ttf files, tell me and take the closest clean sans-serif.

=== FORMAT ===

One composition per variant: "{{APP}} Ad hookA/B/C", 1080x1920, 30 fps, exactly 15.0 s (450 frames). Cuts on a 120 BPM rhythm (every 0.5 / 1 / 2 s). Always set the render output path.

Safe zone for Reels and TikTok: headlines within y 250–520, everything important above y 1420, the right 140 px free of text.

=== LOOK ===

- Background {{BACKGROUND_COLOR}} with a very subtle radial gradient. The screen recording sits inside a "phone": height ~1150 px (width ~530 px), rounded corners (radius ~60 px), 14 px frame in {{DARK_COLOR}}, soft shadow (opacity ~25%, blur ~60, y +30). Phone centred, top edge at ~y 560.
- The key part of the screen ({{KEY_UI_ELEMENT}}, e.g. a countdown card, checkmarks, a counter) must sit above y 1420: when it doesn't, punch in 115–130% on that part.
- Headline {{FONT}} Bold ~78 px {{DARK_COLOR}}, centred, max 2 lines; subhead {{FONT}} Medium ~42 px {{ACCENT_COLOR}}. Text enters with slide-up + fade over 6 frames (ease-out). Phone between scenes: a fast slide with motion blur (8–10 frames). Nothing may flicker.
- The status bar in the recordings is clean (09:41); don't cover it.

=== HOOKS (0.0–3.0 s; write 2 more candidates and score all 5) ===

- A, QUESTION: video/{{HOOK_A_CLIP}}.mp4 from {{HOOK_A_IN}} s, the phone is already sliding into frame at f0; headline "{{HOOK_A_QUESTION}}" (e.g. "How long until the next prayer?"); at 1.0 s punch in 100% → 125% on {{HOOK_A_FOCUS}} (e.g. the countdown card); at 2.0 s subhead "{{HOOK_A_SUBHEAD}}".
- B, POV: video/{{HOOK_B_CLIP}}.mp4 from {{HOOK_B_IN}} s, sped up 2x; if this screen is dark, use background {{DARK_COLOR}} and a white headline: "POV: {{HOOK_B_POV}}"; at 1.5 s subhead "{{HOOK_B_SUBHEAD}}" ({{ACCENT_COLOR}}). At 3.0 s the background dissolves to {{BACKGROUND_COLOR}} (0.3 s).
- C, DEMO IN HAND: video/{{HOOK_C_CLIP}}.mp4 from {{HOOK_C_IN}} s, showing {{ITEM_1}} / {{ITEM_2}} / {{ITEM_3}} being checked off; the headline builds with each checkmark: "{{ITEM_1}} ✓" → "{{ITEM_2}} ✓" → "{{ITEM_3}} ✓" (no ✓ if {{FONT}} lacks the glyph; then an accent-colored dot); at 2.0 s "{{HOOK_C_HEADLINE}}".

=== BODY (same for A, B and C) ===

- 3.0–5.5 s {{FEATURE_1}}: video/{{FEATURE_1_CLIP}}.mp4, in 0.5 → speed up 2x, take 2.5 s. Headline "{{FEATURE_1_HEADLINE}}".
- 5.5–8.0 s {{FEATURE_2}}: video/{{FEATURE_2_CLIP}}.mp4, in 3.0, speed up 3x, 2.5 s (the counter visibly climbs). Headline "{{FEATURE_2_HEADLINE}}".
- 8.0–10.5 s {{FEATURE_3}}: screenshots/{{FEATURE_3_STILL}}.png WITHOUT the phone, ~700 px, centred, scale 70% → 100% and rotation −120° → 0° (ease-out 1.2 s), then it holds. Headline "{{FEATURE_3_HEADLINE}}".
   Do NOT use video/{{FEATURE_3_BAD_CLIP}}.mp4 ({{BAD_CLIP_REASON}}, e.g. a red "not available" error label); a video version only from video/{{FEATURE_3_GOOD_CLIP}}.mp4.
- 10.5–13.0 s {{FEATURE_4}}: video/{{FEATURE_4_CLIP}}.mp4, in 0.0, speed up 2x, 2.5 s. Headline "{{FEATURE_4_HEADLINE}}", subhead "{{FEATURE_4_SUBHEAD}}" (exactly as it reads on screen).
   Do NOT use {{AVOID_CLIP}}.mp4 between {{AVOID_IN}} and {{AVOID_OUT}} s (system rating dialog).
- 13.0–15.0 s OUTRO: background {{ACCENT_COLOR}}, app-icon (~280 px), "{{APP}}" (Bold 110 px, white), "{{CTA}}" (Medium 46 px, white, e.g. "Download free on the App Store"). The last 0.5 s static.

=== BUMPER 6 s (a separate composition, not a cut-down) ===

0.0–2.0 s hook C (checkmarks), 2.0–4.0 s {{HOOK_A_CLIP}} punch-in on {{HOOK_A_FOCUS}}, "{{BUMPER_LINE}}", 4.0–6.0 s outro as above (icon, "{{APP}}", "{{CTA}}").

=== SOUND ===

No music (I'll add it myself if needed). Cuts stay on the 120 BPM rhythm. If SoundCraft is already in the session: only soft SFX on a separate track (a quiet tick on every checkmark and on the {{FEATURE_3}} rotation, a soft whoosh on the phone transitions), also exported as a separate WAV.

=== FALLBACK SHOTS ===

If a video doesn't work: use the file in screenshots/ with the same scene name ({{FALLBACK_STILLS}}) with a gentle Ken Burns zoom 100% → 106%. A static shot is never without movement.

=== DELIVERY (everything in this task's folder) ===

1. Plan: 5 hooks with scores (table), the first 3 s shot by shot for A/B/C, the scene list with in/out → stop and wait for my approval.
2. Preview of variant A at half resolution + frames at 0.0 / 0.5 / 1.0 / 1.5 / 2.0 / 3.0 s side by side → stop.
3. Final: {{APP_SLUG}}_instagram-reel_15s_hookA_1080x1920.mp4, _hookB_, _hookC_, {{APP_SLUG}}_instagram-story_6s_bumper_1080x1920.mp4 (H.264, 30 fps); a poster PNG per variant (the strongest hook frame); {{APP_SLUG}}-ad.ecproj; variants.csv (variant, hook type, hypothesis).
4. A short summary: length of each variant, scene timings, what didn't work, which font was actually used.

Procedure: first import the material with full paths (PNG as a still, not as a sequence), build the body once, then one composition per hook that feeds into the same body. After every 2–3 scenes save a frame and check that the text and the phone are in place, that nothing is cropped and that everything important is above y 1420. At the end render, import the render back and check 3 frames (start, middle, end) and that the body starts on the same frame in all three variants.

## Going further

- Add a 3 s clip of a hand holding a real phone running {{APP}} (daylight): the "demo in hand" hook becomes far more convincing than a mockup.
- If you want sound without instruments: a short voice-over (voice-over skill, in {{LANGUAGE}}) on the hook and the outro, or an instrument-free nasheed you hold the rights to.
- After 3–5 days of testing, ask for a new round: the winning hook against 2 new ones (e.g. dark mode as a "pattern interrupt").

Example: the mNamaz prayer app (real screen recordings of prayer times, qibla and the rating dialog).
