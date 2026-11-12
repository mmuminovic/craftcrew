# Data reports: charts, formats and checks

## Which chart for which question

| the question | chart (`insert.chart {type}`) | rule |
|---|---|---|
| how a value changed over time | `line` (many points), `column` (few periods) | time left to right; one line per series, at most 4 |
| which is biggest | `bar` (sorted, largest on top) | sort with `data.sort` first |
| parts of a whole | `column` stacked or `bar` stacked; `pie`/`doughnut` only with 2–5 parts | parts add up to 100% |
| plan vs actual | `column` with two series, or `combo` | the plan lighter than the actual |
| how a total was built up | `waterfall` | start, steps, end |
| a funnel (visits → leads → sales) | `funnel` | label each step with its share |
| how two values relate | `scatter` | label the axes with units |
| spread of values | `histogram` | say the bin size |

`insert.chartRecommendations {range}` lists the types that suit the shape of the data.

## Number formats (`home.numberFormat {format}`)

- Money: `Currency` or `Accounting`, the currency of the market, no decimals above 1 000.
- Shares: `Percentage` with 0–1 decimals; growth as `+12%` / `−4%`.
- Dates: `Short Date` in the audience's order (31.12.2026, 12/31/2026, 2026-12-31).
- Big numbers: thousands separators; `1.2 M` in charts and summaries.

## Checks before handing over

1. Control total: the sum of the rows equals the total line (a cell `=SUM(rows)-total` showing 0).
2. `formulas.errorChecking` → no cells; `formulas.traceError {cell}` explains one.
3. Spot-check three numbers against the source file by hand (`sheet.read`).
4. Period and filters stated in the title ("Q3 2026, EU only").

## Marketing numbers

Formulas for a campaign or ads report (write them as formulas, label the denominator):

| Metric | Formula |
|---|---|
| CTR | clicks / impressions |
| Conversion rate | conversions / clicks (or sessions) |
| CPA, cost per lead | spend / conversions |
| ROAS | revenue / ad spend |
| ROI | (revenue − cost) / cost; ROAS 2 is ROI 100 %, not 200 % |
| Break-even ROAS | price / (price − cost of goods) |
| CAC | marketing and sales cost / new customers |
| LTV : CAC | lifetime value / CAC; about 3 : 1 is healthy |
| Frequency | impressions / reach |
| Funnel step | each step / the step before (visits → leads → sales, a `funnel` chart) |

Main lines first (leads and sales, cost per result, ROAS), diagnostics (impressions, clicks, CPC)
below them; week over week with the change in percent.

## Limits of GridCraft to plan around

- No PNG/JPEG/SVG of a chart or a range — charts for decks and documents are made in DeckCraft or
  WordCraft from the same numbers.
- PDF only with the 14 standard PDF fonts.
- Every save writes over the file without asking: version names `_v1`, `_v2`.
- Macros (`macro.run`, `automate.runScript`) need the user's approval.
