---
name: Retargeting come-back bumpers (6 s, 3 variants)
category: App ads
description: People installed the app or visited the page but don't use it; a warm audience already knows what it is and needs one reason. Three 6 s bumpers, each with a different reason.
skills: promo-video, ad-variants
plan_first: false
---
Use the promo-video and ad-variants skills. Build 3 bumpers of exactly 6 s for the warm audience of {{APP}} (installed it, but don't open it). Each bumper carries a different reason to come back.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `video/` recordings: {{REASON_1_RECORDING}} (e.g. a new feature), {{REASON_2_RECORDING}} (the most-used feature), {{REASON_3_RECORDING}} (an offer, only if it exists in offer.txt)
- `brand/` icon, fonts, colors

=== STRUCTURE (each bumper) ===

- 0.0–2.0 s: the app icon as a "notification" sliding down from the top (a real-looking notification, no third-party logos), text "{{HOOK_REASON}}" (e.g. "Something new is waiting for you.").
- 2.0–4.0 s: the reason recording with a punch-in on the key thing.
- 4.0–6.0 s: icon + "Open {{APP}}" (logo visible for 2 s).

Variants: A = new feature, B = most useful feature, C = offer (skip C if offer.txt doesn't exist).

=== DELIVERY ===

Preview A → stop. Final: {{APP_SLUG}}_retarget_6s_A_1080x1920.mp4, _B_, _C_, the same at 1080x1080, variants.csv (variant, reason, hypothesis), posters, project.

Check: exactly 180 frames; no fake system notification that looks like it comes from the operating system under someone else's name.

## Going further

- Match the reason to what people really haven't tried (ask analytics which feature nobody opens).
- Knob: for users who haven't opened the app in 30+ days, a stronger reason (new version); for 3–7 days, a reminder (habit).
- Pair it with a push notification carrying the same text at the same time for a stronger effect.
