---
name: Seasonal sale campaign (big late-November weekend)
category: Full campaigns
description: Pick for the big annual late-November sale or any short promotion with a deadline, named in your own words: plan, sale visual system, 6/15 s video, statics, countdown stories, email banners, variants.
skills: campaign-plan, brand-kit, ad-creative, promo-video, music-for-video, graphic-design, social-formats, carousel, ad-variants, creative-review, campaign-pack
plan_first: true
generator: true
---
Run the sale campaign "{{PROMOTION_NAME — e.g. The Big Discount Weekend}}" for {{SHOP}}, in phases.

The promotion name is your own, never another company's trademarked name. Formats: teaser, countdown (stories), 6/15 s video, statics per category, email banners.

## Promotion

- Runs: {{FROM_DATE_TIME}} to {{TO_DATE_TIME}}
- Discounts (REAL, against a previous price that genuinely applied): {{CATEGORY_1: −X % / CATEGORY_2: −Y %}}
- Terms: {{free delivery over …, limited quantities …}} — only if true
- Top products for the ads: {{LIST}}
- Channels: Instagram, Facebook, TikTok, email, web banner, {{SMS?}}

## Material

brand.json exists: {{YES/NO}} · product photos: {{FOLDER}} · last year's ads that worked: {{FOLDER_OR_"none"}}

## Rules

Urgency only when true: a countdown to the real end, "limited" only if it is. No other companies' promotion names and no other companies' visual marks. The discount is calculated from the price that really applied before the promotion.

## Phases

1 plan (teaser → sale → last day → extension or end) · 2 sale visual system · 3 concepts and headlines · 4 video 6 and 15 s · 5 statics per category and format · 6 countdown for stories · 7 email and web banners · 8 top-offers carousel · 9 variants · 10 review · 11 pack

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

- Give the agent a product table with prices (old, new). Every ad is then checked against it.
- The "−20 %" versus "save 30 KM" variant is the cheapest test you have. For more expensive products the amount often wins.
- If you extend the sale, say so honestly ("extended until Sunday"). A fake "last day" damages trust for next year.

## Follow-up messages

The user sends these short messages one at a time, in this order, each after reviewing and approving the previous phase. Under each is what the user reviews before moving on — check it yourself before you stop.

1. **Phase 1 · Plan** — "Phase 1: campaign-plan.md for the promotion. A daily schedule per channel from teaser to end, the email/SMS flow (announcement, start, reminder, final hours), budget per day, KPIs (sales and average basket)."
   *Review:* an hour-by-hour schedule for the last day; is every email tied to a real moment of the promotion.
2. **Phase 2 · Sale visual system** — "Phase 2: the sale's visual system within brand.json. One accent color for the sale, a discount badge style, a price template (old struck through + new) and an end card. Show it on one 4:5 ad."
   *Review:* it looks like your brand on sale, not a generic sale; the struck-through price is readable on a phone.
3. **Phase 3 · Concepts** — "Phase 3: ad-creative. 3 angles (best deal, a gift for others, "finally buy what you've been waiting for"), 15 headlines, a recommendation."
   *Review:* no headline promises something the promotion does not have.
4. **Phase 4 · Video 6 and 15 s** — "Phase 4: promo-video 6 s bumper and 15 s, fast cuts with products and prices, kinetic text. Music in SoundCraft energetic ~120–128 BPM, a pop on every price, a whoosh on the cuts. 9:16 and 1:1."
   *Review:* every price on screen long enough to be read (≥1 s); works without sound.
5. **Phase 5 · Statics per category** — "Phase 5: one static ad for each category in 1:1, 4:5 and 9:16 from the phase 2 template."
   *Review:* every price and discount checked against my list.
6. **Phase 6 · Countdown** — "Phase 6: a stories set for the countdown: "3 days left", "1 day left", "6 hours left", "final hour", 9:16, with room for the countdown sticker in the safe zone."
   *Review:* the deadlines match the real end; nothing under the platform's UI.
7. **Phase 7 · Email and web banners** — "Phase 7: an email header 600 px wide (×4 emails from the plan) and web banners {{SIZES}} from the same template."
   *Review:* the text is not only in the image (ask the agent for a text version for the email too).
8. **Phase 8 · Carousel** — "Phase 8: carousel "Top {{COUNT}} deals", the first slide works on its own in the feed, the last is the CTA."
   *Review:* the first slide; ordered from the strongest deal.
9. **Phase 9 · Variants** — "Phase 9: ad-variants for the main ad: discount in % versus savings in KM, two background colors, two CTAs."
   *Review:* a hypothesis for each variant in variants.csv.
10. **Phase 10 · Review** — "Phase 10: creative-review; in particular check the accuracy of every price and date in all files."
    *Review:* the list of prices/dates from the review against your table.
11. **Phase 11 · Pack** — "Phase 11: campaign-pack per channel and per publishing day (a README with the date and time each file is published)."
    *Review:* the README as a publishing schedule.
