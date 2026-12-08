---
name: Event promotion campaign (conference, concert, fair)
category: Full campaigns
description: A promotion campaign for an event with a date, a programme and tickets or registration, planned first and made phase by phase with a review after each: plan, event identity, a 20 s one-take teaser, speaker cards, programme carousel, countdown, sponsor deck, event-day stories, share packs.
skills: campaign-plan, brand-kit, ad-creative, spec-ad, music-for-video, graphic-design, social-formats, carousel, pitch-deck, ad-variants, creative-review, delivery-handoff
plan_first: true
---
Plan and make the promotion for `{{EVENT}}`, organised by `{{BRAND}}` on `{{EVENT_DATE}}` at `{{VENUE}}`: one reason to come for `{{AUDIENCE}}`, aimed at `{{OBJECTIVE}}` and measured by `{{KPI}}`, carried from the announcement through the programme and the countdown to the event day, with the speakers and partners as a channel of their own. Use campaign-plan for the plan; brand-kit and ad-creative for the event identity and the concepts; spec-ad in EffectCraft with music-for-video in SoundCraft for the teaser; graphic-design, social-formats and carousel in FigCraft for the cards, carousel and stories; pitch-deck in DeckCraft for the sponsor deck; ad-variants for the tests; creative-review and delivery-handoff at the end.

## Inputs

- `{{EVENT}}` — the event's name (required).
- `{{BRAND}}` — the organiser (required).
- `{{EVENT_DATE}}` and `{{VENUE}}` — the dates, times and place, exactly as they will be published (required).
- `{{PROGRAMME}}` — the confirmed speakers or performers and sessions, each confirmed as willing to appear in the promotion (required; from `programme.csv`).
- `{{TICKETS}}` — the ticket prices and their real deadlines (early price, regular, at the door), or free registration (required).
- `{{OBJECTIVE}}` — the one result, with a number (required; if it is missing, phase 1 proposes one marked ASSUMPTION).
- `{{KPI}}` — the main measure (default: tickets sold or registrations, with cost per ticket for paid).
- `{{AUDIENCE}}` — who comes and why (optional; default: from the material and earlier editions).
- `{{KEY_MESSAGE}}` — the one reason to come this year (optional; default: written in phase 1).
- `{{THEMES}}` — the three themes or blocks the teaser travels through (optional; default: the three strongest in the programme).
- `{{SPONSORS}}` — whether sponsors are sought, and the packages and prices if so (optional; default: no sponsor deck).
- `{{CHANNELS}}` — where it runs (optional; default: the event's social accounts, the speakers' and partners' accounts, email to past attendees and registrants, paid social).
- `{{BUDGET}}` — the ad budget (optional).
- `{{CTA}}` and `{{URL}}` — the call to action and the ticket page (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the event).
- `{{MARKET}}` — where it is promoted (default: from the venue); `{{LANGUAGE}}` — of all copy (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the event has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the event).
- Material in `{{MATERIAL_FOLDER}}`:
  - `programme.csv` — sessions with time, room, title, and each speaker's name and title as they want it written (required).
  - `speakers/` — each speaker's or performer's own photo, supplied with permission (required for their card).
  - `brand/` — the event logo and the fonts (required).
  - `past/` — photos from earlier editions and their real attendance numbers (optional).
  - `proof.txt` — the facts the campaign may state (attendance, audience data for sponsors, quotes), each with its source.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap.
2. `campaign-plan.md` — announcement, programme reveals, price deadlines, countdown, event day and after, × channels; speakers and partners as an external channel with a share pack; the email flow to registrants; the asset list per channel and date; the measurement plan: KPIs, a UTM table for every link (one per speaker's share link), the tracking that must be live before any spend, the report template.
3. `brand.json` for the event, with its key graphic element, and `concepts.md`.
4. The teaser `{{SLUG}}_teaser_20s_1920x1080.mp4` and the same spot composed at `_1080x1920` and `_1080x1080`, a half-size preview, a poster PNG per format, the mix as WAV with stems, the EffectCraft project and the SoundCraft session.
5. A speaker card per speaker in `{{PROGRAMME}}` at 1080×1080, 1080×1350 and 1080×1920, from one template.
6. A programme carousel at 1080×1350 with its caption.
7. A countdown story per countdown moment at 1080×1920 and an event-day story template the team fills on its own.
8. When `{{SPONSORS}}` is set: the sponsor deck as `.pptx`, `.pdf` and a PNG per slide, with speaker notes.
9. The variants and `variants.csv`.
10. `review-<file>.md` per final and `review.md` with the results of **Checks**.
11. The pack: `deliverables/<channel>/`, `deliverables/speakers/<name>/` (a share pack per speaker: their cards, the post text, their link), `deliverables/sponsors/`, `source/`, `contact-sheet.pdf`, `README.md`.
12. `handoff.md` — what only the user does: sending the share packs, publishing by date, the email flow, filling the event-day template live, setting up the tracking, filming the event for a recap (a later job), and every MISSING item.

## Phases

1. **Brief and strategy** — delivers `brief.md` and the strategy section of `campaign-plan.md`: the audience and its insight, the one reason to come this year, the position against staying home; review: the reason is the content or the people, not "don't miss out".
2. **Campaign plan** — delivers `campaign-plan.md`: the waves, the real price deadlines, speakers and partners as a channel, the email flow, the asset list and the measurement plan; review: every price deadline is real; the speakers get a ready-made pack.
3. **Event identity and concepts** — delivers `brand.json` with the key graphic element drawn in VectorCraft, shown on a 9:16 story and a 16:9 stage slide, and `concepts.md` with three angles, headlines and one recommended; review: the key element works small and large; one reason to come.
4. **Teaser spot** — delivers the 20 s one-take teaser in three formats, built from vector layers of the key element and type, after you reviewed the half-size preview; review: the camera never stops before the end card; the date, venue and link are right.
5. **Speaker cards and programme carousel** — delivers every speaker card and the carousel; review: every name and title spelled as the speaker wants it; every photo is the speaker's own; the timetable is right.
6. **Countdown and event-day stories** — delivers the countdown stories and the event-day template; review: each countdown matches the date; the team can fill the template alone.
7. **Sponsor deck** — delivers the deck when sponsors are sought (the audience from real data, the packages and prices, the visibility per package with mock-ups, the contact); review: every audience number has a source.
8. **Variants** — delivers the teaser with two end cards (price against programme), the speaker card in two layouts, and `variants.csv`; review: one change per variant, each with its hypothesis.
9. **Review and fixes** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, and `review.md`; review: every name, date, time, price and link.
10. **Handoff pack** — delivers the pack with a share pack per speaker and `handoff.md`; review: each speaker's pack is ready to send; every README row has its file.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. A speaker without a photo supplied with permission gets no card and is listed as MISSING; never a generated face of a real person.

## Teaser format

- 1920×1080 master, 30 fps, exactly 600 frames (20.0 s); 120 BPM = 15 frames per beat, 40 beats; one 3D camera through vector layers at real depths (skill spec-ad).

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Hook | 4 | f0–59 | 0.0–2.0 | The camera is already moving on f0; the key element builds; `{{EVENT}}` on f15. |
| 2 | Theme 1 | 8 | f60–179 | 2.0–6.0 | The first of `{{THEMES}}` in type, on the key element. |
| 3 | Theme 2 | 8 | f180–299 | 6.0–10.0 | The second theme. |
| 4 | Theme 3 | 8 | f300–419 | 10.0–14.0 | The third theme. |
| 5 | Highlight ★ | 6 | f420–509 | 14.0–17.0 | The strongest confirmed name or topic, landing on f420: a speaker's own photo or the topic in type. The poster frame. |
| 6 | End card | 6 | f510–599 | 17.0–20.0 | The logo on f525, `{{EVENT_DATE}}` and `{{VENUE}}` on f540, `{{CTA}}` and `{{URL}}` on f555; the camera comes to rest on f599 only. |

The beats add up to 40 (4 + 8 + 8 + 8 + 6 + 6) and the frames to 600.

- Transitions: a lateral whip centred on each theme boundary (f45–75, f165–195, f285–315, velocity peak near f60, f180, f300); a push into depth f375–412 (peak near f395) that slows so the highlight lands on f420; a pull back f495–525 into the end card.
- Sound on the same grid, a marker at every station: a hit on f0; a whoosh whose peak lands on each measured velocity peak (at most 2 frames off); a riser ending on f412, half a beat of silence (f413–419), the impact and the full arrangement on f420; the last chord rings out to f599. Mix to −14 LUFS integrated, true peak at most −1 dBTP.
- Each format is composed, not cropped: in 9:16 nothing in the bottom 20 % (the platform's controls).

## Craft rules

- **One reason to come.** `{{KEY_MESSAGE}}` is one idea; the teaser, the cards and the countdown all say it.
- **Insight first.** Why this audience comes (to learn, to meet, to see someone) from the material and past editions; inferred is ASSUMPTION.
- **Speakers are a channel.** Each gets a share pack with their own cards, a post text and a tracked link.
- **Only confirmed people.** Speakers and performers only from `programme.csv`, with their own photos supplied with permission; never a generated face of a real person; names and titles as they write them.
- One identity: the key graphic element, fonts and colors repeat in every file; each card from the same template.
- Price urgency only with the real deadlines in `{{TICKETS}}`; past attendance only as the real number.
- Every asset has a job: a wave, a channel, a date and the KPI it feeds; nothing is made that is not on the asset list.
- **Facts** (dates, times, prices, attendance, audience data) only from the material or the user's words, with their source; missing means MISSING and left out.
- No other company's logo or trademark, sponsors' only with their agreement and their own files.
- **Measurement is planned, not done.** Tracking, publishing and the numbers are the user's, in `handoff.md`.

## Checks

- The teaser's camera velocity measured frame by frame: never 0 before f599, the path never runs backwards; the whooshes within 2 frames of the velocity peaks; the riser ends on f412 and the impact sits on f420.
- Each teaser export: exactly 600 frames; loudness and true peak measured.
- Every name, title, time and room in every card and in the carousel matched to `programme.csv`.
- Every date, price and deadline in every file listed in `review.md` and matched to the brief.
- Text legible at phone size: each card, slide and story rendered at 360 px wide and read; safe zones from social-formats overlaid.
- The app's missing-fonts check on every project; DeckCraft's missing fonts empty.
- Every sponsor-deck number traced to `proof.txt`.
- Every link (and every speaker's link) has a row in the UTM table; every asset in the plan has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
