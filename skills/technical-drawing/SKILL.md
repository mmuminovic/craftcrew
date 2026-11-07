---
name: technical-drawing
description: Make a technical drawing in CADCraft - a floor plan of a shop, booth or room, a dimensioned drawing of a part, a packaging dieline with cut and fold lines - in millimetres at 1:1, with layers, line weights, dimensions, text styles, a title block, laid out on a sheet and handed over as PDF plus DXF (and DWG or SVG when asked). Use it when the user asks for a plan, a layout to scale, a dieline, a cut file, a CAD or DXF file, a drawing with measurements or a print-ready template for a printer or a workshop.
---

# Technical drawing

A drawing is a promise about sizes. Everything is drawn at 1:1 in real units; scale only happens
on the sheet.

## Steps

1. **The brief and the measures.** What is drawn, every size from the user (a sketch, a list, a
   product's real dimensions, a printer's template), the unit (mm unless told otherwise), the
   sheet (A4/A3) and who uses it (a printer, a workshop, a client). Never guess a size: mark it
   and ask.
2. **New drawing in millimetres** (`app_commands` with `"new layer dim"` for the parameters):
   `new {metric: true}` — without it the drawing is in inches; `units {lunits: 2, luprec: 1,
   insunits: 4}` (decimal, mm).
3. **Layers before lines** ([reference.md](reference.md)): `layer.new {name, color, linetype,
   lineweight, current}` for outline, hidden, centre, dimensions, text, and for a dieline CUT,
   CREASE, BLEED, ART. Switch with `layer.new {…, current: true}` (or the layer command's current
   option) before drawing on it.
4. **Draw at 1:1:** `rectang {p1, p2 | dimensions}`, `line`, `circle`, `pline {vertices, closed:
   true}` for closed shapes (a cut line must be one closed polyline), `offset {handle, distance,
   side}` for bleed and wall thickness, `hatch` for sections, `block` + `insert` for repeated
   parts (furniture, fixings). A user's DXF/DWG or SVG: `open {path}` or `import {path}`.
5. **Text and dimensions:** a text style first — `style {name, font, height}` and check that its
   reply says `trueType: true` (a missing font is accepted silently and drawn as a stroke font;
   skill `typography`); then `text`/`mtext`. `dimstyle {name, …, current: true}` with text and
   arrows sized for the sheet; `dimlinear {p1, p2, at}`, `dimaligned`, `dimradius`. Overall sizes
   first, then the details; no size twice.
6. **Sheet and title block:** a layout (`layout {option: "new", name}`), `pagesetup {paper:
   "A4"|"A3", …}`, a viewport at the scale (`mview`), and a title block (`table` or text) with the
   title, scale, unit, date, version and author. Look at it: `ui.render {width, height, background:
   "white"}` through `app_call`, or `app_screenshot`.
7. **Hand over** (every save writes over without asking; use versions): `saveas {path:
   <project>_<drawing>_v1.dxf}` (and `.dwg` when asked); `exportpdf {path, paper, fit or scale,
   lineweights: true}` → `<project>_<drawing>_v1.pdf`; `export {format: "svg"}` for a vector cut
   file. Say the scale on the PDF ("1:50 on A3") or "not to scale" for a dieline printed 1:1.

AutoLISP, scripts (`lisp`, `appload`, `script`) run code: use them only when the user gives the
script and asks.

## Checklist

- [ ] Millimetres, 1:1 in model space; overall sizes match the brief exactly.
- [ ] Every object on its layer; cut lines closed; nothing on layer 0 by accident.
- [ ] Dimensions readable at the sheet's scale; none missing, none twice.
- [ ] Text style fonts are real (`trueType: true`).
- [ ] Title block with scale, unit, date and version; the PDF prints at the stated scale.
- [ ] `.dxf` (and `.dwg`/`.svg` if asked) and `.pdf` in the folder.

## At the end

What was drawn with its main sizes, the scale and sheet, the files with their paths, the sizes
still to confirm, and anything that did not work.
