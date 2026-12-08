---
name: Mobile app launch campaign
category: Full campaigns
description: A launch campaign for a mobile app or a major new version, planned first and made phase by phase with a review after each: strategy and measurement plan, store assets, 6/15/30 s videos from real screen recordings, statics, carousel, variants, handoff pack.
skills: marketing-strategy, campaign-plan, brand-kit, ad-creative, app-store-assets, promo-video, music-for-video, voice-over, graphic-design, social-formats, carousel, ad-variants, creative-review, delivery-handoff
plan_first: true
---
Plan and make the launch campaign for the app `{{PRODUCT}}` by `{{BRAND}}`: one message for `{{AUDIENCE}}`, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, carried through the store listings, short videos, statics and a carousel, all built from the app's real screens. Use marketing-strategy and campaign-plan for the plan; brand-kit and ad-creative for the system and the concepts; app-store-assets in FigCraft for the stores; promo-video in EffectCraft or FilmCraft with music-for-video in SoundCraft (and voice-over only when narration is asked) for the videos; graphic-design, social-formats and carousel for the statics; ad-variants for the tests; creative-review and delivery-handoff at the end.

## Inputs

- `{{PRODUCT}}` — the app's name as it appears in the stores, and what it does in one sentence (required).
- `{{BRAND}}` — the company or developer behind it (required).
- `{{FEATURES}}` — up to three real features of the version being launched (required; only these appear in the campaign).
- `{{PLATFORM}}` — iOS, Android or both (required: it decides the store assets).
- `{{OBJECTIVE}}` — the one business result, with a number and a date (required; if it is missing, phase 1 proposes one marked ASSUMPTION).
- `{{KPI}}` — the main measure (default: installs, with cost per install and one first in-app action as the quality measure).
- `{{AUDIENCE}}` — who it is for and the moment they need it (optional; default: from the material).
- `{{KEY_MESSAGE}}` — the one thing the campaign says, a single idea (optional; default: written in phase 1).
- `{{LAUNCH_DATE}}` — the release date (required for the schedule); `{{DEADLINE}}` — when the files are due (optional).
- `{{CHANNELS}}` — where the campaign runs (optional; default: the stores, the brand's own social accounts, paid social and at least one external channel, chosen in phase 2).
- `{{BUDGET}}` — the ad budget and its currency (optional; without it the plan uses a test budget marked ASSUMPTION).
- `{{OFFER}}` — a launch offer, only if there really is one (optional).
- `{{CTA}}` and `{{URL}}` — the call to action and the store or landing link (`{{URL}}` only from the material).
- `{{NARRATION}}` — yes or no (default: no; every video works without sound anyway).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{MARKET}}` — where it runs (default: from the material); `{{LANGUAGE}}` — of all copy and voice (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the app's name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `recordings/` — screen recordings of the real app at the device's native resolution, with a clean status bar and a demo account (required).
  - `screenshots/` — current screens of the app (optional; frames from the recordings otherwise).
  - `brand/` — the app icon, the logo (SVG or PNG) and the fonts.
  - `proof.txt` — the facts the campaign may state (ratings, user numbers, press, quotes of beta testers who agreed to be quoted), each with its source.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap, and the proof sheet (each fact with its source).
2. `strategy.md` — the position, the positioning statement, the audience and its insight, `{{KEY_MESSAGE}}`, the first weak funnel element and the target cost per install from the economics.
3. `campaign-plan.md` — the stages × channels grid, the channel plan, the asset list per channel (asset, placement, size, stage, skill, due date) and the measurement plan: KPIs per stage, a UTM table for every link, the tracking that must be live before any spend, and the weekly report template.
4. `brand.json` and `concepts.md` (angles, headlines, three concepts, scored hooks, the recommendation).
5. Store assets in `deliverables/app-store/` and `deliverables/google-play/` (only the stores in `{{PLATFORM}}`): the screenshot set per required size, the Play feature graphic, and the app preview video when the recordings meet the store's specs (its storyboard in `brief.md` otherwise).
6. Videos `{{SLUG}}_<channel>-<placement>_<6|15|30>s_<w>x<h>.mp4` at 1080×1920 and 1920×1080, a poster PNG per video, the mix as WAV with stems.
7. The main static of each tested concept at 1080×1080, 1080×1350 and 1080×1920, and a 6-slide carousel at 1080×1350 with its caption.
8. The variants and `variants.csv` (file, the one thing changed, hypothesis).
9. `review-<file>.md` per final and `review.md` with the results of **Checks**.
10. The pack: `deliverables/<channel>/`, `source/`, `contact-sheet.pdf`, `README.md`.
11. `handoff.md` — what only the user does: store upload, the publishing schedule by date, setting up the tracking in the measurement plan, reading the numbers and when to send them back for an optimisation job, and every MISSING item.

## Phases

1. **Brief and strategy** — delivers `brief.md` and `strategy.md`: objective and KPI, audience and insight, one position, one message, the first weak funnel element, the target cost per install; review: the objective and the message — one idea, true for the app, understood by a stranger in five seconds.
2. **Campaign plan** — delivers `campaign-plan.md`: pre-launch (waitlist), launch, first weeks and sustain across own and external channels, the budget per funnel stage with a test budget of 3–5 × the target cost per install per concept, the asset list per channel and the measurement plan; review: the KPI is installs and their quality, not likes; an external channel is in; every channel has its assets.
3. **Brand kit and concepts** — delivers `brand.json` and `concepts.md`: 3–5 angles, 15–20 headlines, three concepts with a key visual, 5+ scored hooks, one recommended; review: the recommended concept and its hooks; every claim is on the proof sheet.
4. **Store assets** — delivers the screenshot sets, the feature graphic and the app preview (or its storyboard); review: headlines are benefits, not feature names; the first two screenshots tell the story alone; the UI is real.
5. **Videos** — delivers the 6, 15 and 30 s cuts of the recommended concept in 9:16 and 16:9 with music (and narration if asked), after you reviewed a half-resolution preview; review: the first second shows the app's main action; every tap lands with the UI's reaction; it works muted.
6. **Statics and carousel** — delivers the main statics in three ratios and the carousel; review: one focal point per ad, text readable at phone size, the CTA inside the safe zone.
7. **Variants** — delivers 3 hook variants of the main video, 3 headline variants of the main static and `variants.csv`; review: each variant changes one thing and has a hypothesis.
8. **Review and fixes** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, and `review.md`; review: the scores and the before/after of each fix.
9. **Handoff pack** — delivers the pack and `handoff.md`; review: every README row has its file; the handoff lists everything only the user can do.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the screen recordings are missing, phase 1 lists them as MISSING and no video or store phase starts without them.

## Video structure

| Cut | Hook | Middle | Proof | End card |
|---|---|---|---|---|
| 6 s | 0.0–4.5 s: the main action in the app, the headline | — | — | 4.5–6.0 s |
| 15 s | 0.0–2.0 s | 2.0–10.0 s: the main action and its result | 10.0–12.5 s | 12.5–15.0 s |
| 30 s | 0.0–3.0 s | 3.0–7.0 s: the moment of need; 7.0–22.0 s: the three features, 5 s each | 22.0–26.0 s | 26.0–30.0 s |

With no fact in `proof.txt` the proof section goes to the middle. The end card holds the icon, `{{CTA}}`, the store badges the stores' brand rules allow, and `{{URL}}` when it exists.

## Craft rules

- **One message.** `{{KEY_MESSAGE}}` is one idea; the store set, every video and every static say it in their own way.
- **Insight first.** The insight is a truth about the audience that the material supports (a review, a comment, the user's words); one you infer is ASSUMPTION.
- **Every asset has a job**: a stage, a placement and the KPI it feeds. An asset not on the list is not made; a listed one not made is MISSING in the README.
- **Real UI only**, from the recordings and screenshots, never redrawn or generated; no feature the app does not have; no personal data on screen; system dialogs and errors cut out.
- The hook is the app doing its main thing, never the logo; captions burned in; music at about 120 BPM with a hit on every tap that matters (skill music-for-video), mixed to −14 LUFS integrated, true peak at most −1 dBTP.
- Store sizes, device frames and the rules for text over the UI come from the skill app-store-assets; social sizes and safe zones from social-formats.
- One system: the same fonts, colors, end card and CTA wording everywhere; each format composed, not cropped.
- **Facts** (ratings, user numbers, prices, awards, quotes) only from `proof.txt` or the user's words, with their source; missing means MISSING and left out. No fake reviews.
- Generated people are fictional, never shown as users, and labelled as the platform requires; real people only with consent, as material. No other company's logo, trademark or character.
- **Measurement is planned, not done.** You write the measurement plan; setting up tracking, running the ads and reading cost per install are the user's, in `handoff.md`.

## Checks

- Every cut's length measured on the export: exactly 6, 15 or 30 s; the sections at the times in the table.
- A frame at the hook, at each tap and on the end card, side by side: every tap's UI reaction within 2 frames.
- Loudness and true peak of every mix measured.
- Text legible at phone size: a frame of each video and each static rendered at 360 px wide and read.
- Every vertical file overlaid with the safe zones from social-formats: no text, logo or CTA under the platform's controls.
- Store files against the app-store-assets reference: exact pixel sizes, PNG or JPG without an alpha channel.
- The app's missing-fonts check on every project: no fallback font.
- Every on-screen fact found on the proof sheet; every link in the asset list has a row in the UTM table.
- Every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
