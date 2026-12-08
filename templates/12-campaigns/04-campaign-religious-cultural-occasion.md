---
name: Religious or cultural occasion campaign (two waves)
category: Full campaigns
description: A two-wave campaign for a religious or cultural season and its closing celebration, planned first and made phase by phase with a review after each: researched terms and dates, visual system, videos with audio options for audiences that avoid music, daily stories, a greeting, handoff pack. Atmosphere shots are prompts for the user's own AI tool.
skills: marketing-strategy, campaign-plan, brand-kit, ad-creative, storyboard, video-prompts, promo-video, voice-over, music-for-video, graphic-design, social-formats, carousel, creative-review, delivery-handoff
plan_first: true
generator: true
---
Plan and make the `{{OCCASION}}` campaign for `{{BRAND}}` in two waves — the season `{{SEASON}}` from `{{SEASON_START}}` to `{{SEASON_END}}`, then its closing celebration `{{CELEBRATION}}` on `{{CELEBRATION_DATE}}` — for `{{AUDIENCE}}`: one message that serves the occasion first and the brand's real contribution `{{CONTRIBUTION}}` second, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, with the community's own terms, verified dates and audio that respects how the audience treats music. Use marketing-strategy and campaign-plan for the plan; brand-kit and ad-creative for the visual system and the concepts; storyboard and video-prompts for the shots the user generates; promo-video in EffectCraft or FilmCraft with voice-over and music-for-video in SoundCraft for the videos; graphic-design, social-formats and carousel in FigCraft and VectorCraft for the stories and statics; creative-review and delivery-handoff at the end.

## Inputs

- `{{OCCASION}}` — the occasion as the community names it (required).
- `{{SEASON}}`, `{{SEASON_START}}`, `{{SEASON_END}}` — the season of the first wave, as the community names it, and its dates (required).
- `{{CELEBRATION}}`, `{{CELEBRATION_DATE}}` — the closing celebration of the second wave and its date (required; if the occasion has none, the second wave is dropped and the greeting phase with it).
- `{{DATE_SOURCE}}` — the official calendar or authority the user names for every date and daily time (required; dates that depend on an observation are written as expected and confirmed by the user before publishing).
- `{{BRAND}}` — the brand (required).
- `{{CONTRIBUTION}}` — what the brand really offers during the occasion: a product, a service, useful content, a donation (required; only what is real).
- `{{AUDIENCE}}` — who observes or celebrates, and where (required).
- `{{TERMS}}` — the community's terms the campaign uses, with spelling and pronunciation, from the user or a source they name (optional; default: researched in phase 1 and confirmed at its review).
- `{{GREETING}}` — the greeting text for the celebration, exactly as the community writes it, from a verified source the user gives (required for the greeting).
- `{{AUDIO_OPTIONS}}` — which audio versions to make: A no music, B voice only, C music without percussion, D the standard mix (optional; default: A, B and C when part of the audience avoids music or instruments, D otherwise).
- `{{DAILY_TIMES}}` — the daily times the occasion has, if any, that a daily story should show (optional; only from the official timetable in the material).
- `{{PLACES}}` — the cities or regions the daily times are for (required with `{{DAILY_TIMES}}`).
- `{{OBJECTIVE}}` — the one result the brand wants, with a number (optional; default: proposed in phase 1 as ASSUMPTION, with reach of the useful content before sales).
- `{{KPI}}` — the main measure (default: saves and shares of the useful content, then the conversion that fits the contribution).
- `{{KEY_MESSAGE}}` — the one thing the campaign says (optional; default: written in phase 1).
- `{{CHANNELS}}` — where it runs (optional; default: the brand's social accounts, email, and paid only if the plan shows it can stay discreet).
- `{{BUDGET}}` — the ad budget (optional).
- `{{NARRATION}}` — yes or no (default: yes for the season video, in `{{LANGUAGE}}`).
- `{{CTA}}` and `{{URL}}` — the call to action and the link (`{{URL}}` only from the material).
- `{{MARKET}}` — where it runs (default: from the material); `{{LANGUAGE}}` — of all copy and voice (default: the language of the user's words).
- `{{TONE}}` — three words (optional; default: warm, dignified, modest).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the brand and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `brand/` — the logo and the fonts (required).
  - `photos/` and `footage/` — the brand's real product, place or people with their consent (required for the videos).
  - `timetable/` — the official daily timetable for each place in `{{PLACES}}` (required with `{{DAILY_TIMES}}`).
  - `verified/` — any sacred or traditional text, script, calligraphy or symbol the campaign shows, as a graphic file from a verified source, with that source named (optional; without it the campaign shows none).
  - `audio/` — a licensed vocal piece for option B, with its licence (optional).
  - `proof.txt` — the facts the campaign may state (donation amounts and the organisation's consent, prices, opening times), each with its source.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap; the dates with their source; the terms with spelling, pronunciation and source; the words the campaign uses and the words it never uses.
2. `strategy.md` — the brand's real role in the audience's season, the audience and its insight, `{{KEY_MESSAGE}}`, the tone.
3. `campaign-plan.md` — the waves (announcement, the parts of the season, its last days, the celebration, after) × channels, a theme per part, the asset list per channel and day, and the measurement plan: KPIs, a UTM table for every link, the tracking that must be live before any spend, the report template.
4. The occasion block of `brand.json` (accent colors beside the brand's, a decorative pattern drawn in VectorCraft, the story template, the end card) and `concepts.md`.
5. `storyboard.md` with sheets for the season video, and `prompts.md` with a prompt per shot the user generates.
6. The season video `{{SLUG}}_<channel>-<placement>_<15|30>s_<w>x<h>_<audio>.mp4` at 1080×1920 and 1920×1080, one file per audio option, a poster PNG each, the mixes as WAV with stems.
7. The daily story template in FigCraft with fields the user fills each day, and the first seven days filled from the timetable when `{{DAILY_TIMES}}` is set.
8. Three statics (1080×1080, 1080×1350, 1080×1920) and a carousel of useful content at 1080×1350 with its caption.
9. The greeting: `{{SLUG}}_greeting_<6|15>s_<w>x<h>_<audio>.mp4` in 9:16 and 1:1 and a static greeting at 1080×1350.
10. `review-<file>.md` per final and `review.md` with the results of **Checks** and the sensitivity check.
11. The pack: `deliverables/<wave>/<channel>/`, `source/`, `contact-sheet.pdf`, `README.md` as the publishing schedule with every audio option named.
12. `handoff.md` — what only the user does: confirm every date with `{{DATE_SOURCE}}` before publishing; generate the shots in their own AI tool from `prompts.md` and put the takes in `assets/takes/<shot>/` (the cut that uses them is a later job); fill the daily stories; choose the audio option per audience; publish; set up tracking; publish the real donation result afterwards, if there is one.

## Phases

1. **Brief, research and tone** — delivers `brief.md` and `strategy.md`: dates from `{{DATE_SOURCE}}`, the community's terms, the brand's real role, the insight, one message, the words used and never used; review: every date and term, and whether the role is real and modest.
2. **Campaign plan by waves** — delivers `campaign-plan.md`: a theme for each part of the season, its last days, the celebration and after, organic first, paid only if discreet, partners only by agreement, more content that gives than content that sells, and the measurement plan; review: the balance of giving and selling; nothing urges or discounts the occasion itself.
3. **Visual system and concepts** — delivers the occasion block of `brand.json` shown on one story and one 4:5 post, and `concepts.md` with three concepts, one recommended; review: the pattern is clean geometry with nothing that resembles letters or sacred symbols; the product is not in the foreground of every piece.
4. **Storyboard and shot prompts** — delivers `storyboard.md`, the sheets and `prompts.md` for the generated shots; review: every shot respects what the occasion allows at that time of day; generated people are fictional and shown as the community would find respectful; no worship is a prop.
5. **Season video and audio options** — delivers the 15 and 30 s cuts built from the material and the visual system, a narrator test of every term before the narration, and one mix per audio option; review: the pronunciation of every term; option A holds no instrument at all; nothing hits over a solemn moment.
6. **Daily stories, statics and carousel** — delivers the story template, the first seven days if there are daily times, the statics and the carousel; review: every time against the official timetable; the useful content is accurate and makes no health promise.
7. **Celebration greeting** — delivers the 6 and 15 s greeting in every audio option and the static greeting; review: `{{GREETING}}` exactly as the source writes it; it greets, it does not sell.
8. **Review and fixes** — delivers `review-<file>.md` for every final, the sensitivity check (terms, dates, times, script, symbols, people, tone, audio) in `review.md`, and every finding fixed as a new version; review: the sensitivity check first, then the design scores.
9. **Handoff pack** — delivers the pack and `handoff.md`; review: every audio option clearly named; every README row has its file; the dates to confirm are listed.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the timetable or the verified files a piece needs are missing, that piece is listed as MISSING and is not made with invented times or generated script.

## Video structure

| Cut | Opening | The occasion | The brand's part | End card |
|---|---|---|---|---|
| 15 s | 0.0–3.0 s | 3.0–8.0 s | 8.0–12.0 s: `{{CONTRIBUTION}}` | 12.0–15.0 s |
| 30 s | 0.0–4.0 s | 4.0–14.0 s | 14.0–24.0 s | 24.0–30.0 s |
| Greeting 6 s | 0.0–1.5 s: the pattern builds | 1.5–4.5 s: `{{GREETING}}` | — | 4.5–6.0 s: the logo, small |
| Greeting 15 s | 0.0–3.0 s | 3.0–11.0 s: `{{GREETING}}` and a line of thanks | — | 11.0–15.0 s |

Narration at most 2.5 words a second of speaking time and none over the end card: about 30 words for 15 s, 60 for 30 s.

## Audio options

- **A — no music:** narration (if any) and natural ambience only; no instrument, no synth tone, no musical sound effect.
- **B — voice only:** the narration, or the licensed vocal piece from `audio/`; no instruments.
- **C — music without percussion:** a soft bed in SoundCraft (skill music-for-video), no drums or percussive hits.
- **D — the standard mix**, only for audiences with no such restriction.
- Every option mixed to −14 LUFS integrated, true peak at most −1 dBTP, and delivered under the same picture. No recorded worship (prayer, recitation, chant, hymn) as a bed or an effect in any option.

## Craft rules

- **The occasion first.** It is not a sale: value first (togetherness, giving, rest, reflection — whatever the season means to this community, from the research), the brand in service of it; no "occasion discount" on everything, no aggressive urgency.
- **One message.** `{{KEY_MESSAGE}}` is one idea in both waves: the season wave serves it quietly, the celebration wave greets.
- **The community's own words.** Use `{{TERMS}}` as the community writes and says them; the narrator is tested on every term before the narration is recorded.
- **Dates and times from the official source only.** Every date from `{{DATE_SOURCE}}`, every daily time from the timetable for its place; nothing computed, rounded or copied from another place.
- **No generated sacred content.** No generated sacred text, script, calligraphy or symbol; one the campaign needs comes from `verified/` with its source. Decorative patterns are drawn in VectorCraft from plain geometry and contain nothing that reads as letters or a religious symbol.
- **Worship is never a prop**: no shot stages prayer or a rite for the product; people are fictional (generated) or real with consent, dressed and shown as the community would find respectful.
- **Giving only as it is.** A donation names the real amount and the real organisation, with its consent; a share of sales only as the material states it.
- **Facts** (amounts, prices, opening times) only from `proof.txt` or the user's words, with their source; missing means MISSING and left out.
- Generated people are fictional, never shown as customers, and labelled as the platform requires. No other company's logo, trademark or character.
- **Measurement is planned, not done.** Tracking, publishing and the numbers are the user's, in `handoff.md`.

## Checks

- Every date and daily time in every file listed in `review.md` with its source line from `{{DATE_SOURCE}}` or the timetable.
- Every term in every file and in the narration against `brief.md`; the narrator test played back and the transcript compared.
- The audio of option A and option B listened through and their stems checked: no instrument track; option C has no percussion track.
- Loudness and true peak of every mix measured.
- Each video's length measured: exactly 6, 15 or 30 s; the narration within its window.
- The pattern zoomed at 400 %: regular, closed shapes, nothing letter-like; every shown script or symbol is a file from `verified/`.
- `{{GREETING}}` in every file compared character by character with its source.
- Text legible at phone size: each story and static rendered at 360 px wide and read; safe zones from social-formats overlaid.
- The app's missing-fonts check on every project, and every script the campaign sets rendered without boxes.
- Every link has a row in the UTM table; every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
