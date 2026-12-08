---
name: Course or education launch campaign
category: Full campaigns
description: A launch campaign for a course, workshop, school or programme from waitlist to enrolment close, planned first and made phase by phase with a review after each: promise and plan, talking-head videos with b-roll, lesson carousels, a webinar deck, statics, stories, handoff pack.
skills: marketing-strategy, campaign-plan, brand-kit, ad-creative, promo-video, broll-cutaways, carousel, pitch-deck, graphic-design, social-formats, ad-variants, creative-review, delivery-handoff
plan_first: true
---
Plan and make the launch campaign for the course `{{PRODUCT}}` by `{{BRAND}}`, enrolling from `{{START_DATE}}` to `{{END_DATE}}`: one honest promise for `{{AUDIENCE}}`, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, carried from the waitlist through a free lesson to the last day of enrolment, built from the instructor's own footage and the real course content. Use marketing-strategy and campaign-plan for the promise and the plan; brand-kit and ad-creative for the system and the hooks; promo-video and broll-cutaways in FilmCraft for the talking-head videos; carousel and graphic-design in FigCraft with social-formats for the carousels, statics and stories; pitch-deck in DeckCraft for the webinar deck; ad-variants for the tests; creative-review and delivery-handoff at the end.

## Inputs

- `{{PRODUCT}}` — the course's name (required).
- `{{BRAND}}` — the school, company or instructor brand (required).
- `{{OUTCOME}}` — what a participant knows or can do afterwards, concrete and true (required).
- `{{FORMAT}}` — online or in person, length, number of lessons, how it is taught (required).
- `{{INSTRUCTOR}}` — who teaches and their real experience (required).
- `{{PRICE}}` — the price with its currency, and any payment plan (required).
- `{{START_DATE}}` and `{{END_DATE}}` — when enrolment opens and closes, with times (required).
- `{{SEATS}}` — the number of places, only if it is really limited (optional).
- `{{FREE_LESSON}}` — the free lesson or webinar, its date and time (optional; default: proposed in phase 2).
- `{{OBJECTIVE}}` — the one result, with a number (required; if it is missing, phase 1 proposes one marked ASSUMPTION).
- `{{KPI}}` — the main measure (default: enrolments, with waitlist sign-ups and free-lesson attendance as stage measures).
- `{{AUDIENCE}}` — who it is for, and who it is not for (optional; default: from the material).
- `{{KEY_MESSAGE}}` — the one promise (optional; default: written in phase 1 from `{{OUTCOME}}`).
- `{{CHANNELS}}` — where it runs (optional; default: the instructor's social accounts, email to the waitlist, paid social, and one partner or community).
- `{{BUDGET}}` — the ad budget (optional).
- `{{CTA}}` and `{{URL}}` — the call to action and the enrolment page (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the instructor).
- `{{MARKET}}` — where it runs (default: from the material); `{{LANGUAGE}}` — of all copy (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the course).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — the instructor talking to camera, ideally short answers to the audience's questions, with a transcript or SRT if there is one (required for the videos).
  - `lessons/` — the real course content: slides, notes, exercises (required for the carousels and the webinar deck).
  - `photos/` — the instructor, workshops, the work participants made, with consent (optional).
  - `brand/` — the logo and the fonts.
  - `proof.txt` — past participants' results and testimonials, verbatim, with their written permission; or "first cohort" (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap, and the proof sheet.
2. `strategy.md` — the outcome in one verifiable sentence, who it is not for, the audience's main obstacle to enrolling (the insight), `{{KEY_MESSAGE}}`, the position from the instructor's real experience.
3. `campaign-plan.md` — waitlist, free lesson, enrolment open, last day, × channels; the email flow (announcement, free lesson, enrolment opens, questions and answers, last day), the asset list per channel and date, and the measurement plan: KPIs per stage, a UTM table for every link, the tracking that must be live before any spend, the report template.
4. `brand.json` (fonts for the lesson slides too) and `concepts.md` with angles by awareness stage and hooks in the instructor's voice.
5. Three talking-head videos `{{SLUG}}_talking-head-<n>_<length>s_<w>x<h>.mp4`, 30–60 s each, at 1080×1920 and 1080×1080, captions burned in and as SRT, a poster PNG each.
6. Three lesson carousels of 7 slides at 1080×1350 with their captions.
7. The webinar deck (about 45 minutes) as `.pptx`, `.pdf` and a PNG per slide, with speaker notes.
8. Statics at 1080×1080 and 1080×1350, stories at 1080×1920 for enrolment opening and the countdown to closing, and a 15 s last-day video cut from the footage.
9. The variants and `variants.csv`.
10. `review-<file>.md` per final and `review.md` with the results of **Checks**.
11. The pack: `deliverables/<stage>/<channel>/`, `source/`, `contact-sheet.pdf`, `README.md` with the publishing dates.
12. `handoff.md` — what only the user does: publishing by date, loading the email flow, running the free lesson, setting up the tracking, new footage when a planned video has no usable take (with its script and shot list), reading the numbers, and every MISSING item.

## Phases

1. **Brief, promise and strategy** — delivers `brief.md` and `strategy.md`: the outcome in one verifiable sentence, who it is not for, the main obstacle, one message, the instructor's real position; review: the promise is realistic and verifiable.
2. **Campaign plan** — delivers `campaign-plan.md`: the stages by day, the email flow with one goal per email, ads, the asset list and the measurement plan; review: every email has one job; the KPI is enrolments, not views.
3. **Brand kit and concepts** — delivers `brand.json` and `concepts.md`: angles for those unaware of the problem, aware of it and comparing solutions, headlines, hooks picked from the footage; review: the hooks sound like the instructor, not like an ad.
4. **Talking-head videos** — delivers three videos, one idea each, from the footage: the hook on frame 1, jump cuts, captions, b-roll cutaways from the slides, workshops and details, cut in on the thing named; review: the face stays on screen for the hook and every claim; each video's idea is clear.
5. **Lesson carousels** — delivers three mini-lesson carousels from `lessons/`, each valuable without enrolling, with a CTA to the free lesson; review: the content is accurate; one idea per slide.
6. **Webinar deck** — delivers the deck: teaching first, an example, questions, the offer at the end, with speaker notes; review: value comes before the offer; the offer is clear and true.
7. **Statics, stories and last-day video** — delivers the statics, the enrolment and countdown stories, and the 15 s last-day video (or its script and shot list in `handoff.md` when no take fits); review: dates, times and price are right; no fake panic.
8. **Variants** — delivers hook variants of the best talking head, 3 headlines for the static, and `variants.csv`; review: one change per variant, each with its hypothesis.
9. **Review and fixes** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, and `review.md`; review: every claim about the outcome.
10. **Handoff pack** — delivers the pack and `handoff.md`; review: the README reads as the publishing schedule and every row has its file.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the footage or the lesson content is missing, phase 1 lists it as MISSING and the phases that need it do not start; never substitute a generated presenter for the instructor.

## Talking-head structure

- 0–3 s: the hook, the instructor's own words, face on screen.
- Then one idea: the problem, the explanation, one example; a re-hook every 5–8 s (a question, a cut-in, a visual) (skill promo-video).
- The last 3–5 s: the CTA to the free lesson or enrolment, face on screen.
- B-roll covers at most a third of the length, never the hook, a claim or the CTA (skill broll-cutaways); the final length equals the edited base exactly.
- Mix: the voice at −14 LUFS integrated, true peak at most −1 dBTP; a bed, if any, well under the voice.

## Craft rules

- **One promise.** `{{KEY_MESSAGE}}` follows from `{{OUTCOME}}` and appears unchanged in every piece.
- **Insight first.** The audience's real obstacle (time, doubt, past failure, price) from the material; inferred is ASSUMPTION.
- **The best ad is a piece of the course.** Carousels and the free lesson really teach, from `lessons/`.
- **No promise of income, results or guaranteed outcomes**; testimonials only verbatim, with written permission; a first cohort sells the instructor's real experience and the content.
- "Limited places" only when `{{SEATS}}` is set; a countdown counts to the real `{{END_DATE}}`.
- Every asset has a job: a stage, a channel, a date and the KPI it feeds; nothing is made that is not on the asset list.
- **Facts** (results, numbers, credentials, prices, dates) only from the material or the user's words, with their source; missing means MISSING and left out.
- Real people only with consent; no other company's logo, trademark or character.
- **Measurement is planned, not done.** Tracking, sending, publishing and the numbers are the user's, in `handoff.md`.

## Checks

- Each talking head's length measured against its edited base: equal to the frame; the b-roll share computed from the cut list (at most a third).
- A frame at the hook, at every claim and at the CTA of each video: the face is on screen.
- Captions against the audio: every line in sync within 3 frames.
- Loudness and true peak of every mix measured.
- Text legible at phone size: each slide, static and story rendered at 360 px wide and read; safe zones from social-formats overlaid.
- Every date, time and price in every file listed in `review.md` and matched to the brief.
- Every claim about the outcome found in `{{OUTCOME}}` or `proof.txt`.
- DeckCraft's missing fonts empty; FigCraft and FilmCraft font checks clean.
- Every link has a row in the UTM table; every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
