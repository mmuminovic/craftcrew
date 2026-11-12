# Measurement and reporting

## KPIs by business

- **Lead generation:** leads, cost per lead, qualified leads (after junk), cost per qualified
  lead, landing page conversion rate, close rate.
- **Online sales:** sales, cost per sale, conversion rate, ROAS, revenue by channel and product.
- **App:** installs, cost per install, cost per in-app action.
- **Awareness:** reach, frequency, new users, brand searches, direct and organic traffic after
  the campaign.
- **Organic social:** per piece hook rate, views, saves, shares; per account reach, sign-ups,
  sales from social.
- Diagnostics only: impressions, clicks, CTR, CPC, CPM, likes.

## Formulas

| Metric | Formula |
|---|---|
| CTR | clicks / impressions × 100 |
| Conversion rate | conversions / clicks (or sessions) × 100 — say which |
| CPA, cost per lead | spend / conversions |
| ROAS | revenue / ad spend (Google Ads takes a target as a percent: 5× = 500 %) |
| ROI | (revenue − cost) / cost × 100, better on profit; ROAS 2× is ROI 100 %, not 200 % |
| CAC | marketing + sales cost / new customers |
| LTV (simple) | average order × orders a year × years |
| Frequency | impressions / reach; about 2–3 a week; rising frequency with falling results = creative fatigue |
| Impression share | impressions / eligible impressions |
| Cost per lead from a page | cost per click / conversion rate |

Rough benchmarks (check by industry): search ad CTR 2–5 %, email click rate 2–5 % (opens are
inflated by Apple Mail), landing pages a few percent (10 %+ is excellent), page load under 3 s.

## Tracking that must be live before spend

- **UTMs** on every ad, post, email and creator link: `utm_source` (meta, google, newsletter,
  creator name), `utm_medium` (paid_social, cpc, email, social, affiliate), `utm_campaign`
  (spring_launch_2026), optional `utm_content` (the variant). Lowercase, one naming table for
  everyone, never on internal links.
- **Meta Pixel and Conversions API** with the standard events: ViewContent, AddToCart,
  InitiateCheckout, Purchase (value and currency, on the confirmation only), Lead.
- **GA4** with key events (a purchase, the thank-you page of a form) and **Google Ads** conversion
  tracking, fired on a confirmed result, never on the button click.
- Attribution: GA4 and Google Ads now offer data-driven and last click; Meta, Google and GA4
  will always disagree, so pick one source of truth per decision and say which.

CraftCrew's agents do not set these up in the ad platforms; the plan lists them as a check for the
user or their developer.

## Weekly report

To the manager or client every week:
1. **Wins** — what beat expectations.
2. **What was done.**
3. **Next week** — the priorities.
4. **Blockers** — waiting on someone, a decision or budget needed.
5. **Numbers** — ROAS and CPA week over week and what works, leads, email results, organic
   pillars.

Leadership wants to see three things: that you know what you are doing, that the work produces
measurable return, and that you care. A monthly numbers sheet or deck: skills `data-report` and
`pitch-deck`.
