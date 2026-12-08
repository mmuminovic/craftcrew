---
name: Data video from a spreadsheet (30–60 s)
category: Explainers & demos
description: The numbers of a report, a survey or a year as a short film: read from the user's spreadsheet or CSV in GridCraft, each scene's chart approved as a still first, then revealed in reading order in EffectCraft with counters and honest axes. Every figure on screen has its cell in the source, and the numbers are read back from the finished frames.
skills: data-video, data-report, typography, motion-direction
plan_first: true
---
Turn the data in `{{DATA_FILE}}` into a film of about `{{TARGET_LENGTH}}` that answers `{{QUESTION}}` for `{{AUDIENCE}}`: the numbers read and computed in GridCraft, the film built in EffectCraft. Use the data-video skill for the method and the checks, data-report for the spreadsheet work, typography for the figures and motion-direction for the movement.

## Inputs

- `{{DATA_FILE}}` — the spreadsheet, CSV or JSON (required). Nothing is taken from anywhere else.
- `{{QUESTION}}` — the one question the film answers (optional; default: proposed in the first phase from the data).
- `{{AUDIENCE}}` — who watches (required).
- `{{PERIOD}}` — the period the numbers cover, as the data states it (default: read from the file).
- `{{SOURCE_LINE}}` — how the source is named on screen (default: the file's own title and period).
- `{{TARGET_LENGTH}}` — the length wanted (default: 30–60 s).
- `{{PLATFORM}}` — where it is published (default: 16:9 at 1920 × 1080).
- `{{LANGUAGE}}` — of the titles and labels (required).
- `{{BRAND}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the data file's name).
- Material in `{{MATERIAL_FOLDER}}`: the data file, `brand/` (logo, fonts, colors), `notes.txt` (what the numbers mean and what must not be concluded from them, optional).

## Deliverables

1. `data.md` — the question, the period, the unit, the source line, and a table of every figure that will be on screen: its value, its file, sheet and cell or row, its formula, its rounding; per chart the axis maximum and each value's size in pixels.
2. The GridCraft workbook with a `Summary` sheet holding every computed figure and its control total.
3. `{{SLUG}}_scene-<nn>.png` — the final state of every scene as a still.
4. `{{SLUG}}_data_<length>s_1920x1080.mp4`, a half-size draft, a poster frame and the saved EffectCraft project.
5. `review.md` — the checks below, with the table of numbers read back from the frames.

## Phases

1. **Data** — the data opened and checked in GridCraft, `data.md` with every figure and the chart chosen per scene; no design; review: the question, the figures and what is left out.
2. **Stills** — the final state of every scene, with the source line; review: the stills beside `data.md`.
3. **Draft** — the film at half size and a frame at the end of every reveal; review: the draft.
4. **Finals** — full size, the poster frame, `review.md`; review: the finished file.

## Craft rules

- Every number on screen is in the source data, or computed from it by a formula written in `data.md` and worked out in the sheet. Nothing is estimated; a gap in the data is shown as a gap.
- One number or one chart at a time; the title of a chart says the answer, not the subject.
- Bars start at zero; scenes that are compared share a scale; time is evenly spaced.
- A chart builds in reading order: the axis, a reference line, the data, then one note on the point that matters. One series is highlighted and the rest are grey; labels sit on their marks.
- A counter runs 1.2–1.6 s, in figures of equal width, and stops exactly on its value.
- The same figure is rounded the same way everywhere; the source line is on screen with the first chart and the last.
- No conclusion the data does not carry and `notes.txt` does not allow.

## Checks

- Every figure in `data.md` opened at its cell in GridCraft: the values are equal; every computed figure equals its formula's result; the control totals match.
- A frame at the end of every reveal: each number read off the picture equals `data.md`, and each bar's measured height equals value ÷ axis maximum × plot height within 2 px.
- Every axis read: bars from zero, the same scale where scenes are compared.
- Each title, label and unit read against the data's own column names.
- The final's size, frame rate and length measured; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
