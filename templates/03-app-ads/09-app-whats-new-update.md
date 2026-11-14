---
name: What's new in this version, update video (20 s)
category: App ads
description: A new release with 2–4 new features; for existing users (post, Story, the in-app What's New screen) and for people who dropped off. 9:16, 1:1 and 16:9.
skills: promo-video, music-for-video, voice-over
plan_first: false
---
Use the promo-video skill. In EffectCraft, build a 20 s video: "What's new in {{APP}} {{VERSION}}".

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `video/` a recording of each new feature: {{NEW_FEATURE_1}} (in/out), {{NEW_FEATURE_2}}, {{NEW_FEATURE_3}}
- `changelog.txt` the exact list of changes (only from here; no "and much more" if there isn't more)
- `brand/` icon, fonts, colors

=== STRUCTURE ===

- 0.0–2.0 s HOOK: the biggest new feature already in action + text "{{HOOK}}" (e.g. "You asked. It's here."), a small "{{VERSION}}" label in the corner. Don't open with the version number.
- 2.0–16.0 s: 3 new features, ~4.5 s each: number "1/3" + headline (≤ 5 words) + recording with a punch-in on the change; a fast phone slide between features.
- 16.0–20.0 s: "Update the app" (for existing users) or "{{CTA}}" (for new ones), icon.

=== SOUND ===

music-for-video upbeat 120 BPM, a "ding" on each new feature. Voice-over: {{YES_NO}}.

=== DELIVERY ===

Plan → stop. Preview → stop. Final: {{APP_SLUG}}_{{VERSION}}_whats-new_20s_1080x1920.mp4, _1080x1080.mp4, _1920x1080.mp4, a static PNG of each new feature (for the in-app "What's new" screen), poster, project.

Check: every new feature exists in changelog.txt and is visible in the recording; the version number is correct.

## Going further

- If a feature came from a user request and you have the real message (with permission), use it as the hook.
- Knob: for a major version, also make a 6 s bumper with only the single biggest new feature.
- Ask for the App Store "What's New" text in the same session (skill `ad-creative`).
