---
name: Web shop product launch campaign
category: Full campaigns
description: A launch campaign for a physical product sold online, planned first and made phase by phase with a review after each: strategy and ad economics, shop photo set, 15/30 s ad, creator brief, statics, carousel, variants, handoff pack. Lifestyle scenes are prompts for the user's own AI image tool.
skills: marketing-strategy, campaign-plan, brand-kit, product-photo, product-scenes, ad-creative, promo-video, music-for-video, ugc-video, graphic-design, carousel, ad-variants, creative-review, delivery-handoff
plan_first: true
generator: true
---
Plan and make the launch campaign for `{{PRODUCT}}` by `{{BRAND}}`, sold in the web shop at `{{URL}}`: one message for `{{AUDIENCE}}`, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, carried through a matched shop photo set, a 15/30 s ad, a creator brief, statics and a carousel, all built from the real product photos. Use marketing-strategy and campaign-plan for the plan and the economics; brand-kit and ad-creative for the system and the concepts; product-photo in LightCraft for the shop set; product-scenes for the lifestyle scene prompts; promo-video in EffectCraft or FilmCraft with music-for-video in SoundCraft for the ad; ugc-video for the creator brief and edit; graphic-design and carousel for the statics; ad-variants for the tests; creative-review and delivery-handoff at the end.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack, and what it is for in one sentence (required).
- `{{BRAND}}` — the brand (required).
- `{{FEATURES}}` — the real features and facts that may go into the ads (ingredients, material, dimensions, what is in the box), each from the material (required).
- `{{PRICE}}` — the selling price with its currency (required for the economics and the end card); `{{COST}}` — the cost of goods per unit, with shipping and fees if known (optional; without it the economics are MISSING, not guessed).
- `{{OBJECTIVE}}` — the one business result, with a number and a date (required; if it is missing, phase 1 proposes one marked ASSUMPTION).
- `{{KPI}}` — the main measure (default: sales, with cost per sale and return on ad spend).
- `{{AUDIENCE}}` — who buys it and when (optional; default: from the material).
- `{{KEY_MESSAGE}}` — the one thing the campaign says (optional; default: written in phase 1).
- `{{LAUNCH_DATE}}` — when it goes on sale (required for the schedule); `{{DEADLINE}}` — when the files are due (optional).
- `{{CHANNELS}}` — where it runs (optional; default: the shop, the brand's social accounts, paid social, email and creators, chosen in phase 2).
- `{{BUDGET}}` — the ad budget (optional; without it the plan uses a test budget marked ASSUMPTION).
- `{{OFFER}}` — a launch offer, only if there really is one (optional); `{{CTA}}` — the call to action (default: from the concept); `{{URL}}` — the product page (only from the material).
- `{{CREATOR}}` — a real creator who agreed to make content, or "none" (optional; default: none — the brief is written for a creator still to be found).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{MARKET}}` — where it is sold (default: from the material); `{{LANGUAGE}}` — of all copy (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}` (all of it is needed before production starts, because no phase waits for files):
  - `photos/raw/` — the product photos (RAW or JPG) and one edited reference per color or variant (required).
  - `packshot/` — the product cut out, front and back, the label readable, PNG with transparency (required).
  - `brand/` — the logo (SVG or PNG) and the fonts.
  - `footage/` — creator or product footage already filmed (optional; when present, phase 7 edits it).
  - `proof.txt` — the facts the campaign may state (reviews, ratings, test results, awards), each with its source.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap, and the proof sheet.
2. `strategy.md` — the position, the audience and its insight, `{{KEY_MESSAGE}}`, and the economics: break-even return on ad spend, target cost per sale, test budget (MISSING where the cost is missing).
3. `campaign-plan.md` — the stages × channels grid, the channel plan, the asset list per channel (asset, placement, size, stage, skill, due date) and the measurement plan: KPIs per stage, a UTM table for every link, the tracking that must be live before any spend, the weekly report template.
4. `brand.json` and `concepts.md` — three concepts: one for the ad, one for creator content, one for the statics.
5. The shop set in `deliverables/web/`: every photo matched to its reference, at 1600×2000 and 1:1, white or clean background; the originals untouched.
6. `prompts.md` — a prompt per lifestyle scene (hero, lifestyle, flat lay, texture close-up and any the plan adds) with the packshot as the reference, and a composition sketch per scene in FigCraft.
7. The ad `{{SLUG}}_<channel>-<placement>_<15|30>s_<w>x<h>.mp4` at 1080×1920 and 1920×1080, a poster PNG each, the mix as WAV with stems.
8. `creator-brief.md` — the creator brief, shot list and 3 hooks; and, when `footage/` exists, the edited creator video with captions and b-roll from the shop set.
9. Four statics in 1080×1080, 1080×1350 and 1080×1920, a carousel at 1080×1350 with its caption, the variants and `variants.csv`.
10. `review-<file>.md` per final and `review.md` with the results of **Checks**.
11. The pack: `deliverables/<channel>/`, `source/`, `contact-sheet.pdf`, `README.md`.
12. `handoff.md` — what only the user does: generate each scene from `prompts.md` in their own AI image tool and put the takes in `assets/takes/<scene>/` (the label and logo are then composited from the packshot in a later job, never generated); brief and film the creator; the publishing schedule; set up the tracking; read the numbers and when to send them back.

## Phases

1. **Brief, strategy and economics** — delivers `brief.md` and `strategy.md`: objective and KPI, audience and insight, one position, one message, break-even return on ad spend and target cost per sale; review: can the product make money on paid ads at this price; is the message one true idea.
2. **Campaign plan** — delivers `campaign-plan.md`: teaser, launch, first weeks and sustain across the shop, social, paid, email and creators, the budget per funnel stage with a test budget of 3–5 × the target cost per sale per concept, the asset list per channel and the measurement plan; review: the KPI is sales, not likes; every channel has its assets.
3. **Brand kit and shop photo set** — delivers `brand.json` and the matched shop set; review: the product's color is the same in every photo and matches the product; the label is retouched clean, never redrawn.
4. **Concepts** — delivers `concepts.md`: angles, 15–20 headlines, three concepts, each with a human insight and a key visual, one recommended per use; review: each concept says the one message; every claim is on the proof sheet.
5. **Lifestyle scene prompts** — delivers `prompts.md` and the composition sketches; review: the scenes show only props really in or with the product, at a realistic size, and promise nothing the product does not do.
6. **The 15/30 s ad** — delivers both cuts in 9:16 and 16:9, built from the shop set and the packshot with camera moves, kinetic type and the price end card, after you reviewed a half-resolution preview; review: the hook in the first second; the label readable and stable; the price exact.
7. **Creator brief and edit** — delivers `creator-brief.md` and, when footage exists, the edit; review: the creator speaks from real use, with the partnership disclosure; nothing in the script is a testimonial they have not given.
8. **Statics, carousel and variants** — delivers the statics, the carousel and the variants with `variants.csv`; review: photos only from the shop set; one change per variant; readable on a phone.
9. **Review and fixes** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, and `review.md`; review: the product looks the same everywhere (color, label, size).
10. **Handoff pack** — delivers the pack and `handoff.md`; review: every README row has its file; the generation and filming steps are clear enough to do without asking.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the photos or the packshot are missing, phase 1 lists them as MISSING and no production phase starts without them; never substitute stock or generated imagery for the product.

## Ad structure

| Cut | Hook | Product in use | Proof | End card |
|---|---|---|---|---|
| 15 s | 0.0–2.0 s | 2.0–10.0 s | 10.0–12.5 s | 12.5–15.0 s: packshot, `{{PRICE}}`, `{{CTA}}` |
| 30 s | 0.0–3.0 s | 3.0–22.0 s: three features, about 6 s each | 22.0–26.0 s | 26.0–30.0 s |

With no fact in `proof.txt` the proof section goes to the product. The price stays on screen at least 2 s.

## Craft rules

- **One message.** `{{KEY_MESSAGE}}` is one idea; the photos, the ad, the creator content and the statics say it in their own way.
- **Insight first.** The insight is a truth about the buyer that the material supports; one you infer is ASSUMPTION.
- **Every asset has a job**: a stage, a placement and the KPI it feeds; nothing is made that is not on the asset list.
- **The product is never redrawn.** Shop photos are the user's; the label and logo in any generated scene come from the packshot (skill product-scenes); generated takes are judged and composited only in a later job.
- Every shop photo matches its reference (light, color, crop); the originals stay untouched (skill product-photo).
- Creator content (skill ugc-video): a real creator speaks from real use and discloses the partnership; a fictional presenter, if the plan has one, is labelled and never presented as a customer. No fake reviews or results.
- Music fitted to the cuts with a hit on the reveal (skill music-for-video), −14 LUFS integrated, true peak at most −1 dBTP; captions burned in.
- **Facts** (prices, discounts, reviews, results, awards) only from `proof.txt` or the user's words, with their source; missing means MISSING and left out.
- No other company's logo, trademark or character.
- **Measurement is planned, not done.** You write the measurement plan; tracking, publishing and the numbers are the user's, in `handoff.md`.

## Checks

- The economics recomputed in `strategy.md`: break-even return on ad spend = price ÷ (price − cost per unit), written with the numbers used.
- Every shop photo next to its reference at the same size: the product's color matches; sizes exactly 1600×2000 and 1:1.
- Each ad cut's length measured on the export: exactly 15 or 30 s; the price on screen ≥ 2 s and equal to `{{PRICE}}`.
- Loudness and true peak of every mix measured.
- Text legible at phone size: a frame of each video and each static rendered at 360 px wide and read.
- Every vertical file overlaid with the safe zones from social-formats.
- The app's missing-fonts check on every project: no fallback font.
- Every on-screen fact found on the proof sheet; every link has a row in the UTM table.
- Every prompt in `prompts.md` names the packshot as its reference and appears in `handoff.md` with its `assets/takes/` folder.
- Every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
