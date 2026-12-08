---
name: App download poster with QR code
category: Posters & print
description: Promote an app in a physical place (a gym, cafe, school, shop, community venue or fair) so people scan and install: the real app screen in a device frame, one benefit, a QR code sized for its scanning distance to one store link. Built in DesignCraft as an A3 poster, an A4 table stand and a story; the QR file comes from the user's own generator.
skills: graphic-design, typography, brand-kit, app-store-assets, social-formats
plan_first: false
---
Make a download poster for the app `{{PRODUCT}}` by `{{BRAND}}`: a real app screen in a plain device frame, one benefit as the headline, and a QR code that opens the download. Build an A3 poster and an A4 table stand in DesignCraft and a 1080×1920 story in FigCraft. Use graphic-design and typography for the layout, brand-kit for the brand, app-store-assets for the device frame and the store badges, social-formats for the story.

## Inputs

- `{{PRODUCT}}` — the app's name as in the store (required); `{{BRAND}}` (required).
- `{{BENEFIT}}` — the one thing the app does for the person in this place (required; 3–7 words as a headline).
- `{{SETTING}}` — where the poster hangs or stands (optional; it sets the scanning distances and the tone).
- `{{PLATFORMS}}` — the stores where the app really is (required; from the material).
- `{{PRICE}}` — "free" or the price, only as the store states it.
- `{{URL}}` — one download link that sends each phone to its store, with a UTM parameter for this poster (required; from the material).
- `{{QR_FILE}}` — the user's own QR code for `{{URL}}` as SVG or PDF (optional; without it the code is generated in DesignCraft, see Work plan).
- `{{RATING_AND_SOURCE}}` — a store rating or download count only with its source and date (optional; never otherwise).
- `{{MAIN_SCREEN}}` — the screen that shows the benefit at once (optional; default: chosen from `screenshots/`).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{PRINTER_SPEC}}` — the printer's spec (optional; it wins over every default below). `{{BLEED}}` — default 3 mm. `{{COLOR_PROFILE}}` — the output profile the printer names (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `screenshots/` — real screenshots at the device's native resolution, clean status bar (required).
  - `brand/` — the app icon, the logo, `brand.json`, the fonts.
  - `badges/` — the official store badges as the original files from the stores' own marketing pages, unaltered (optional; without them, the words "Free on" or "Available on" with the platforms, as true).

## Deliverables

1. `brief.md` — the filled brief, the link and its UTM, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_download_A3.designcraft`, `_A3_print.pdf` and `_A4_print.pdf` (bleed and crop marks).
3. `{{SLUG}}_download_story_1080x1920.png`.
4. `qr.md` — the exact link encoded (for a generated code, the `content` that `object.qrCode` answered), its UTM, the QR's size on each format and its quiet zone, and whether it was decoded from a render.
5. `review.md` — preflight and the checks below with their results.
6. `handoff.md` — the scan test for the user: a printed proof, scanned on both platforms from the distances in `qr.md`, before the run is printed.

## Work plan

1. Read the material. Write `brief.md`. If there are no real screenshots or no download link, stop before building and list what is needed.
2. Choose the screen that shows `{{BENEFIT}}` at once (not the home screen) and place it in a plain device frame (app-store-assets), at 300 ppi at the size shown.
3. Lay out A3 in DesignCraft on the layout below; place `{{QR_FILE}}`, or without it generate the code there: `object.qrCode` with `type: "url"`, `content` (`{{URL}}` exactly, UTM included) and `rect` (its place and size). Never a placeholder, never QR modules drawn by hand.
4. Recompose the A4 stand and the story, each with its own QR size: the stand gets its own generated code; for the story in FigCraft, export the code from DesignCraft as a PNG of at least 1200 px a side and place it, never scaled up.
5. Review against **Checks**, fix, export, write `qr.md`, `review.md` and `handoff.md`.

## Print spec

- A3 297×420 mm portrait, A4 210×297 mm for the table stand; bleed `{{BLEED}}`, safe margin 10 mm.
- The screenshot at least 300 ppi at the size shown, so the interface text is sharp.
- Print PDFs from DesignCraft with bleed and crop marks, fonts embedded, PDF/X-4 unless the printer asks for another standard. Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Layout (A3)

- The device with the real screen: about 50 % of the height, right or centre.
- `{{BENEFIT}}` as the headline, 72–96 pt.
- The QR code: its side at least the scanning distance ÷ 10. On the A3 wall poster, read from up to 1 m: at least 100 mm. On the A4 stand, read from about 0.4 m: at least 40 mm. Dark modules on a light background, a four-module quiet zone, as a vector; below it, "Scan to download" at 18–20 pt. A short link keeps the code less dense: the rule holds for short links, a long one needs a larger code.
- The app icon at 25–30 mm with the name; "Free" only if true; the original badges or the platform words.
- No ratings, download counts or "#1" unless `{{RATING_AND_SOURCE}}` gives them.

## Craft rules

- The screen is the real app, never a mock-up of features it does not have.
- One benefit; the poster answers what the app does for the person here and how to get it.
- Badges only as the stores' original files, unaltered; no other company's marks.
- The poster has one link; a UTM per place tells the user which poster works.

## Checks

- The QR size measured on each format against its scanning distance; quiet zone at least four modules all round.
- A generated code holds `{{URL}}` character by character, UTM included (the `content` that `object.qrCode` answered). If you can decode the QR from a render, the decoded link equals it too; otherwise `qr.md` says "not decoded". Nothing in `qr.md` claims a phone scan that has not happened.
- The screenshot in the device at 100 %: interface text legible, nothing stretched.
- The distance test: render the A3 poster about 720 px tall (at roughly one arcminute per pixel, what normal eyesight resolves from 2 m); the headline reads.
- `preflight.run` and `font.list` clean; in PdfCraft the page sizes include the bleed and every font is embedded.
