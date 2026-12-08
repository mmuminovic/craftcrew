---
name: Seasonal sale campaign (time-limited promotion)
category: Full campaigns
description: A campaign for a sale or promotion with a real start and end, planned first and made phase by phase with a review after each: offer sheet, day-by-day plan, sale visual system, 6/15 s videos, statics per category, countdown stories, email and web banners, variants, handoff pack.
skills: campaign-plan, brand-kit, ad-creative, promo-video, music-for-video, graphic-design, social-formats, carousel, ad-variants, creative-review, delivery-handoff
plan_first: true
---
Plan and make the sale campaign `{{PROMOTION_NAME}}` for `{{BRAND}}`, from `{{START_DATE}}` to `{{END_DATE}}`: one message for `{{AUDIENCE}}`, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, carried from the teaser to the last hour through videos, statics, countdown stories and email and web banners, with every price checked against one offer sheet. Use campaign-plan for the plan; brand-kit for the sale's visual system; ad-creative for the concepts; promo-video in EffectCraft or FilmCraft with music-for-video in SoundCraft for the videos; graphic-design, social-formats and carousel in FigCraft for the statics, stories and banners; ad-variants for the tests; creative-review and delivery-handoff at the end.

## Inputs

- `{{BRAND}}` — the shop or brand (required).
- `{{PROMOTION_NAME}}` — the promotion's name, the brand's own (required; never another company's trademarked promotion name; default: written in phase 3).
- `{{OCCASION}}` — the season or occasion the sale is tied to, if any (optional; named in the brand's own words).
- `{{START_DATE}}` and `{{END_DATE}}` — the real start and end, with times and the time zone (required).
- `{{OFFER}}` — the discounts by category or product and the terms (free delivery, limited quantities), only what is true (required; it becomes `offers.csv`).
- `{{PRODUCTS}}` — the top products for the ads (optional; default: the strongest deals in the offer sheet).
- `{{OBJECTIVE}}` — the one business result, with a number (required; if it is missing, phase 1 proposes one marked ASSUMPTION).
- `{{KPI}}` — the main measure (default: sales and average order value, with cost per sale for paid).
- `{{AUDIENCE}}` — who buys and why now (optional; default: the brand's customers from the material).
- `{{KEY_MESSAGE}}` — the one thing the sale says (optional; default: written in phase 3).
- `{{CHANNELS}}` — where it runs (optional; default: the brand's social accounts, paid social, email and the web shop's banners).
- `{{BANNER_SIZES}}` — the web shop's banner slots in pixels (optional; without them the web banners are MISSING).
- `{{BUDGET}}` — the ad budget (optional; without it the plan has a daily test budget marked ASSUMPTION).
- `{{CTA}}` and `{{URL}}` — the call to action and the sale page (`{{URL}}` only from the material).
- `{{MARKET}}` — where it runs; its rules for reference prices apply and the user confirms them (default: from the material); `{{LANGUAGE}}` — of all copy (default: the language of the user's words).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the promotion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `offers.csv` or a price list — product, category, regular price, sale price, the date range the regular price applied (required).
  - `products/` — the product photos, cut out or on clean backgrounds (required).
  - `brand/` — the logo and the fonts; `brand.json` if the brand has one.
  - `past/` — earlier sale ads and emails that worked, with their numbers (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap.
2. `offers.csv` — product, category, regular price, sale price, the discount computed from them, the reference-price source, terms; the single source for every price in the campaign.
3. `campaign-plan.md` — the schedule by day from teaser to end and the last day by hour, the channel plan, the email and SMS moments tied to real moments of the sale, the budget per day, the asset list per channel and day, and the measurement plan: KPIs, a UTM table for every link, the tracking that must be live before any spend, the daily report template.
4. The sale's visual system in `brand.json` (a `sale` block: one accent color, the discount badge, the price lockup, the end card) and `concepts.md`.
5. Videos `{{SLUG}}_<channel>-<placement>_<6|15>s_<w>x<h>.mp4` at 1080×1920 and 1080×1080, a poster PNG each, the mix as WAV with stems.
6. A static per category at 1080×1080, 1080×1350 and 1080×1920.
7. The countdown stories at 1080×1920, one per countdown moment in the plan.
8. An email header per email in the plan (600 px wide layout, exported at 1200 px) with its text version, the web banners at `{{BANNER_SIZES}}`, and a top-offers carousel at 1080×1350 with its caption.
9. The variants and `variants.csv`.
10. `review-<file>.md` per final and `review.md` with the results of **Checks**, including the price and date list.
11. The pack: `deliverables/<channel>/<day>/`, `source/`, `contact-sheet.pdf`, `README.md` as the publishing schedule (date, time, channel, file).
12. `handoff.md` — what only the user does: publishing by the schedule, setting up the tracking, an honest extension notice if the sale is extended, reading the numbers, and every MISSING item.

## Phases

1. **Brief and offer sheet** — delivers `brief.md` and `offers.csv`; review: every regular price, sale price, discount and term is right; the reference prices follow the rules of `{{MARKET}}`.
2. **Campaign plan** — delivers `campaign-plan.md`: teaser, start, reminders, last day by hour and the end (or an honest extension), the email moments, the budget per day, the asset list and the measurement plan; review: every message is tied to a real moment of the sale; the KPI is sales, not reach.
3. **Concepts and sale visual system** — delivers `concepts.md` (3 angles, 15 headlines, one recommended) and the sale block of `brand.json`, shown on one 4:5 ad; review: it looks like this brand on sale, not a generic sale; the struck-through price reads on a phone; no headline promises what the sale does not have.
4. **Videos** — delivers the 6 s bumper and the 15 s cut in 9:16 and 1:1, after you reviewed a half-resolution preview; review: every price on screen long enough to read; it works muted.
5. **Statics and countdown stories** — delivers a static per category in three ratios and the countdown stories; review: every price matches `offers.csv`; every countdown matches the real end.
6. **Email, web banners and carousel** — delivers the email headers with text versions, the web banners and the carousel; review: no email depends on its image alone; the first slide works alone in the feed.
7. **Variants** — delivers the variants and `variants.csv`: the discount as a percentage against the saving as an amount, two background colors, two CTAs; review: one change per variant, each with its hypothesis.
8. **Review and fixes** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, and `review.md` with every price and date found in every file; review: the price and date list against the offer sheet.
9. **Handoff pack** — delivers the pack and `handoff.md`; review: the README reads as a publishing schedule and every row has its file.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the offer sheet or the product photos are missing, phase 1 lists them as MISSING and no production phase starts without them.

## Video structure

| Cut | Hook | Deals | End card |
|---|---|---|---|
| 6 s | 0.0–1.5 s: the biggest real discount | 1.5–4.5 s: one product, its prices | 4.5–6.0 s: `{{PROMOTION_NAME}}`, the end date, `{{CTA}}` |
| 15 s | 0.0–2.0 s | 2.0–12.0 s: up to five products, at least 2 s each | 12.0–15.0 s |

Music at 120–128 BPM so the cuts sit on the beat, a pop on every price, a whoosh on fast cuts (skill music-for-video).

## Craft rules

- **One message.** `{{KEY_MESSAGE}}` is one idea; every file says it with the same price lockup and end card.
- **Urgency only when true.** A countdown counts to the real `{{END_DATE}}` in the market's time zone; "limited" only when quantities are; an extension is announced as an extension, never as a new "last day".
- **Prices from one source.** Every price, discount and term comes from `offers.csv`; the discount is computed from the regular price that really applied before the sale, under the rules of `{{MARKET}}` the user confirms.
- **Every asset has a job**: a day, a channel, a placement and the KPI it feeds; nothing is made that is not on the asset list.
- The struck-through regular price stays readable; the sale price is the focal point; one accent color for the sale, the brand's colors for the rest.
- Email headers carry no information that is only in the image; the text version says the offer, the dates and the CTA.
- **Facts** (prices, discounts, terms, dates, stock) only from the material, with their source; missing means MISSING and left out.
- No other company's promotion name, logo or visual mark; the occasion named in the brand's own words.
- When `{{OCCASION}}` is a religious or cultural one, its dates come from an official source the user gives, its community's own terms are used, no sacred text, script or symbol is generated, and worship is never shown as a prop.
- **Measurement is planned, not done.** You write the measurement plan; tracking, sending, publishing and reading the numbers are the user's, in `handoff.md`.

## Checks

- Every discount in `offers.csv` recomputed from its two prices; every price and date in every file listed in `review.md` and matched to the sheet.
- Each countdown's text against `{{END_DATE}}` and the day it is published in the schedule.
- Each video's length measured: exactly 6 or 15 s; every price on screen at least 2 s.
- Loudness of every mix measured: −14 LUFS integrated, true peak at most −1 dBTP.
- Text legible at phone size: each static and story rendered at 360 px wide and read; the email header read at 600 px.
- Every story overlaid with the safe zones from social-formats, with room for the platform's countdown sticker.
- The app's missing-fonts check on every project: no fallback font.
- Every link has a row in the UTM table; every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
