---
name: delivery-handoff
description: For packaging, delivering, handing over, wrapping up or exporting everything, at the end of a campaign or of a job with several deliverables - finals sorted into deliverables/<platform or use>/, sources kept, a contact sheet and a README; nothing deleted or overwritten.
---

# Delivery and hand-over

Whoever gets the pack — the client, the person who publishes, the printer — must find every file
for every placement, know what it is for and open it without asking. Nothing new is designed
here: this skill sorts, exports, names, checks and explains. The same pack for a campaign and for
any other job; only the groups under `deliverables/` differ.

## Steps

Check every command and its parameters with `app_commands` for the installed version first.

1. **Inventory** in `delivery.md` in the session's folder (`workspace_info` says where;
   `results_by_app` per app): each deliverable that was asked for, its use (a platform and
   placement, print, web, presentation, manufacturing), the formats and sizes from the brief, and
   for each the newest version (`-v3` over `-v2`) unless the user chose another. Write it before
   you export anything, and ask yourself what is missing (a format, a size, a poster). Say what is
   missing rather than inventing it. Captions and post texts that go into the pack come from
   `copy.md` (skill `copywriting`), in the job's language, the same CTA words in every piece.
2. **Fonts**, once for the whole job: the ones in `brand.json` (skill `brand-kit`, with the name
   for each app in `fonts.<role>.apps.<app>`), else a pair from the skill `typography` reference,
   written into `brand.json`. Every format, platform and app uses the same fonts for the same
   role; check each in the app that makes the file with the list command from `docs/APPS.md`
   › Fonts (`typography`, reference › Per app). A piece in other fonts is fixed in its project
   before it is exported again, not packed as it is.
3. **Folders** in the session's folder:

   ```text
   deliverables/
     <group>/     one per platform or channel (instagram/, tiktok/, youtube/, app-store/, web/ …)
                  or per use (print/, presentation/, documents/, 3d/ …); the brief's or the
                  template's own groups (a wave, a week, a speaker) when it names them
   source/        the editable files (.figcraft, .ecproj, FilmCraft project, .psd, .vectorcraft,
                  .designcraft, .deckcraft, .docx, .xlsx, .dxf, .sc, .tcraft …)
   review/        reviews and frames (skill creative-review), if any
   README.md
   contact-sheet.pdf (or .png)
   ```

4. **Finals into `deliverables/<group>/`**, in the format for their use
   ([reference.md](reference.md)): export what is still only a project file from its project, with
   a path — FigCraft `file.export`, PhotoCraft `app.save`, VectorCraft `document.export`,
   EffectCraft the render queue, FilmCraft `file.exportMedia`; the other apps as the skill that
   made the piece says. A final that is already exported is copied, never moved.
5. **Names** as the skill that made the piece gives them, one pattern for the whole pack
   (reference › Name pattern): `<project>_<item>_<size>.<ext>`, e.g.
   `spring_instagram-reel_15s_1080x1920.mp4`, `acme_brochure_a4.pdf`. A version keeps its `-v<N>`;
   no spaces, no "final", no "new". A file already there is never written over: if the name is
   taken, the changed file gets the next version; when that is not clear, stop and say so.
6. **Source:** save each project into `source/` (`file.saveAs` with `path`, or the app's own save
   with a path) so the next change starts from it. Originals and earlier versions stay where they
   are; nothing is deleted.
7. **Posters and thumbnails:** one PNG per video (a strong frame), named like the video.
8. **Contact sheet:** every visual deliverable as a thumbnail with its file name and size under
   it, grouped like `deliverables/` — one FigCraft page (`file.exportFramesPdf`) or DesignCraft
   document (`file.exportPdf`), or PdfCraft `doc_combine` of the images and PDFs in order, or a
   DeckCraft deck with one picture and its caption per slide (skills `pdf-delivery`,
   `pitch-deck`) → `contact-sheet.pdf` (or `.png`).
9. **README.md** in the session's folder, written as text (reference › The README):

   ```markdown
   # <Project> — deliverables (<date>)

   | Group | Item | File | Size | Length | Notes |
   |---|---|---|---|---|---|
   | Instagram | Reel | deliverables/instagram/launch_instagram-reel_15s_1080x1920.mp4 | 1080×1920 | 15 s | captions burned in |
   | Print | Brochure | deliverables/print/acme_brochure_a4.pdf | A4, 3 mm bleed | | fonts embedded |

   Brand: brand.json · Source: source/ · Contact sheet: contact-sheet.pdf
   Fonts: <family and style per role; what the receiver has to install or license>
   Missing: <what was not made, and why>
   ```

10. **Check:** every row of `delivery.md` and of the README has its file; every file opens (open
    it in its app or look at a render; the contact sheet with `app_screenshot`); sizes and formats
    as asked; no file was written over; the review (skill `creative-review`) done for anything
    that goes out. Fonts in every final: the app's missing-fonts check on its project
    (`typography` › Per app), then a zoomed look at the text of each deliverable (`typography`,
    step 7). A fallback font, or another font than the rest of the job, is an error: fix it before
    handing over. Archives (zip) are not made here: no tool for it — say that the pack is ready to
    zip.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `inventory` | `delivery.md`: the pieces (newest versions), what is missing and where each goes; nothing exported | the inventory | every piece has its version and its group; gaps are named |
| `fonts` | every piece's project checked for the job's fonts, the ones in other fonts fixed | the list of fixes and a zoomed frame of each fixed piece | the same font for the same role everywhere; no fallback font |
| `exports` | the finals in `deliverables/<group>/`, the projects in `source/`, a poster per video | the file list per group | every piece exported under its name; nothing written over |
| `finals` | `contact-sheet.pdf` and `README.md` | the contact sheet and the README | every README row has its file; the checklist passes |

## Checklist

- [ ] Every requested deliverable present in every requested format and size.
- [ ] `deliverables/<group>/`, `source/`, `README.md`, the contact sheet; names follow the pattern.
- [ ] The contact sheet shows every visual file with its name.
- [ ] The README says what is what, the fonts, and what is missing or open.
- [ ] Every file opened once; nothing written over; originals and earlier versions kept.
- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
- [ ] The same fonts for the same role in every format, platform and app.
- [ ] Type hierarchy readable at phone size (sizes from `typography`, reference › Hierarchy for
      images).
- [ ] The README says what is what and what is open.
- [ ] Every file opened once; nothing written over; originals kept.
- [ ] Video: every file passes [reference.md](reference.md) › Video: check before hand-over.

## At the end

Where the pack is, how many files per group, the list of deliverables with their files, what is
missing or open, and anything that did not work. The fonts of each final (family, style per role)
in the README, and any font replaced and why.
