---
name: Real customer reviews ad (beauty/skincare, 15 s)
category: Promo video
description: You have genuine reviews (from your site, messages or a platform) and permission to show them; quotes carry the ad word for word. Never invented. 9:16 + 4:5.
skills: promo-video, ad-creative, music-for-video
plan_first: false
---
Use the ad-creative skill (proof list), then promo-video. In EffectCraft, make a 15 s ad for {{PRODUCT}} ({{BRAND}}) carried by real customer reviews.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `reviews/` screenshots or text of REAL reviews (name or initials as the customer agreed, date, source); nothing else is used as a review
- `product/` product cut-out + footage of application/use
- `brand/` logo, fonts, colors

If reviews/ doesn't exist or is empty: STOP and tell me. Don't write a single review yourself, and don't paraphrase one into something stronger.

=== PLAN ===

From reviews/ build proof.md: exact quote, source, what it supports. Take 3 short ones (up to 12 words), word for word, nothing added (you may shorten with "…" if the meaning doesn't change).

=== STRUCTURE ===

- 0–3 s HOOK: the strongest quote, huge, coming in word by word over footage of the product in use; below it "{{INITIALS_1}}, {{SOURCE_1}}".
- 3–7 s: the product in use (texture, application), the second quote as a "card" that flies in.
- 7–11 s: the third quote + a rating ONLY if it is real and sourced ({{RATING}} on {{PLATFORM}}, {{REVIEW_COUNT}} reviews).
- 11–15 s: end card, product, "{{CTA}}", {{URL}}.

=== SOUND ===

music-for-video, calm/upbeat 100 BPM, a soft pop when a quote card comes in.

=== DELIVERY ===

proof.md → stop (so I can confirm the quotes). Preview → stop. Final: {{CAMPAIGN}}_instagram-reel_15s_1080x1920.mp4 and _1080x1350.mp4, posters, project.

Check: every quote on screen character for character as in reviews/; no name the customer hasn't approved; no face generated as a "customer".

## Going further

- A customer's video review (3–5 s, with consent) in the hook beats any text; in that case use the `ugc-video` skill.
- Knob: quotes that describe a feeling ("my skin feels calm") work better than "great product".
- Make 3 variants, each with a different quote in the hook (skill `ad-variants`).
