---
name: Always-on content month
category: Full campaigns
description: A month of regular posts from little filming, planned first and made phase by phase with a review after each: content pillars and a measurement plan, a calendar in GridCraft, a shoot list, templates, four weeks of posts in two batches, a numbers sheet, handoff pack.
skills: campaign-plan, brand-kit, ad-creative, carousel, promo-video, broll-cutaways, music-for-video, graphic-design, social-formats, data-report, creative-review, delivery-handoff
plan_first: true
---
Plan and make four weeks of content for `{{BRAND}}`, starting `{{START_DATE}}`: one message for `{{AUDIENCE}}` held through three or four content pillars, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, published at the rhythm in `{{CADENCE}}`, with the same material reused across formats instead of filming again. Use campaign-plan for the pillars, cadence and measurement; data-report in GridCraft for the calendar and the numbers sheet; brand-kit and ad-creative for the system and the hooks; carousel, graphic-design and social-formats in FigCraft for the posts and stories; promo-video and broll-cutaways in FilmCraft with music-for-video in SoundCraft for the reels; creative-review and delivery-handoff at the end.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{PRODUCT}}` — what it sells: a product, a service or an app (required).
- `{{START_DATE}}` — the first day of the four weeks (required).
- `{{CADENCE}}` — the networks and how often each posts (optional; default: proposed in phase 1 from the brand's current rhythm, marked ASSUMPTION).
- `{{KEY_DATES}}` — dates in the four weeks that matter to the brand (promotions, events, occasions), each from the user (optional).
- `{{PILLARS}}` — the content pillars, if the brand already has them (optional; default: three or four written in phase 1).
- `{{OBJECTIVE}}` — the one result for the month, with a number (required; if it is missing, phase 1 proposes one marked ASSUMPTION).
- `{{KPI}}` — the main measure (default: saves and shares per reach for each post, and the sign-ups, enquiries or sales the brand gets from social).
- `{{AUDIENCE}}` — who follows and who should (optional; default: from the material).
- `{{KEY_MESSAGE}}` — the one thing the month says (optional; default: from the brand's position, written in phase 1).
- `{{SHOOT_HOURS}}` — how long the one shoot day can last (optional; default: half a day, marked ASSUMPTION).
- `{{CTA}}` and `{{URL}}` — the main call to action and its link (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the brand and its best posts).
- `{{MARKET}}` — where the audience is (default: from the material); `{{LANGUAGE}}` — of all copy (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the brand and the month).
- Material in `{{MATERIAL_FOLDER}}`:
  - `photos/` — product, place and people photos, with consent (required).
  - `footage/` — video already filmed, with a transcript or SRT for talking heads if there is one (optional; without it, reels are built from photos or wait for the shoot day, which is a later job).
  - `brand/` — the logo and the fonts; `brand.json` if the brand has one.
  - `best/` — earlier posts that worked, with their numbers (optional).
  - `proof.txt` — the facts posts may state, each with its source.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap.
2. `campaign-plan.md` — the pillars and their share of posts, the cadence per network, the measurement plan (the numbers to read per post and when, a UTM table for every link, the decision rules for what to make more of, the weekly report template).
3. `{{SLUG}}_calendar.xlsx` and `.csv` from GridCraft: date, network, format, pillar, topic, hook, file, status, one row per post and story set.
4. `shoot-list.md` — for the one shoot day: talking-head questions each with its first sentence, b-roll shots, photos, ordered by location so it fits `{{SHOOT_HOURS}}`, each tied to calendar rows.
5. Templates in FigCraft as components: carousel slide, tip post, reel cover, story set (question, poll, behind the scenes), end card; and one music bed from SoundCraft used all month.
6. Every post of weeks 1–4 the material allows, in `deliverables/week-<n>/<network>/`: carousels at 1080×1350 (PNG, and PDF for LinkedIn), statics at 1080×1350 or 1080×1080, reels `{{SLUG}}_w<n>-<topic>_<length>s_1080x1920.mp4` with captions burned in and a cover PNG, stories at 1080×1920; `captions.md` per week with the post texts.
7. `contact-sheet-week-<n>.png` — one page per week with every post.
8. `{{SLUG}}_numbers.xlsx` — the numbers sheet: a row per post with empty columns for the numbers the user reads, and formulas for the rates the measurement plan names.
9. `review-<file>.md` per final and `review.md` with the results of **Checks**.
10. The pack: `deliverables/`, `source/` (templates kept for next month), `contact-sheet.pdf`, `README.md` by publishing date.
11. `handoff.md` — what only the user does: the shoot day by `shoot-list.md`, publishing by the calendar, filling `{{SLUG}}_numbers.xlsx`, and after two weeks sending the sheet back for a new job that revises weeks 3 and 4 and turns the posts that won into ads; every post that waits for footage, and every MISSING item.

## Phases

1. **Brief, pillars and measurement** — delivers `brief.md` and `campaign-plan.md`: the audience and its insight, one message, three or four pillars with their share, the cadence, the measurement plan; review: the pillars cover benefit, proof, the people behind the brand and the community, not only selling; the KPI is not likes.
2. **Calendar** — delivers the calendar sheet for the four weeks, every row with a pillar, a topic, a hook and a format, `{{KEY_DATES}}` in place; review: the rhythm is one the brand can keep; each week mixes the pillars.
3. **Shoot list** — delivers `shoot-list.md`, tied to the calendar; review: realistic for one day; everything the calendar needs from a camera is on the list.
4. **Templates and sound** — delivers the template components with an example each and the music bed; review: the templates differ by pillar but are clearly one family.
5. **Weeks 1 and 2** — delivers every post of the first two weeks the material allows, the captions and the weekly contact sheets; review: every reel has its hook on frame 1; the captions sound like the brand; nothing is a copy of another post.
6. **Weeks 3 and 4** — delivers the posts of the last two weeks with new hooks and at least one format not yet used, and the posts for `{{KEY_DATES}}`; review: it is not a copy of the first two weeks; every date is right.
7. **Review and fixes** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, and `review.md`; review: the scores and every fact against its source.
8. **Handoff pack and numbers sheet** — delivers the pack, `{{SLUG}}_numbers.xlsx` and `handoff.md`; review: every calendar row has its file or a "waits for the shoot" line; the sheet is ready to fill.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the photos are missing, phase 1 lists them as MISSING and no production phase starts without them; posts that need footage not yet filmed are marked in the calendar and named in `handoff.md`, never faked with stock or generated people.

## Post formats

- **Carousel:** 5–10 slides, the first works alone in the feed, one idea per slide, the CTA on the last (skill carousel).
- **Reel:** 15–45 s, the hook on frame 1 and in the first 1.5 s, a re-hook every 3–5 s, captions burned in, the same bed and caption style all month (skills promo-video and broll-cutaways), the voice at −14 LUFS integrated, true peak at most −1 dBTP.
- **Static:** one focal point, one message, the brand's colors in proportion (skill graphic-design).
- **Story set:** 3–5 frames, one with an interactive sticker area kept in the safe zone (skill social-formats).

## Craft rules

- **One message** through the month; each pillar is a way of saying it, not a new message.
- **Insight first.** What the audience saves, shares and asks about, from `best/` and the material; inferred is ASSUMPTION.
- **Pillars stay fixed for the month** and each week mixes them by their share; the calendar is the asset list.
- **Reuse over reshoot**: one shoot day, one talking-head answer becomes a reel, a quote post, a carousel and a story.
- One family: the same templates, fonts, colors, bed and caption style all month, varied by pillar only.
- Every post has a job: a pillar, a network, a date and the KPI it feeds; nothing is made that is not in the calendar.
- **Facts** (results, numbers, prices, quotes, dates) only from `proof.txt` or the user's words, with their source; missing means MISSING and left out.
- Real people only with consent; generated people, if any, fictional and labelled; no other company's logo, trademark or character.
- **Measurement is planned, not done.** You make the numbers sheet; reading the numbers and deciding the winners are a later job, named in `handoff.md`.

## Checks

- Every calendar row has a file, a "waits for the shoot" line or a MISSING line; every file has its row.
- The pillar shares counted from the calendar and matched to `campaign-plan.md`.
- Each reel's length measured; its first frame is the hook; captions in sync with the audio within 3 frames; loudness measured.
- Text legible at phone size: each slide, static, story and reel frame rendered at 360 px wide and read; safe zones from social-formats overlaid.
- The shoot list's estimated minutes per item added up: within `{{SHOOT_HOURS}}`.
- The numbers sheet's formulas tested on a filled sample row, then cleared.
- The app's missing-fonts check on every project: no fallback font.
- Every date in every file matched to the calendar; every link has a UTM row.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
