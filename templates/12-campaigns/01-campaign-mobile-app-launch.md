---
name: Mobile app launch campaign
category: Full campaigns
description: Pick when a new iOS/Android app or a major new version goes to the stores: the full campaign from strategy to handoff pack in 12 phases — store assets, 6/15/30 s video, statics, carousel, variants.
skills: marketing-strategy, campaign-plan, brand-kit, ad-creative, promo-video, storyboard, video-prompts, app-store-assets, voice-over, music-for-video, graphic-design, social-formats, carousel, ad-variants, creative-review, campaign-pack
plan_first: true
generator: true
---
Run the complete launch campaign for the app {{APP_NAME}}, from strategy to the handoff pack. Work in phases and stop after each one.

Formats: store screenshots + preview, 6/15/30 s video in 9:16 and 16:9, statics in 1:1/4:5/9:16, a carousel.

## App

- What it does (one sentence): {{DESCRIPTION}}
- For whom: {{AUDIENCE}}
- Platforms: {{iOS / Android / both}} · Price: {{FREE / FREEMIUM / PRICE}}
- Launch date: {{DATE}}
- Three main features (real ones): {{F1}}, {{F2}}, {{F3}}
- Competitors we are compared with: {{COMPETITORS_OR_"research"}}

## Material ({{MATERIAL_FOLDER}})

video/ screen recordings ({{RESOLUTION}}, {{FPS}} fps) · screenshots/ · brand/ (icon, fonts, colors) · {{beta reviews, if there are any and if I have permission}}

## Goal and budget

- Goal: {{e.g. 2,000 installs in the first 4 weeks}} · Ad budget: {{AMOUNT_OR_"not sure yet"}}
- Conversion: install.

## Rules

Do not invent user counts, ratings or quotes. Do not show features the app does not have. Real UI only from my recordings, never generated.

## Phases

1 strategy · 2 campaign plan · 3 brand kit · 4 concepts and hooks · 5 storyboard · 6 store assets · 7 key frames and motion prompts · 8 video cuts with voice and music · 9 static ads and carousel · 10 variants · 11 review · 12 pack

Start with phase 1.

## Rules for every campaign

- **Truth.** Figures, discounts, ratings, awards and quotes are `{{PLACEHOLDERS}}` filled with real data. Whatever is missing is marked MISSING, never invented. No fake reviews.
- **People.** Real people only with permission. Generated people are fictional, never "customers", and AI content is labelled as the platform requires.
- **No third-party brands.** No other companies' logos, trademarked promotion names or characters. Name holidays and promotions in your own words.
- **The user generates the images and video** in their own tool (e.g. ArtCraft), from the prompts the agent writes. The agent judges the takes, composites the real label and logo, edits, does the sound and exports.
- **Phases.** Stop after every phase. "Approved, continue" is enough. Specific notes ("hook 2 is too weak, take 4") save a round.
- **When something is off:** "Go back to the previous version and change only X." Make a `-v2` and never delete the old one.

The chain is always the same, but not every campaign needs every link: strategy → brand kit → concepts → storyboard → photos/stills → video cuts → static ads → carousels → variants → review → handoff pack.

## Going further

- Record the screens with a clean status bar and a demo account. That is the material for everything: store, video, statics.
- If you have beta testers who agreed to be quoted, give their exact quotes with name and permission. Otherwise the ads go without quotes.
- In the first weeks, track CPI per hook and in phase 10 add a new hook in place of the one that is losing.

## Follow-up messages

The user sends these short messages one at a time, in this order, each after reviewing and approving the previous phase. Under each is what the user reviews before moving on — check it yourself before you stop.

1. **Phase 1 · Strategy** — "Phase 1: create strategy.md. Which of the five elements (message, attention, interest, leads, conversion) is the first weak one, the position, a positioning statement, the 5-second message and the next three steps."
   *Review:* is the position one thing (not a list) and true for the app; does a stranger understand the message in 5 seconds.
2. **Phase 2 · Campaign plan** — "Phase 2: campaign-plan.md for the launch. Teaser (waitlist), launch, first week, maintenance. Owned and external channels, budget per funnel stage, KPIs, UTMs and a list of assets with skill and deadline."
   *Review:* is the KPI installs (not likes); is there an external channel (creators, communities, media); is the test budget 3–5 × the target CPI per concept.
3. **Phase 3 · Brand kit** — "Phase 3: brand.json from the brand/ folder. Colors with roles, fonts for headlines, body text and subtitles in every app we will use, icon versions."
   *Review:* HEX colors exact; the subtitle font exists in FilmCraft and EffectCraft.
4. **Phase 4 · Concepts and hooks** — "Phase 4: ad-creative for the launch. 3–5 angles, 15–20 headlines, 3 concepts with a key visual and 5+ scored hooks for video. Recommend one main concept."
   *Review:* is the hook in the first 1.5 s the app's main action, not the logo; is every claim from my material.
5. **Phase 5 · Storyboard** — "Phase 5: storyboard for the 15 s and 30 s cut of the main concept. Screen recordings with exact in/out points, plus 2–3 generated shots of a hand holding a phone (green screen for compositing). Rough sheets in FigCraft."
   *Review:* the durations add up; one action per panel; no recording with a system dialog or an error.
6. **Phase 6 · Store assets** — "Phase 6: app-store-assets. A set of {{COUNT}} screenshots for the App Store and Google Play with a device frame and a benefit headline, the Play feature graphic, and a plan for the app preview video from the same storyboard (no marketing text over the UI)."
   *Review:* headlines are benefits, not feature names; exact sizes per store; no transparency.
7. **Phase 7 · Key frames and motion prompts** — "Phase 7: prompts for the key frames of the generated panels, then motion prompts for {{TOOL}} / {{MODEL}}. Everything in prompts.md. I will generate and drop the takes into takes/."
   *Review:* hands and fingers in the key frames zoomed in; the screen is flat green, with no invented UI.
8. **Phase 8 · Video cuts** — "Phase 8: the takes are in takes/. Judge and pick them, composite my screen recordings into the phones, edit 6, 15 and 30 s. Narration {{YES_OR_NO}} ({{LANGUAGE}}), music in SoundCraft upbeat ~120 BPM, ducking, −14 LUFS. Subtitles in the font from brand.json. First a half-resolution preview."
   *Review:* frame 0.0 is the strongest image; the video works without sound; the tap in the recording lands exactly with the UI reaction.
9. **Phase 9 · Static ads and carousel** — "Phase 9: 3 static ads (1:1, 4:5, 9:16) from the main concept and a 6-slide carousel "{{CAROUSEL_TOPIC — e.g. 5 things {{APP_NAME}} does for you}}". Check at phone size."
   *Review:* one focal point per ad; text readable at 375 px; CTA in the safe zone.
10. **Phase 10 · Variants** — "Phase 10: ad-variants. From the main video 3 hook variants, from the main static 3 headline variants. Each changes one thing, variants.csv with a hypothesis."
    *Review:* each variant changes only one thing; names consistent.
11. **Phase 11 · Review** — "Phase 11: creative-review of all final files. Scores 1–5, specific changes, and fix the changes scored below 4 right away and show before/after."
    *Review:* the hook score; the "slideshow" test for the first 3 s; no fallback fonts.
12. **Phase 12 · Pack** — "Phase 12: campaign-pack. deliverables/ per platform (app-store, google-play, instagram, tiktok, youtube), source/, a poster frame per video, a contact sheet and a README listing what is missing."
    *Review:* every README line has its file; nothing overwritten.
