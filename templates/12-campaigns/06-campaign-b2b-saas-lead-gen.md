---
name: B2B lead generation campaign
category: Full campaigns
description: A lead generation campaign for B2B software or a service, planned first and made phase by phase with a review after each: diagnosis and measurement plan, a lead magnet PDF, a LinkedIn document carousel, statics, a 60/30 s explainer, a sales deck, variants, handoff pack.
skills: marketing-strategy, campaign-plan, brand-kit, ad-creative, business-documents, carousel, graphic-design, promo-video, voice-over, music-for-video, pitch-deck, ad-variants, creative-review, delivery-handoff
plan_first: true
---
Plan and make a lead generation campaign for `{{PRODUCT}}` by `{{BRAND}}`: one message for the buyers in `{{AUDIENCE}}`, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, carried through a lead magnet worth downloading, a document carousel, statics, an explainer from the real product and a sales deck. Use marketing-strategy and campaign-plan for the diagnosis, the economics and the plan; brand-kit and ad-creative for the system and the messages per role; business-documents in WordCraft for the lead magnet; carousel and graphic-design in FigCraft for the carousel and statics; promo-video in FilmCraft or EffectCraft with voice-over and music-for-video in SoundCraft for the explainer; pitch-deck in DeckCraft for the sales deck; ad-variants for the tests; creative-review and delivery-handoff at the end.

## Inputs

- `{{PRODUCT}}` — the software or service, and the problem it solves in one sentence (required).
- `{{BRAND}}` — the company (required).
- `{{AUDIENCE}}` — the buying companies (industry, size) (required).
- `{{ROLES}}` — up to two buyer roles to address, each with its own problem (optional; default: the decision maker and the main user, from the material).
- `{{ALTERNATIVE}}` — what the buyer really uses today instead (optional; default: found in phase 1, often a manual process rather than a competitor).
- `{{OBJECTIVE}}` — the one business result, with a number and a date (required; if it is missing, phase 1 proposes one marked ASSUMPTION).
- `{{KPI}}` — the main measure (default: qualified leads, with cost per qualified lead; plain leads are a diagnostic).
- `{{CONVERSION}}` — what the lead does: a demo request, a trial, a webinar sign-up, a download (required).
- `{{PRICE}}`, `{{CUSTOMER_VALUE}}`, `{{CLOSE_RATE}}` — the price model, the value of a customer and the share of qualified leads that buy (optional; without them the target cost per lead is MISSING, not guessed).
- `{{CURRENT_NUMBERS}}` — the funnel numbers the user has (traffic, sign-ups, demos, deals) (optional).
- `{{LEAD_MAGNET}}` — the lead magnet's subject and kind (a guide, a checklist, a benchmark from the company's own data) (optional; default: proposed in phase 2).
- `{{KEY_MESSAGE}}` — the one thing the campaign says (optional; default: written in phase 1).
- `{{CHANNELS}}` — where it runs (optional; default: LinkedIn organic and ads, search, email to new leads, and the landing page).
- `{{BUDGET}}` — the ad budget (optional; without it the plan uses a test budget marked ASSUMPTION).
- `{{NARRATION}}` — yes or no for the explainer (default: yes, in `{{LANGUAGE}}`).
- `{{CTA}}` and `{{URL}}` — the call to action and the landing page (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: expert, concrete, calm).
- `{{MARKET}}` — where it runs (default: from the material); `{{LANGUAGE}}` — of all copy and voice (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `recordings/` — screen recordings of the real product with demo data (required for the explainer).
  - `brand/` — the logo and the fonts (required).
  - `content/` — the expertise the lead magnet is built from: notes, data, documentation, an existing deck (required for the lead magnet).
  - `proof.txt` — the facts the campaign may state (results with their source, case studies and client names with written permission, integrations, certifications).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap, and the proof sheet.
2. `strategy.md` — the first weak funnel element (with evidence from `{{CURRENT_NUMBERS}}` when given), the position against `{{ALTERNATIVE}}`, the insight per role, `{{KEY_MESSAGE}}`, and the target cost per qualified lead = customer value × close rate × the share the user may spend on acquisition (MISSING where an input is missing).
3. `campaign-plan.md` — stages × channels, the lead magnet, the ads, a five-email flow for new leads, the landing page structure, the asset list per channel, and the measurement plan: KPIs down to qualified leads and pipeline, a UTM table for every link, the tracking that must be live before any spend, the weekly report template.
4. `brand.json` with a chart style (series colors that hold in print and in grey), and `concepts.md` with messages per role.
5. `{{SLUG}}_lead-magnet.pdf` and `.docx` from WordCraft.
6. A document carousel of 8 slides as a PDF (1080×1350 pages) and PNGs, with the post text.
7. Four statics at 1080×1080 and 1080×1350, two per role.
8. The explainer `{{SLUG}}_explainer_<60|30>s_<w>x<h>.mp4` at 1920×1080 and 1080×1080, a poster PNG each, captions as SRT and burned in, the mix as WAV with stems.
9. The sales deck, 10–12 slides, as `.pptx`, `.pdf` and a PNG per slide, with speaker notes.
10. The variants and `variants.csv`.
11. `review-<file>.md` per final (the deck reviewed on the deck criteria) and `review.md` with the results of **Checks**.
12. The pack: `deliverables/linkedin/`, `deliverables/web/`, `deliverables/sales/`, `source/`, `contact-sheet.pdf`, `README.md`.
13. `handoff.md` — what only the user does: the landing page and form, setting up the tracking and the CRM stages, loading the email flow, publishing, reading cost per lead and per qualified lead and when to send the numbers back for an optimisation job, and every MISSING item.

## Phases

1. **Diagnosis and position** — delivers `brief.md` and `strategy.md`: the first weak funnel element with its evidence, the position against what the buyer really uses, the insight per role, one message, the target cost per qualified lead from the economics; review: the alternative is real; the target follows from the numbers or is MISSING.
2. **Campaign plan** — delivers `campaign-plan.md`: the lead magnet, the ads, the email flow, the landing page structure, the asset list and the measurement plan; review: the KPIs reach qualified leads, not just leads; the tracking is listed before any spend.
3. **Brand kit and messages per role** — delivers `brand.json` with the chart style and `concepts.md`: per role 3 angles and 10 headlines within the platform limits (skill ad-creative), one concept recommended; review: each role hears its own problem.
4. **Lead magnet** — delivers the lead magnet PDF and `.docx`, built from `content/`; review: it is useful to someone who never buys; no number without a source.
5. **Carousel and statics** — delivers the document carousel (problem, three causes, the way out, the CTA to the lead magnet) with its post text, and the four statics; review: the first slide works alone; one message per ad; readable on a phone.
6. **Explainer** — delivers the 60 and 30 s cuts from the recordings, with a narrator test of the first sentence before the full narration, after you reviewed a half-resolution preview; review: every sentence lands with the action on screen; it works muted.
7. **Sales deck** — delivers the deck: the problem, its cost, the way out, how it works, proof, pricing, the next step, with speaker notes; review: one message per slide; every chart from real data.
8. **Variants** — delivers 2 first slides for the carousel, 3 headlines for the static, 2 hooks for the explainer, and `variants.csv`; review: one change per variant, each with its hypothesis.
9. **Review and fixes** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, and `review.md`; review: the deck's scores separately from the ads'.
10. **Handoff pack** — delivers the pack and `handoff.md`; review: the deck and PDFs open without missing fonts; every README row has its file.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the recordings or the content for the lead magnet are missing, phase 1 lists them as MISSING and the phases that need them do not start.

## Explainer structure

| Cut | Hook | Problem | How it works | Proof | End card |
|---|---|---|---|---|---|
| 60 s | 0–5 s | 5–15 s | 15–45 s | 45–52 s | 52–60 s |
| 30 s | 0–3 s | 3–8 s | 8–22 s | 22–25 s | 25–30 s |

Narration at most 2.5 words a second of speaking time and none over the end card: about 130 words for 60 s, 60 for 30 s. A calm bed at about 100 BPM, ducked under the voice (skill music-for-video), −14 LUFS integrated, true peak at most −1 dBTP. With no fact in `proof.txt` the proof section goes to how it works.

## Craft rules

- **One message.** `{{KEY_MESSAGE}}` is one idea; each role hears it through its own problem.
- **Insight first.** The insight per role is a truth from the material (sales calls, support tickets, the user's words); inferred is ASSUMPTION.
- **Against the real alternative.** The position is against what the buyer does today, not only against competitors.
- **The lead magnet gives first.** Real content from `content/`, useful without buying, not retold marketing (skill business-documents).
- Real UI only, from the recordings, with demo data and no personal or client data on screen.
- Every asset has a job: a stage, a role, a placement and the KPI it feeds; nothing is made that is not on the asset list.
- No hype words; concrete numbers with their source; no client logo, name or quote without written permission in `proof.txt`.
- **Facts** (results, client names, numbers, prices) only from `proof.txt` or the user's words, with their source; missing means MISSING and left out.
- No other company's logo or trademark beyond integrations the material confirms.
- **Measurement is planned, not done.** You write the measurement plan; tracking, the CRM, publishing and cost per lead are the user's, in `handoff.md`.

## Checks

- The target cost per qualified lead recomputed in `strategy.md` with the numbers used, or MISSING.
- Each explainer cut's length measured: exactly 60 or 30 s; the narration's word count within its window.
- Loudness and true peak of every mix measured; the voice audible over the bed at every point.
- Text legible at phone size: each static, carousel slide and explainer frame rendered at 360 px wide and read.
- The lead magnet and the deck checked page by page: every number traced to the proof sheet or `content/`; every chart's values matched to its data.
- WordCraft `font.missing` and DeckCraft's missing fonts empty; FigCraft `text.missingFonts` clean; the PDFs open with their fonts embedded.
- Every headline within the character limits of its placement (skill ad-creative).
- Every link has a row in the UTM table; every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
