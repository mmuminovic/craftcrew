---
name: data-video
description: For a data video, an animated chart, a number story or a year in review of figures - the numbers read from GridCraft or a CSV, the still chart approved first, then revealed in reading order in EffectCraft with counters and honest axes, every figure on screen traced to the source data.
---

# Data video

Numbers that move: one figure that lands, a chart that draws itself, a ranking that changes over
time. The film is only as good as its numbers, and a viewer reads one thing at a time.

**Every number on screen is in the source data**, or is computed from it by a formula that is
written down. Nothing is rounded differently in two places, nothing is estimated, and no figure
is added because the chart looked empty.

How things move: skill `motion-direction`. The spreadsheet work itself: skill `data-report`.
Fonts: `typography`.

## The data first

1. **The source**: the user's spreadsheet, CSV or JSON, or the numbers in their message. Open it
   in GridCraft (`file.open` with `path`, or `data.getData` for a CSV) and read the cells with
   `sheet.read` (`range`, and `formatted: true` for the values as shown). Check each command
   with `app_commands` first.
2. **What is computed** (a growth, a share, a total) is computed in the sheet with a formula,
   and its control total is checked there (skill `data-report`), never in your head.
3. **`data.md`** in the session's folder, before any design:

   | # | The figure on screen | Value | From (file, sheet, cell or row) | Formula | Rounding |
   |---|---|---|---|---|---|

   and above the table: the one question the film answers, the period, the unit and the source
   line that will stand small on screen ("Source: sales export, January–June 2026").
4. A gap in the data is a gap in the film: it is shown as missing or the scene goes. A number
   that only illustrates is labelled so on screen.

Not there and this message may ask: the file as a `files` question, the question the film
answers as a `text` question.

## What to show

- **One number at a time.** The scene before earns it; then it is the biggest thing on screen,
  with what it counts next to it.
- **The chart for the question**: bars to compare, a line for change over time, one large number
  for one figure, a ranking that moves for a race. No pie with more than three parts, no
  dashboard, no grid of small cards, never every number counting at once.
- **The title says the answer** ("Returns fell by a third"), not the subject ("Returns").
- **Honest axes.** Bars start at zero. The same scale in scenes that are compared. Time is
  spaced evenly; a missing month is a gap, not a joined line. A line chart's axis may start
  above zero only when it says so on the axis. No 3D, no second axis that makes two lines cross.
- Highlight one series and grey the rest; a label sits on its mark, with no legend.
- The source line is on screen with the first chart and with the last.

## The still chart first

Before anything moves, build the **final state of every scene as a still** and show it with
`data.md`: the user approves the numbers, the chart and the look. In EffectCraft
(`comp.saveFrameAs`), or, for a quick first look, one HTML or SVG file with the numbers written
in and `render_html` with `path`, `width` and `height`. A wrong number found now costs a minute;
found in the render it costs the render.

## Reveal

| What | Order and time |
|---|---|
| a chart | the frame and the axis → a reference line (a target, last year) → the data drawing in → one note on the point that matters |
| bars | grow from the zero line in 0.4–0.8 s, one after the other, 2 frames apart; the highlighted bar last |
| a line | draws from left to right in 0.8–1.2 s; the point that matters gets its dot and its label when the line reaches it |
| a counter | counts in 1.2–1.6 s, fast at first and slowing into the value, then rests for its reading time |
| a ranking over time | positions and lengths glide between the data's rows; the year or month counts steadily; the last state holds 2 s |

- A counter starts from the previous value in the story, not always from zero; it shows whole,
  rounded steps (never `1287.4013`), in figures of equal width so the number does not jitter,
  and **stops exactly on the value in `data.md`**.
- A count is used when the size of the number is the point; otherwise the number lands.
- One thing carries over between scenes: a bar becomes the ground of the next scene, a line the
  road the camera follows.

## Build in EffectCraft

Check every command and its parameters with `app_commands` for EffectCraft first (the names
below are examples; they change between versions), and run them with `app_execute`.

1. **Sizes are computed, not dragged.** For each chart write into `data.md` the axis maximum,
   the plot's height in pixels and, per value, its height or position (value ÷ axis maximum ×
   plot height). The layers get these numbers.
2. Bars and axes as shape layers (`layer.newShape`, `shape.newPath`), a bar's anchor on the zero
   line and its scale keyed from 0 to 100 % (`keys.set`, eased with `keys.setEase`); a line as a
   path with a trim (`layer.addShapeItem` with `kind: "trim"`).
3. Labels and numbers as text (`layer.newText`, figures of equal width where the font has them);
   a counter as a few keys of the text, or an expression on its source (`prop.setExpression`)
   when the installed version takes one.
4. `comp.addMarker` at every reveal; with a voice (skill `voice-over`), each reveal sits on the
   word that names it.
5. **Read the numbers back.** Export a frame at the end of every reveal (`comp.saveFrameAs`),
   read each number and each bar's height off the picture and compare with `data.md`. A
   mismatch is fixed before the draft is shown.
6. A draft at half size (`renderQueue.add` with `resolution: "half"`, then `renderQueue.render`;
   the hub follows the render), then the finals.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `data` | `data.md`: the question, every figure with its source, formula and rounding, the chart chosen for each scene; no design | `data.md` | every figure has a cell or row; computed ones match their control totals |
| `stills` | the final state of every scene as a still, with the source line | the stills beside `data.md` | every number on the stills equals `data.md`; the axes are honest |
| `draft` | the film at half size and a frame at the end of each reveal | the draft MP4 and the frames | the numbers read back from the frames equal `data.md` |
| `finals` | full size, a poster frame, the project saved | the file and the poster | the checklist passes |

## Checklist

- [ ] **Every number on screen is in the source data**: each has its row in `data.md` with the
      file and cell, or the formula that gives it.
- [ ] The same figure is rounded the same way everywhere; units and periods are written out.
- [ ] Bars start at zero; compared scenes share a scale; time is evenly spaced.
- [ ] Each chart answers one question and its title says the answer; no legend, no pie over
      three parts, no wall of numbers.
- [ ] One number or one chart is revealed at a time; counters stop exactly on their values.
- [ ] The source line is on screen; anything that only illustrates is labelled so.
- [ ] The numbers were read back from the exported frames and compared with `data.md`.
- [ ] The checklist of the skill `motion-direction` passes; no fallback font.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<name>_data_<length>s_<w>x<h>.mp4`, the draft `…_draft.mp4`, the stills
`<name>_scene-<nn>.png`, `data.md`, the project `<name>_data.ecproj`; new versions `-v2`, never
over a file.

## At the end

The question and its answer in one line, the table from `data.md`, the charts used and why,
what was left out because the data did not carry it, and the files.

Parts adapted from HyperFrames by HeyGen, Inc. (Apache 2.0); the license is in NOTICE.md next to
this file.
