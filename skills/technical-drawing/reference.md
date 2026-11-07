# Technical drawings: layers, lines, sheets and dielines

## Layers and lines (ISO 128 style)

| layer | linetype | lineweight | colour | for |
|---|---|---|---|---|
| OUTLINE | Continuous | 0.50 mm | white/black (7) | visible edges, walls |
| THIN | Continuous | 0.25 mm | 8 | small details, furniture |
| HIDDEN | DASHED | 0.25 mm | 8 | hidden edges |
| CENTER | CENTER | 0.18 mm | 1 | axes, symmetry |
| DIM | Continuous | 0.18 mm | 3 | dimensions |
| TEXT | Continuous | 0.25 mm | 7 | notes, title block |
| HATCH | Continuous | 0.13 mm | 8 | sections, materials |

Load the linetypes first: `linetype {load: "DASHED,CENTER"}`.

## Packaging dieline

| layer | line | meaning |
|---|---|---|
| CUT | solid, 0.25 mm, red (`color: 1`) | the knife: one closed polyline per piece |
| CREASE | dashed, 0.25 mm, blue (5) | folds |
| PERF | dotted, 0.25 mm, green (3) | perforation |
| BLEED | thin, cyan (4) | 3 mm outside the cut (`offset` of the cut) |
| SAFE | thin, magenta (6) | 3–5 mm inside the cut: keep text inside |
| ART | — | artwork placed in VectorCraft or DesignCraft on top of the exported PDF/SVG |

Export the dieline 1:1 (`exportpdf {scale: 1}` on a sheet big enough, or `export {format: "svg"}`)
so the printer can lay the artwork over it.

## Sheets and scales

| sheet | size (mm) | typical scales |
|---|---|---|
| A4 | 210 × 297 | 1:1, 1:2, 1:5 parts; 1:50 a room |
| A3 | 297 × 420 | 1:20, 1:50, 1:100 plans |
| A2 | 420 × 594 | 1:100 floor plans |

Text heights on the sheet: 2.5 mm notes, 3.5 mm labels, 5–7 mm titles. In model space at 1:50,
a 3.5 mm label is 175 mm high (or use annotative styles).

## Title block

Title · drawing number · scale · unit · sheet · date · version · drawn by · client. Bottom right
of the sheet.

## Exports

- `exportpdf {path, paper, landscape, fit | scale, lineweights: true}` — the PDF the client opens.
- `saveas {path: .dxf}` (R2018 ASCII by default; `version` for older) — for other CAD and cutters.
- `saveas {path: .dwg}` — for AutoCAD users.
- `export {format: "svg"}` — vector for VectorCraft, a laser or a plotter. No JPEG; PNG is a fixed
  2400 × 1600 view of model space (`ui.render {width, height}` for a sized one).
