---
name: Countdown series (3 days, 2 days, last day)
category: Static social ads
description: A three-ad countdown to a real deadline (an offer, registrations, a launch, an event), built from one component where only the number changes, in 4:5 and 9:16, with three copy versions and a switch-off schedule. Built in FigCraft.
skills: ad-creative, graphic-design, typography, ad-variants, social-formats
plan_first: false
---
Make a countdown series for `{{BRAND}}` to `{{DEADLINE}}`, when `{{WHAT_ENDS}}` ends: three versions, three days left, two days left and the last day, built in FigCraft from one component where only the number and its word change. The deadline is real: after it, the offer or registration really ends. Use the skills ad-creative, graphic-design, typography, ad-variants (one component, one change) and social-formats.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{WHAT_ENDS}}` — what ends: the offer, registrations, the waitlist, early prices (required).
- `{{DEADLINE}}` — the exact end: date, hour and time zone (required).
- `{{OFFER}}` — what people get until the deadline, as `offer.txt` states it (required).
- `{{OCCASION}}` — an occasion the deadline is tied to, if any (optional; see Craft rules).
- `{{CTA}}` (optional; default: from the goal); `{{URL}}` (from the material only).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{MARKET}}` — sets the date and time format (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; tabular figures for the number.
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `offer.txt` — what ends, the exact deadline with its time zone, what you get until then (required).
  - `product/` or `event/` — the real product or a real photo of the event.
  - `brand/` — the logo, `brand.json`, the fonts.

## Deliverables

1. `brief.md` — the deadline, the three run days and their dates.
2. `{{SLUG}}_countdown-3_1080x1350.png`, `{{SLUG}}_countdown-2_1080x1350.png`, `{{SLUG}}_countdown-last_1080x1350.png`, and the same three at `_1080x1920`; the FigCraft file with the component.
3. `ad-copy.md` — three primary-text versions and the headlines, with character counts.
4. `schedule.md` — which file runs on which day, and the exact time each switches off, in the deadline's time zone.
5. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No exact deadline with a time zone: stop and ask for it. A deadline less than three days away: the series counts in hours instead, and `brief.md` says so.
2. Work out the three run days from the deadline and write them in `brief.md` with their weekdays.
3. Make the FigCraft component (system below) at 4:5 and at 9:16; then three instances per format, changing only the number and its word.
4. Write `ad-copy.md` and `schedule.md`.
5. Review against **Checks**, fix, export, write `review.md`.

## System

- The number of days at 260–360 px (4:5) or 300–420 px (9:16), tabular figures, `{{ACCENT_COLOR}}`.
- Below it, the words for "days until" and what ends, 52–60 px, in `{{LANGUAGE}}`.
- What you get until the deadline: one sentence at 40–44 px.
- The real product or event photo smaller, in the same position in all three.
- Last day: the same layout, the number replaced by the word for "today" and the closing hour with its time zone.
- 9:16: everything inside y 250–1420.

## Ad copy

- Three versions of the primary text, each opening differently; the deadline in the first sentence.
- Headline at most 40 characters.

## Craft rules

- No false urgency: "only a few left" only when the material says so.
- A "two days left" that runs for four days destroys trust: every version has a switch-off time.
- An occasion: confirm its dates from an official source the user gives, use the community's own name and terms for it, use no sacred text, script or symbol unless it comes from a verified source the user gives, and never use worship as a prop.

## Checks

- Every date and weekday in `brief.md`, the images and `schedule.md` checked against `offer.txt` and a calendar.
- The three versions overlaid at 50 % opacity: identical apart from the number and its word.
- In `schedule.md`, no version runs past the moment its number stops being true.
- In 9:16, nothing important outside y 250–1420; a 375 px wide export reads.
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
