---
name: Local business opening campaign
category: Full campaigns
description: An opening campaign for a local shop, cafe, studio or practice, planned first and made phase by phase with a review after each: neighbourhood strategy, matched photos of the real space, a teaser and an opening video, a print poster and flyer, profile and map-listing images, opening-day stories, handoff pack.
skills: marketing-strategy, campaign-plan, brand-kit, product-photo, ad-creative, promo-video, music-for-video, graphic-design, social-formats, creative-review, delivery-handoff
plan_first: true
---
Plan and make the opening campaign for `{{BRAND}}`, a `{{BUSINESS_TYPE}}` at `{{ADDRESS}}`, opening on `{{LAUNCH_DATE}}`: one message a neighbour remembers in passing, for `{{AUDIENCE}}`, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, carried from a "coming soon" teaser through print in the street, social profiles and the map listing to opening day, all from the real space. Use marketing-strategy and campaign-plan for the plan; brand-kit and ad-creative for the system and the concepts; product-photo in LightCraft for the photos; promo-video in EffectCraft or FilmCraft with music-for-video in SoundCraft for the videos; graphic-design in DesignCraft for print and in FigCraft with social-formats for social; creative-review and delivery-handoff at the end.

## Inputs

- `{{BRAND}}` — the business's name as it is on the sign (required).
- `{{BUSINESS_TYPE}}` — what it is (required).
- `{{ADDRESS}}` and `{{OPENING_HOURS}}` — exactly as they will be published (required).
- `{{LAUNCH_DATE}}` — the opening day (required).
- `{{OFFER}}` — the opening offer, simple and checkable at the till, only if there really is one (optional).
- `{{DIFFERENCE}}` — what really sets it apart from the others nearby, visible to a passer-by (optional; default: found in phase 1 from the material and marked ASSUMPTION).
- `{{PEOPLE}}` — who is behind it and may appear on camera, with their consent (optional; default: nobody on camera).
- `{{OBJECTIVE}}` — the one result for the opening weeks, with a number (required; if it is missing, phase 1 proposes one marked ASSUMPTION).
- `{{KPI}}` — the main measure (default: visits, counted as redeemed opening offers or a code at the till, with map-listing actions as a second measure).
- `{{AUDIENCE}}` — who lives, works or passes nearby, and when (optional; default: from the address and the business type, marked ASSUMPTION).
- `{{KEY_MESSAGE}}` — the one thing the campaign says (optional; default: written in phase 1).
- `{{CHANNELS}}` — where it runs (optional; default: the street (poster, window, flyer), the brand's social accounts, the map listing, and one local partner or medium).
- `{{BUDGET}}` — the budget for print and ads (optional).
- `{{CTA}}` and `{{URL}}` — the call to action and the web or map link (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{MARKET}}` — the town and neighbourhood (default: from the address); `{{LANGUAGE}}` — of all copy (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `brand/` — the logo (SVG preferred for print) and the fonts (required).
  - `photos/` — the shopfront by day, the interior, the products or services, and the fit-out if there are photos of it (required).
  - `footage/` — phone footage of the space and the team, with consent (optional; without it the videos are built from the photos with camera moves).
  - `qr.png` or `qr.svg` — a QR code to `{{URL}}`, made and tested by the user (optional; without it the print has no QR and handoff says so).
  - `proof.txt` — the facts the campaign may state, each with its source.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap.
2. `strategy.md` — who passes when and why they would stop, the real difference, the audience and its insight, `{{KEY_MESSAGE}}`.
3. `campaign-plan.md` — teaser (the fit-out), opening week, after, × channels (street, social, map listing, local partners or media), the asset list per channel and date, the print deadlines worked back from the opening, and the measurement plan: the KPI and how it is counted at the till, a UTM table for every link, the report template.
4. `brand.json` (with what is missing for print, such as a vector logo or a version for dark backgrounds) and `concepts.md`.
5. The photo set: every photo matched in LightCraft, crops per channel; the originals untouched.
6. `{{SLUG}}_teaser_<6|10>s_<w>x<h>.mp4` and `{{SLUG}}_opening_<15|30>s_<w>x<h>.mp4` at 1080×1920 and 1080×1080, a poster PNG each, the mix as WAV with stems.
7. Print: `{{SLUG}}_poster_A3.pdf` (297×420 mm) and `{{SLUG}}_flyer_A6.pdf` (105×148 mm, front and back), from DesignCraft with 3 mm bleed and crop marks, and a PNG preview of each.
8. Social: profile and cover images for each network in the plan, map-listing photos (shopfront, interior, offer), and the first nine posts for the grid.
9. Opening-day stories at 1080×1920, one per moment in the plan, and a story template the team fills on its own.
10. `review-<file>.md` per final and `review.md` with the results of **Checks**.
11. The pack: `deliverables/print/`, `deliverables/<channel>/`, `deliverables/video/`, `source/`, `contact-sheet.pdf`, `README.md`.
12. `handoff.md` — what only the user does: a proof print of the poster and flyer at real size, the print order and its deadline (and the printer's color requirements), the QR code if it is missing, publishing by date, the map-listing update, counting the offers at the till, and every MISSING item.

## Phases

1. **Brief and neighbourhood strategy** — delivers `brief.md` and `strategy.md`: who passes when, why they would stop, the real difference, the insight, one message a neighbour remembers in passing; review: the difference is real and visible, not "quality and friendliness".
2. **Campaign plan** — delivers `campaign-plan.md`: teaser, opening week and after across the street, social, the map listing and a local partner, print deadlines, the asset list and the measurement plan; review: the street is planned as seriously as social; the KPI can be counted at the till.
3. **Brand kit and photo set** — delivers `brand.json` and the matched photos with their crops; review: the photos look like the real place on a good day; the logo works in print and on dark backgrounds, or the gap is named.
4. **Concepts** — delivers `concepts.md` with three concepts, one recommended; review: the recommended concept works on a poster read in two seconds in passing.
5. **Teaser and opening videos** — delivers the teaser (the real shopfront photo graded from day to dusk in EffectCraft, the window lighting up, the date) and the 15/30 s opening video, after you reviewed a half-resolution preview; review: the sign is the real one; the date, address and hours are right and on screen long enough.
6. **Print poster and flyer** — delivers the A3 poster and the A6 flyer as print PDFs and previews; review: the headline reads from 3 metres; bleed, margins and resolution; the QR code, if present, is the user's.
7. **Social, map listing and opening day** — delivers the profile and cover images, the map-listing photos, the first nine posts and the opening-day stories with their template; review: the nine posts read as one grid; the team can fill the template alone.
8. **Review and fixes** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, and `review.md`; review: the print files and every address, date and time.
9. **Handoff pack** — delivers the pack and `handoff.md`; review: print files are separate and clearly named; the README gives the date each file goes to print or is posted.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the photos of the space or the logo are missing, phase 1 lists them as MISSING and no production phase starts without them; never substitute stock or generated imagery for the real place.

## Video structure

| Cut | Hook | Middle | End card |
|---|---|---|---|
| Teaser 6 s | 0.0–1.0 s: the shopfront by day | 1.0–4.0 s: dusk falls, the window lights up | 4.0–6.0 s: "opening" and `{{LAUNCH_DATE}}` |
| Teaser 10 s | 0.0–1.5 s | 1.5–7.0 s | 7.0–10.0 s |
| Opening 15 s | 0.0–2.0 s: the most beautiful detail, not the logo | 2.0–11.0 s: the space, the offer, the people | 11.0–15.0 s: address and hours |
| Opening 30 s | 0.0–3.0 s | 3.0–24.0 s | 24.0–30.0 s |

Warm music fitted to the cuts (skill music-for-video), −14 LUFS integrated, true peak at most −1 dBTP; captions burned in.

## Craft rules

- **One message.** `{{KEY_MESSAGE}}` is one idea a passer-by gets in two seconds; the poster, the videos and the posts all say it.
- **Insight first.** Who walks past, when, and what would make them stop: from the material and the address; inferred is ASSUMPTION.
- **The real place only.** Space, sign, products and people come from the photos and footage; nothing is generated. No "best in town" or any claim the material does not prove.
- **The street counts.** The poster's headline is the message in a few words, its cap height at least 25 mm on the A3 so it reads from 3 metres; the address, hours and date are on every piece.
- Print PDFs from DesignCraft: A3 and A6 at their sizes plus 3 mm bleed, crop marks, text at least 3 mm inside the trim, images at 300 ppi at print size; the printer's color requirements (such as CMYK) go into handoff.
- The opening offer is simple and checkable at the till, and printed exactly as it is given.
- Every asset has a job: a stage, a channel, a date and the KPI it feeds; nothing is made that is not on the asset list.
- **Facts** (address, hours, dates, prices, the offer) only from the user's words or the material, with their source; missing means MISSING and left out.
- Real people only with consent; no other company's logo, trademark or character.
- **Measurement is planned, not done.** Counting at the till, publishing and printing are the user's, in `handoff.md`.

## Checks

- Each print PDF's page size measured: 303×426 mm and 111×154 mm with bleed; crop marks present; every placed image at least 300 ppi at its printed size.
- The poster rendered at 10 % and read: headline, date and address readable; the headline's cap height measured on the page.
- The address, opening hours and date in every file listed in `review.md` and matched to the brief.
- Each video's length measured: exactly 6 or 10, 15 or 30 s; the address and hours on screen at least 2 s.
- Loudness and true peak of every mix measured.
- Text legible at phone size: each post and story rendered at 360 px wide and read; safe zones from social-formats overlaid.
- The nine grid posts laid out three by three and looked at as one.
- The app's missing-fonts check on every project, and DesignCraft's `preflight.run` clean for the print files.
- Every link has a row in the UTM table; every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
