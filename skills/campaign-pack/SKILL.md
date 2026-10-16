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
   poster). Say what is missing rather than inventing it.
2. **Folders** in the session's folder:

   ```text
   deliverables/
     instagram/  tiktok/  youtube/  app-store/  web/ …   one per platform or channel
   source/        the project files (.figcraft, .ecproj, FilmCraft project, .psd, .vectorcraft)
   review/        reviews and frames (skill creative-review), if any
   README.md
   contact-sheet.pdf (or .png)
   ```

3. **Finals into `deliverables/<platform>/`**: export them again from their projects with the
   final name — no `-vN`, the size in the name: `<campaign>_<platform>-<placement>_<w>x<h>.<ext>`
   (`social-formats`), videos with their length (`promo-video`). FigCraft `file.export`, PhotoCraft
   `app.save`, VectorCraft `document.export`, EffectCraft the render queue, FilmCraft
   `file.exportMedia`. A file already there is never written over: if the name is taken, stop and
   say so.
4. **Source:** save each project into `source/` (`file.saveAs` with `path`) so the next change
   starts from it. Originals and earlier versions stay where they are; nothing is deleted.
5. **Posters and thumbnails:** one PNG per video (a strong frame), named like the video.
6. **Contact sheet:** one FigCraft page (or DesignCraft document) with a thumbnail of every
   deliverable, its name and size under it, grouped by platform; export as PDF
   (`file.exportFramesPdf` in FigCraft, `file.exportPdf` in DesignCraft) or PNG to
   `contact-sheet.pdf`.
7. **README.md** in the session's folder, written as text:

   ```markdown
   # <Campaign> — deliverables (<date>)

   | Platform | Placement | File | Size | Length | Notes |
   |---|---|---|---|---|---|
   | Instagram | Reel | deliverables/instagram/launch_instagram-reel_15s_1080x1920.mp4 | 1080×1920 | 15 s | captions burned in |

   Brand: brand.json · Source: source/ · Contact sheet: contact-sheet.pdf
   Missing: <what was not made, and why>
   ```

8. **Check:** open the contact sheet with `app_screenshot`; every row of the README has its file.

## At the end

Where the pack is, how many files per platform, and what is missing.
