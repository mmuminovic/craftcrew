---
name: craftcrew-basics
description: How to work in the ArtCraft apps (VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft, FigCraft, SoundCraft, DeckCraft, GridCraft, WordCraft, PdfCraft, CADCraft, SolidCraft, TextureCraft, MaterialCraft) through the CraftCrew tools, and which app makes which deliverable. Use it for any task that opens, edits, exports or moves files in these apps.
---

# Working through CraftCrew

You drive the user's ArtCraft apps only through the `craftcrew` MCP tools. Do not start the apps
yourself and do not use other programs in their place.

## Steps

1. `apps_list`: which apps this task may use and whether they run. It starts nothing; an app
   starts the first time a tool names it, so touch only the apps the task needs.
2. `app_commands` for each app you work in. Without `filter` you get the ids; then ask for the
   parameters of the ones you need with `filter` (several words at once, e.g. `"export save"`).
   Commands differ from app to app and from version to version.
3. `app_execute` runs a command. Always give file paths: a command without a path may open a
   dialog. Use `app_ui` only when no command does the job.
4. `app_inspect` and `app_screenshot` after every important change: check that the result looks
   right, fix it if not, and look again.
5. `transfer` moves a file from one app to another in one call (export, then open or place).
6. `workspace_info` says where files go: the task's or session's folder, and the exchange folder.

## Which app for what

| deliverable | app | native file | hand over as |
|---|---|---|---|
| logo, icon, illustration, vector graphic | VectorCraft | `.vcraft` | SVG, PDF, PNG |
| photo retouch, composite, ad image | PhotoCraft | `.psd` | PNG, JPEG, PSD |
| photo grading of many shots | LightCraft | library | JPEG, TIFF |
| brochure, flyer, magazine page, print layout | DesignCraft | `.dcraft` | PDF (print), PNG |
| UI screens, prototype, app-store frames | FigCraft | `.figcraft` | PNG, SVG, PDF |
| motion graphics, animated ad | EffectCraft | project | MP4, GIF, Lottie |
| video edit, captions | FilmCraft | project | MP4, a poster frame PNG |
| music, sound, voice mix | SoundCraft | `.scraft` | WAV, FLAC |
| presentation, pitch deck, slides | DeckCraft | `.deckcraft` | PPTX, PDF, PNG per slide |
| spreadsheet, data, budget, chart data | GridCraft | `.xlsx` | XLSX, CSV, PDF |
| proposal, brief, report, letter, one-pager text | WordCraft | `.docx` | DOCX, PDF |
| final PDF: combine, order pages, protect, check | PdfCraft (no window: works on files in the task folder) | `.pdf` | PDF |
| technical drawing, floor plan, dieline | CADCraft | `.dxf` | PDF, DXF, DWG, SVG |
| 3D model of a product or part | SolidCraft | `.sc` | STEP, STL, 3MF, OBJ, renders |
| paint textures and labels on a 3D model | TextureCraft | `.tcraft` | GLB, USDZ, OBJ, texture maps |
| procedural material (metal, wood, fabric) | MaterialCraft | `.sbs` | texture maps, `.mcmat` |

What each app reads and writes, and the usual way between apps: [reference.md](reference.md).

## Files

- Save every file you make in the task's or session's folder. Keep versions as `-v1`, `-v2`
  instead of writing over a file: writing over one needs the user's approval.
- Name files after what they are and where they go: `<project>_<what>_<size>.<ext>`.
- Always give a path to save, export and open commands: without one many apps open a file dialog
  that blocks the app until a person closes it.
- An app that works without its window (PdfCraft) sees only the task folder: export or copy the
  files there first. `transfer` does not reach it; export a file and open it with the app's tools.

## When something is refused

Risky actions (quitting, closing without saving, writing over a file, deleting) may need the
user's approval or be denied. If one is denied, do not look for a way around it: say what you
need and why.

## At the end

A short summary: what you made, in which apps, the paths of the results, and what did not work.
