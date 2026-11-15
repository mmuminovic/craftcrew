---
name: Web shop product launch campaign
category: Full campaigns
description: Pick when a new physical product (cosmetics, gear, food, fashion) goes on sale online: strategy and ad economics, shop photo set, lifestyle scenes, 15/30 s ad, UGC, statics, variants and pack in 12 phases.
skills: marketing-strategy, brand-kit, product-photo, product-scenes, ad-creative, ai-commercial, ugc-video, broll-cutaways, storyboard, video-prompts, graphic-design, carousel, ad-variants, creative-review, campaign-pack
plan_first: true
generator: true
---
Run the launch campaign for the product {{PRODUCT}} for my web shop {{SHOP}}, in phases.

Formats: a shop photo set at 1600×2000, lifestyle scenes, a 15/30 s ad, UGC 15–30 s, statics and a carousel.

## Product

- What it is and what it is for: {{DESCRIPTION}} · Price: {{PRICE}} · Cost of goods: {{COGS_OR_"not sharing"}}
- Real features (only these may go into the ads): {{FEATURE_1}}, {{FEATURE_2}}, {{FEATURE_3}}
- Ingredients / material / dimensions: {{FACTS}}
- Audience: {{AUDIENCE}} · Date: {{DATE}}

## Material ({{MATERIAL_FOLDER}})

- photos/raw/ — {{COUNT}} product photos (RAW or JPG), one edited reference: {{FILE_NAME}}
- packshot/ — front and back, label readable
- brand/ — logo, colors, fonts

## Rules

The product is never redrawn: in generated scenes the real label and logo are composited from the packshot in PhotoCraft. Ingredients and props in the scenes are only those really in or with the product.

No invented reviews. UGC: either a real creator or a fictional AI presenter labelled as such.

## Phases

1 strategy + ad economics · 2 brand kit · 3 shop photo set · 4 lifestyle scenes · 5 concepts · 6 ad storyboard · 7 motion prompts and the 15/30 s ad · 8 UGC brief and edit with b-roll · 9 statics and carousel · 10 variants · 11 review · 12 pack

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

- One good reference photo (your light, your color) lifts the quality of the whole set. LightCraft matches all the others to it.
- If the product comes in several colors, make a reference per color. The agent knows each series follows its own.
- UGC from a real customer (with permission) almost always beats even the most beautiful AI ad. Plan both.

## Follow-up messages

The user sends these short messages one at a time, in this order, each after reviewing and approving the previous phase. Under each is what the user reviews before moving on — check it yourself before you stop.

1. **Phase 1 · Strategy and economics** — "Phase 1: strategy.md with the position and the economics: break-even ROAS, target cost per sale, test budget. Mark whatever is missing as MISSING."
   *Review:* can the product make money on paid ads at that price at all.
2. **Phase 2 · Brand kit** — "Phase 2: brand.json from brand/ and the packshot."
   *Review:* colors and fonts exact; a logo for light and dark backgrounds.
3. **Phase 3 · Shop photo set** — "Phase 3: product-photo. Edit photos/raw/ in LightCraft so they all match the reference: white background, shadow, retouch, crops at 1600×2000 and 1:1. The originals stay untouched."
   *Review:* the product color is the same in every photo; no "plastic" retouching of the label.
4. **Phase 4 · Lifestyle scenes** — "Phase 4: product-scenes. 6 scenes: hero, lifestyle in {{SPACE}}, flat lay, floating with real ingredients, texture close-up, seasonal. Prompts in prompts.md, packshot as reference. When I drop in the images, judge them, composite the real label and assemble the set per channel."
   *Review:* the label is real (not generated); the product size in the scene is realistic; no prop promises what the product is not.
5. **Phase 5 · Concepts** — "Phase 5: ad-creative. Angles, headlines and 3 concepts: one for the ad, one for UGC, one for the static ads."
   *Review:* every concept has a human insight, not just a product feature.
6. **Phase 6 · Ad storyboard** — "Phase 6: ai-commercial storyboard for 30 s (and mark the 15 s). Look bible, the product from the packshot in every shot, {{"no actor" / "one fictional actor"}}."
   *Review:* the look bible; no shot needs a side of the product I have no photo of.
7. **Phase 7 · The 15/30 s ad** — "Phase 7: key frames, then motion prompts for {{MODEL}}. When I drop in the takes: selection, label compositing, edit in FilmCraft, music in SoundCraft, an end card with the price {{PRICE}} and the CTA. 15 and 30 s, 9:16 and 16:9."
   *Review:* the label stable through the whole shot; no "melting" product; the price exact.
8. **Phase 8 · UGC and b-roll** — "Phase 8: ugc-video. Brief and shot list for {{REAL_CREATOR / FICTIONAL_AI_PRESENTER}}, 3 hook variants. When the footage arrives: edit, subtitles, b-roll cutaways from my photos and macro shots following the transcript, end card."
   *Review:* the creator talks about real experience; the AI presenter never claims to be a customer; the partnership disclosure.
9. **Phase 9 · Statics and carousel** — "Phase 9: 4 static ads from the third concept and a carousel "{{TOPIC — e.g. What's inside: ingredient by ingredient}}" with my photos."
   *Review:* photos from phases 3 and 4, not new ones; readable on a phone.
10. **Phase 10 · Variants** — "Phase 10: ad-variants. The main static ad in 4 variants (headline, CTA, background color, image), the ad with 3 hooks. variants.csv."
    *Review:* one change per variant.
11. **Phase 11 · Review** — "Phase 11: creative-review of the whole set, fix everything below 4."
    *Review:* is the product the same everywhere (color, label, size).
12. **Phase 12 · Pack** — "Phase 12: campaign-pack with web/ (shop photos), instagram/, tiktok/, facebook/, and a README."
    *Review:* names include the size; a contact sheet.
