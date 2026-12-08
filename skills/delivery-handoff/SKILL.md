---
name: delivery-handoff
description: Package the finished work for the client - every deliverable in the formats it was asked for, sorted into source, print, digital and preview folders, named with project, item, size and version, a contact-sheet PDF of everything, a short README of what is what, and a last check that every file is there and opens. Use it at the end of any job with several deliverables, or when the user asks to deliver, hand over, package, send to the client or prepare the final files.
---

# Delivery and hand-over

The job is done when the client can find every file, knows what it is for, and opens it without
asking. Nothing new is made here: this skill sorts, names, checks and explains.

## Steps

1. **List what was asked** in `delivery.md` in the task or session folder: each deliverable, its
   use (print, web, social, presentation, manufacturing), the formats and sizes from the brief.
   Mark what is missing instead of making it up.
2. **Collect** the final versions (`workspace_info` says where the results are; `results_by_app`
   per app). Export what is still only a project file, with a path, from its app ([reference.md](reference.md)
   says which format for which use).
3. **Sort** into one folder `<project>_delivery_<date>/` with:
   `01_source/` (the editable files: `.vcraft`, `.psd`, `.deckcraft`, `.docx`, `.xlsx`, `.dxf`,
   `.sc`, `.tcraft`, …), `02_print/` (press PDFs, dielines), `03_digital/` (PNG, JPEG, MP4, PPTX,
   PDF for screen, GLB/USDZ), `04_preview/` (the contact sheet, small JPEGs). Copy, never move the
   only copy; keep the version names.
4. **Name** every file `<project>_<item>_<variant>_<size>_v<N>.<ext>`
   (`acme_launch-ad_story_1080x1920_v2.mp4`). No spaces, no "final", no "new".
5. **Contact sheet:** one PDF that shows every visual deliverable with its file name and size —
   PdfCraft `doc_combine` of the images and PDFs in order, or a DeckCraft deck with one picture and
   its caption per slide, exported as PDF (skills `pdf-delivery`, `pitch-deck`) →
   `04_preview/<project>_contact-sheet.pdf`.
6. **README** (`<project>_README.md` or a one-page PDF from WordCraft): what each folder holds,
   each deliverable in one line (what, where it goes, sizes), the fonts and their licences if the
   source files need them, what is still open.
7. **Check:** every item of `delivery.md` has its files; every file opens (open it in its app or
   look at a render); sizes and formats as asked; no file was written over; the review (skill
   `creative-review`) done for anything that goes out. Archives (zip) are not made here: no tool
   for it — say that the folder is ready to zip.

## Checklist

- [ ] Every requested deliverable present in every requested format and size.
- [ ] Folders `01_source`, `02_print`, `03_digital`, `04_preview`; names follow the pattern.
- [ ] The contact sheet shows every visual file with its name.
- [ ] The README says what is what and what is open.
- [ ] Every file opened once; nothing written over; originals kept.
- [ ] Video: every file passes [reference.md](reference.md) › Video: check before hand-over.

## At the end

The delivery folder's path, the list of deliverables with their files, what is missing or open,
and anything that did not work.
