---
name: data-report
description: Turn data into a report in GridCraft - import CSV or JSON, clean it, add formulas and totals that are checked, format numbers, currencies and dates, make the right chart for the question, set the page up for print - and hand over .xlsx, .csv and .pdf; the same numbers go into a chart in DeckCraft or WordCraft when the report is a deck or a document. Use it when the user asks for a spreadsheet, a KPI or campaign report, a budget, a price list, a dashboard table, a forecast or a chart from data.
---

# Data report

A report is only as good as its numbers. Every total has to add up, and every chart has to answer
one question.

## Steps

1. **The question and the data.** What the report must answer (one line per question), for whom,
   and the period. Data only from the user's files or the numbers they give; never fill a gap with
   a guess — mark it `[missing]` and say so.
2. **Import** into GridCraft (`app_commands` with `"data file insert"` for the parameters):
   `file.new`, then `data.getData {path}` for CSV, TSV or JSON (a table on a new sheet), or
   `file.open {path}` for a workbook. Name the sheets with `sheet.rename` (`Data`, `Summary`).
3. **Clean:** numbers stored as text with `formulas.convertToNumber`; one header row; one kind of
   value per column; dates as dates. Make the data a table with `insert.table {range, header: true}`.
4. **Calculate** on a `Summary` sheet with formulas, never typed results: `range.setValues` with
   `=SUM(...)`, `=AVERAGE(...)`, `=SUMIFS(...)`, growth `=(B3-B2)/B2`. Check them:
   `formulas.evaluate {formula}` for a spot check, `formulas.errorChecking` must be empty, and a
   control total (the sum of the parts equals the grand total) written next to the table.
5. **Format** with `home.numberFormat {range, format}` (Currency, Percentage, Short Date; thousands
   separators; the same decimals in a column), `home.formatCells` for the header row, and
   `home.conditionalFormat` only where it answers the question (above or below target).
   `view.freezeTopRow` on long tables. Fonts: `home.fontName` takes any name, so use an installed
   one (skill `typography`).
6. **Chart** the answer, not the data ([reference.md](reference.md) for which chart):
   `insert.chart {range, type, title}` and `chart.set {title, legend, dataLabels}`. GridCraft
   **cannot export a chart or a sheet as a picture**: when the chart belongs in a deck or a
   document, read the numbers (`sheet.read {range}`) and make the chart there with DeckCraft's or
   WordCraft's `insert.chart` (skills `pitch-deck`, `business-documents`). For a chart as a
   picture (a post, a slide background, an e-mail), write it as one HTML or SVG file with the
   numbers inline and call `render_html {path, width, height}`: the PNG lands in the assets
   folder (skill `graphic-design` › A picture from code).
7. **Print set-up:** `pageLayout.orientation`, the print area and print titles (`app_commands
   "pageLayout"`), fit to one page wide.
8. **Look** with `app_screenshot` (the window shows the sheet; a PDF page can be checked after
   export).
9. **Hand over** (always with a path: without one GridCraft opens a Save panel that blocks it):
   `file.saveAs` → `<project>_<report>_v1.xlsx`; `file.exportCsv {path, sheet, values: true}` for
   the raw data; `file.exportPdf {path, sheets: "all", fitToPage: true}` →
   `<project>_<report>_v1.pdf`. GridCraft's PDF uses only Helvetica, Times and Courier: a branded
   report goes into DeckCraft, WordCraft or DesignCraft and is exported there.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the questions, the reader, the period, the data files and the gaps; no work in the apps | the questions and the gaps | every question has data, or is marked `[missing]` |
| `data` | the data imported and cleaned in GridCraft, a `Summary` sheet with formulas and control totals | an `app_screenshot` of the `Summary` sheet | `formulas.errorChecking` empty; the control totals match |
| `charts` | the number formats and a chart per question | an `app_screenshot` of each chart | each chart answers one question; its title says the answer |
| `finals` | the print set-up, `.xlsx`, `.csv` and `.pdf` | the PDF | the checklist passes |

## Checklist

- [ ] Every number comes from the user's data or a formula on it; gaps marked `[missing]`.
- [ ] Control totals match; `formulas.errorChecking` is empty; no `#REF!`, `#DIV/0!` or `#VALUE!`.
- [ ] One number format per column; currency and dates as the audience writes them.
- [ ] Each chart answers one question, its title says the answer; axes start at zero for bars.
- [ ] Numbers in the summary text match the table exactly.
- [ ] `.xlsx`, `.csv` and `.pdf` in the folder.

## At the end

The questions and their answers in one line each (with the numbers), the files with their paths,
the gaps in the data, and anything that did not work.
