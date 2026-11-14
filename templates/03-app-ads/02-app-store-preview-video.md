---
name: App Store / Google Play preview video (15–30 s)
category: App ads
description: The muted autoplay video on the app's store page, cut from real app recordings under the stores' strict rules; no device frame, no prices, no "best". Also gives a Google Play promo version.
skills: app-store-assets, promo-video
plan_first: false
---
Use the app-store-assets skill (its App preview part) and promo-video for the edit. Make an App Store preview video for {{APP}} and a version for the Google Play promo video (YouTube link).

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `video/` screen recordings of the main flows (iOS simulator or device), clean status bar, demo data, no system dialogs: {{RECORDING_1}} (in {{IN}} → out {{OUT}}), {{RECORDING_2}} …, {{RECORDING_5}}
- `android/` the same flows from an Android device (for the Play version), if available
- `brand/` app-icon, fonts, colors {{COLORS}}

=== FORMAT ===

App Store: 886x1920, 30 fps, H.264, {{LENGTH}} s (15–30), no device frame (the whole frame is the app screen). Plays muted: the captions and on-screen text carry everything.

Google Play: 1080x1920 or 1920x1080 as preferred, goes to YouTube.

=== STRUCTURE ===

- First 3 s: the app's strongest benefit shown in action (not the logo, not the splash screen), a short text bar at the top: "{{BENEFIT_1}}" (≤ 6 words).
- Then 4–5 flows of 3–5 s each, each with one benefit text bar: {{BENEFIT_2}} … {{BENEFIT_5}}. Transitions: cut on action (tap → next screen), not effects.
- End: icon + app name for 2 s (no "Download now" button that imitates UI).
- None of: prices, "best/#1", ratings, third-party logos, hands, phone frames.

=== DELIVERY ===

List of flows with in/out and texts → stop. Preview → stop. Final: appstore_preview_iphone.mp4 (886x1920), play_promo_{{FORMAT}}.mp4, poster frame PNG (the App Store shows it as the image before playback: choose a frame from the first 5 s), project.

Check: exact size and length; no part of the UI that the app doesn't have; the text reads when the video is shown small in the store.

## Going further

- Make up to 3 previews per language, each about a different main feature; the first one matters most.
- Knob: for games and creative apps, shorter text and more action; for tools, more benefit text.
- The poster frame wins the shopper before they press play: ask for 3 candidates.
