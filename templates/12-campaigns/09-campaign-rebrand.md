---
name: Rebrand campaign
category: Full campaigns
description: A campaign to reveal and roll out a brand's new look, name or position, planned first and made phase by phase with a review after each: strategy, new brand kit, rollout plan, templates for every format, a 30/60 s reveal film, before/after carousel and FAQ, team deck, replaced profiles, handoff pack.
skills: marketing-strategy, brand-kit, campaign-plan, graphic-design, social-formats, spec-ad, voice-over, music-for-video, carousel, pitch-deck, app-store-assets, creative-review, delivery-handoff
plan_first: true
---
Plan and make the rebrand campaign for `{{BRAND}}` (becoming `{{NEW_NAME}}` when the name changes), revealed on `{{LAUNCH_DATE}}`: one message that tells `{{AUDIENCE}}` what changes (`{{CHANGES}}`), why (`{{REASON}}`) and what stays (`{{WHAT_STAYS}}`), aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, carried through a reveal film, a before/after carousel, a team deck and new templates and profiles for every place the brand appears. Use marketing-strategy for the new position; brand-kit for the new `brand.json`; campaign-plan for the rollout; graphic-design and social-formats in FigCraft for the templates and profiles; spec-ad in EffectCraft with voice-over and music-for-video in SoundCraft for the film; carousel for the before/after; pitch-deck in DeckCraft for the team deck; app-store-assets when the brand has an app; creative-review and delivery-handoff at the end.

## Inputs

- `{{BRAND}}` — the brand's current name (required); `{{NEW_NAME}}` — the new name, if the name changes (optional).
- `{{CHANGES}}` — what changes: logo, colors, fonts, name, position (required).
- `{{REASON}}` — the real reason that may be stated publicly (required).
- `{{WHAT_STAYS}}` — what stays the same for existing customers: the product, the price, the people, the app, the service (required).
- `{{LAUNCH_DATE}}` — the reveal date (required); `{{DEADLINE}}` — when the files are due (optional).
- `{{AUDIENCE}}` — who must hear it, in order: the team, partners, existing customers, new audiences (optional; default: in that order).
- `{{OBJECTIVE}}` — the one result, with a number where possible (optional; default: existing customers recognise the brand and understand the change, proposed in phase 1 as ASSUMPTION).
- `{{KPI}}` — the main measure (default: the share of comments and support questions that show confusion, with brand searches and direct traffic against the weeks before).
- `{{KEY_MESSAGE}}` — the one thing the reveal says (optional; default: written in phase 1).
- `{{CHANNELS}}` — where it is revealed (optional; default: the brand's social accounts, email to customers, the website, and the team first).
- `{{NARRATION}}` — yes or no for the film (default: yes, in `{{LANGUAGE}}`).
- `{{CTA}}` and `{{URL}}` — the call to action and the page that explains the change (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the new brand guide).
- `{{MARKET}}` — where it runs (default: from the material); `{{LANGUAGE}}` — of all copy and voice (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — the new brand's, from `brand-new/`; never guessed.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the new name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `brand-old/` — the old logo and guide (required for the before/after).
  - `brand-new/` — the new logo (SVG), the new guide, the fonts (.ttf/.otf) (required).
  - `touchpoints.csv` — every place the brand appears (web, app, packaging, social profiles, email signature, signage, vehicles, uniforms) with an owner (required for the rollout).
  - `screenshots/` — the app's current screens, when there is an app (optional).
  - `proof.txt` — the facts the campaign may state, each with its source.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap.
2. `strategy.md` — the new position and its statement, what an existing customer needs to hear first, the risks (confusion, loss of recognition) and how each is reduced, `{{KEY_MESSAGE}}`.
3. The new `brand.json` (the old kept as `brand-old.json`) and `old-new.pdf`, one FigCraft page comparing logo, colors and fonts.
4. `campaign-plan.md` — the rollout: who hears first and when (team, partners, customers, the public), the reveal day × channels, the FAQ outline, `touchpoints.csv` with a replacement date per place, the asset list per channel, and the measurement plan: the KPI and how it is read, a UTM table for every link, the report template.
5. Templates in FigCraft as components: post 1:1 and 4:5, story 9:16, carousel slide, video thumbnail, LinkedIn cover, email header, video end card; each exported as an example.
6. The reveal film `{{SLUG}}_reveal_<30|60>s_1920x1080.mp4`, composed again at `_1080x1920` and `_1080x1080`, a poster PNG per format, the mix and the sonic logo as WAV with stems, the EffectCraft project and the SoundCraft session.
7. The before/after carousel at 1080×1350 with its post text, and `faq.md` with answers to the questions the reveal will raise.
8. The team and partner deck as `.pptx`, `.pdf` and a PNG per slide, with speaker notes.
9. New profile and cover images for each network, the email signature, and new store screenshots when there is an app.
10. `review-<file>.md` per final and `review.md` with the consistency check.
11. The pack: `deliverables/templates/`, `deliverables/launch/`, `deliverables/internal/`, `deliverables/stores/`, `source/`, `contact-sheet.pdf`, `README.md` as a short brand guide (rules and where everything is).
12. `handoff.md` — what only the user does: telling the team and partners before the reveal, replacing every touchpoint by its date, uploading the profiles and store assets, answering comments in the first days with `faq.md`, reading the KPI, and every MISSING item.

## Phases

1. **Brief and strategy** — delivers `brief.md` and `strategy.md`: the new position, what an existing customer must hear first, the risks and their remedies, one message; review: an existing customer learns at once what the change means for them.
2. **New brand kit** — delivers the new `brand.json`, `brand-old.json` and `old-new.pdf`; review: every font found in every app the campaign uses; colors exact; the logo versions complete.
3. **Rollout plan** — delivers `campaign-plan.md` with the order of audiences, the reveal day, the replacement dates and the measurement plan; review: the team hears first; every touchpoint has an owner and a date.
4. **Templates** — delivers the template set as components with an example each; review: at phone size; the logo's clear space respected; nothing of the old brand left.
5. **Reveal film** — delivers the 30 and 60 s film in three formats, the old mark turning into the new on the downbeat, after you reviewed a half-size preview; review: the new mark lands on the music's peak; the narration promises nothing untrue.
6. **Before/after and FAQ** — delivers the carousel, the post text and `faq.md`; review: the tone shows no self-praise; the FAQ answers the questions customers will really ask.
7. **Team and partner deck** — delivers the deck: why, the new identity, usage rules, where the templates are, the replacement schedule; review: the team can use the templates alone after this deck.
8. **Profiles, covers and store assets** — delivers the new profile and cover images, the email signature and the store screenshots (when there is an app); review: the list of places against `touchpoints.csv`.
9. **Consistency review and fixes** — delivers `review-<file>.md` for every final against the new `brand.json` (colors, fonts, logo versions, clear space), every finding fixed as a new version, and `review.md`; review: not one file with an old font or color.
10. **Handoff pack** — delivers the pack and `handoff.md`; review: the README works as a short brand guide; every row has its file.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted, old assets included. If the new logo, guide or fonts are missing, phase 1 lists them as MISSING and no production phase starts without them.

## Film format

- 1920×1080 master, 30 fps; 100 BPM = 18 frames per beat. 30 s = 900 frames = 50 beats; 60 s = 1800 frames = 100 beats; one camera through 2.5D layers of the brand's world (skill spec-ad).

| # | Station | Beats (30 s / 60 s) | Frames 30 s | Frames 60 s | What happens |
|---|---|---|---|---|---|
| 1 | What the brand is for | 8 / 16 | f0–143 | f0–287 | The camera already moving on f0; the purpose in type. |
| 2 | What stays | 10 / 20 | f144–323 | f288–647 | `{{WHAT_STAYS}}`, in the old brand's world. |
| 3 | The change ★ | 8 / 16 | f324–467 | f648–935 | The old mark turns into the new; the new mark lands on f432 (30 s) or f864 (60 s), a bar's downbeat. The poster frame. |
| 4 | The new world | 14 / 28 | f468–719 | f936–1439 | The new colors, type and `{{CHANGES}}` in use. |
| 5 | End card | 10 / 20 | f720–899 | f1440–1799 | The new logo, the sonic logo, `{{CTA}}` and `{{URL}}`; the camera comes to rest on the last frame only. |

The beats add up to 50 (8 + 10 + 8 + 14 + 10) and 100 (16 + 20 + 16 + 28 + 20). A cinematic build at 100 BPM that peaks on the new mark, a marker at every station, the sonic logo of 2–3 s on the end card; mix to −14 LUFS integrated, true peak at most −1 dBTP. Narration at most 2.5 words a second of speaking time, none from 1 s before to 1 s after the new mark lands and none over the end card: about 55 words for 30 s, 115 for 60 s. Each format is composed, not cropped.

## Craft rules

- **One message.** `{{KEY_MESSAGE}}` says what changes, why and what stays, in one idea; every file repeats it.
- **Insight first.** What existing customers fear in a rebrand (losing what they liked, a price rise, a new owner), from the material; inferred is ASSUMPTION.
- **Recognition before novelty.** What stays is visible in the first posts; the old and new appear side by side before the new stands alone.
- **No self-praise.** Say what is new and what stays; no claim that "everything is better" without proof.
- **The team hears first**, then partners, then customers, then the public.
- Templates matter more than the film: components, filled examples, the new brand only; every font checked in the app that uses it (skill brand-kit, fonts per app).
- Old assets are never deleted or overwritten; new ones get new names.
- Every asset has a job: an audience, a channel, a date and the KPI it feeds; nothing is made that is not on the asset list.
- **Facts** (dates, reasons, numbers) only from the material or the user's words, with their source; missing means MISSING and left out.
- No other company's logo or trademark.
- **Measurement is planned, not done.** Reading the comments, searches and support questions is the user's, in `handoff.md`.

## Checks

- The film's camera velocity measured frame by frame: never 0 before the last frame; the new mark's landing frame measured at f432 or f864, on the music's downbeat within 2 frames.
- Each film export: exactly 900 or 1800 frames; loudness and true peak measured; the narration's word count within its window.
- Every color in every final sampled and matched to the new `brand.json`; no old color.
- Every project's missing-fonts check clean (FigCraft, EffectCraft, DeckCraft); no old font anywhere.
- The logo's clear space measured on every template.
- Text legible at phone size: each template, slide and profile image rendered at 360 px wide and read; safe zones from social-formats overlaid; profile pictures checked as a circle crop.
- Every touchpoint in `touchpoints.csv` has a file or a dated handoff line.
- Every link has a row in the UTM table; every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
