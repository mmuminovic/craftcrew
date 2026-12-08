---
name: campaign-pack
description: Package a finished campaign for hand-off - final files exported into deliverables/<platform>/, source projects kept, thumbnails and poster frames, a contact sheet of everything and a README of what is where - without deleting or overwriting anything. Use it when the user asks to package, deliver, hand off, wrap up or export everything of a campaign or session.
---

# Campaign pack

Whoever gets the pack must find every file for every placement without asking.

## Steps

Check every command and its parameters with `app_commands` for the installed version first.

1. **Inventory.** List what the session made (the session's folder; `workspace_info` says where):
   for each piece the newest version (`-v3` over `-v2`) unless the user chose another. Write the
   list down before you export anything, and ask yourself what is missing (a format, a size, a
   poster). Say what is missing rather than inventing it. Captions and post texts that go into the
   pack come from `copy.md` (skill `copywriting`), in the campaign's language, the same CTA words
   in every piece.
2. **Fonts**, once for the whole campaign: the ones in `brand.json` (skill `brand-kit`, with the
   name for each app in `fonts.<role>.apps.<app>`), else a pair from the skill `typography`
   reference, written into `brand.json`. Every format, platform and app uses the same fonts for the
   same role; check each in the app that makes the file with the list command from `docs/APPS.md`
   › Fonts (`typography`, reference › Per app). A piece in other fonts is fixed in its project
   before it is exported again, not packed as it is.
3. **Folders** in the session's folder:

   ```text
   deliverables/
     instagram/  tiktok/  youtube/  app-store/  web/ …   one per platform or channel
   source/        the project files (.figcraft, .ecproj, FilmCraft project, .psd, .vectorcraft)
   review/        reviews and frames (skill creative-review), if any
   README.md
   contact-sheet.pdf (or .png)
   ```

4. **Finals into `deliverables/<platform>/`**: export them again from their projects with the
   final name — no `-vN`, the size in the name: `<campaign>_<platform>-<placement>_<w>x<h>.<ext>`
   (`social-formats`), videos with their length (`promo-video`). FigCraft `file.export`, PhotoCraft
   `app.save`, VectorCraft `document.export`, EffectCraft the render queue, FilmCraft
   `file.exportMedia`. A file already there is never written over: if the name is taken, stop and
   say so.
5. **Source:** save each project into `source/` (`file.saveAs` with `path`) so the next change
   starts from it. Originals and earlier versions stay where they are; nothing is deleted.
6. **Posters and thumbnails:** one PNG per video (a strong frame), named like the video.
7. **Contact sheet:** one FigCraft page (or DesignCraft document) with a thumbnail of every
   deliverable, its name and size under it, grouped by platform; export as PDF
   (`file.exportFramesPdf` in FigCraft, `file.exportPdf` in DesignCraft) or PNG to
   `contact-sheet.pdf`.
8. **README.md** in the session's folder, written as text:

   ```markdown
   # <Campaign> — deliverables (<date>)

   | Platform | Placement | File | Size | Length | Notes |
   |---|---|---|---|---|---|
   | Instagram | Reel | deliverables/instagram/launch_instagram-reel_15s_1080x1920.mp4 | 1080×1920 | 15 s | captions burned in |

   Brand: brand.json · Source: source/ · Contact sheet: contact-sheet.pdf
   Missing: <what was not made, and why>
   ```

9. **Check:** open the contact sheet with `app_screenshot`; every row of the README has its file.
   Fonts in every final: the app's missing-fonts check on its project (`typography` › Per app),
   then a zoomed look at the text of each deliverable (`typography`, step 7). A fallback font, or
   another font than the rest of the campaign, is an error: fix it before handing over.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `inventory` | the list of pieces (newest versions), what is missing and where each goes; nothing exported | the inventory | every piece has its version and its folder; gaps are named |
| `fonts` | every piece's project checked for the campaign's fonts, the ones in other fonts fixed | the list of fixes and a zoomed frame of each fixed piece | the same font for the same role everywhere; no fallback font |
| `exports` | the finals in `deliverables/<platform>/`, the projects in `source/`, a poster per video | the file list per platform | every piece exported under its final name; nothing written over |
| `finals` | `contact-sheet.pdf` and `README.md` | the contact sheet and the README | every README row has its file; the checklist passes |

## Checklist

- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
- [ ] The same fonts for the same role in every format, platform and app.
- [ ] Type hierarchy readable at phone size (sizes from `typography`, reference › Hierarchy for
      images).


## At the end

Where the pack is, how many files per platform, and what is missing. The fonts of each final
(family, style per role) in the README's Notes or a Fonts table, and any font replaced and why.
