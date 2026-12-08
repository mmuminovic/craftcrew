---
name: Real estate sign (for sale / for rent)
category: Posters & print
description: Sign on a building, fence or site, read from the street or a passing car: three things only (what, the phone number, who), all vector, no images. Built in VectorCraft as a 1000×700 mm print PDF with the mounting holes kept clear, with the matching variant (sale or rent) in the same system.
skills: graphic-design, typography, brand-kit
plan_first: false
---
Make a `{{LISTING_TYPE}}` sign for `{{BRAND}}` in VectorCraft, read from a passing car: three things and nothing more, what it is, the phone number and who. Make the other variant (for sale or for rent) in the same system. Use typography and graphic-design for the layout and brand-kit for the brand.

## Inputs

- `{{BRAND}}` — the agency, or the owner's name when there is no agency (required).
- `{{LISTING_TYPE}}` — "for sale" or "for rent", worded in `{{LANGUAGE}}` as the market writes it (required).
- `{{PHONE}}` — from `info.txt` (required).
- `{{LISTING_FACT}}` — one fact such as the floor area or the number of rooms (optional; only from `info.txt`).
- `{{URL}}` — the listing (optional; from `info.txt`); `{{QR_FILE}}` — the user's own QR code for it as SVG or PDF (optional; without it the code is generated in DesignCraft).
- `{{SIGN_SIZE}}` — the sign's size (default: 1000×700 mm landscape).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}` — from `brand/` or `brand.json`; high contrast; the font open and strong, with 1 and 7, 6 and 8 clearly distinct.
- `{{LANGUAGE}}`, `{{MARKET}}` — of the words and the phone format (default: from the user's words).
- `{{PRINTER_SPEC}}` — the sign maker's spec: material, hole positions, bleed (optional; it wins over every default below). `{{COLOR_PROFILE}}` — the output profile they name (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` — the logo as SVG (required), the fonts; `info.txt` — the listing type, phone, the one fact, the listing address (required).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_sign_1000x700.vectorcraft` and `_sign_print.pdf` (bleed; hole marks on a non-printing layer).
3. The other variant: `{{SLUG}}_sign_<variant>_print.pdf` in the same system.
4. A preview PNG of each.
5. `review.md` — the checks below with their results; `handoff.md` — the material to confirm, and a call to the number on the sign before printing.

## Work plan

1. Read the material. Write `brief.md`. If there is no phone number or no vector logo, stop before building and list it.
2. Set the listing type and the phone number first, at the sizes below; then the logo; then the fact or QR only if they fit without crowding.
3. Build the second variant by changing only the words and, if the brand wants, the colour.
4. Review against **Checks**, fix, export, write `review.md` and `handoff.md`.

## Print spec

- `{{SIGN_SIZE}}`, bleed 5 mm unless the spec says otherwise, safe margin 30 mm; nothing within 40 mm of each corner (mounting holes) unless the spec gives the hole positions.
- All text as vectors; no images.
- Material such as aluminium composite or PVC with UV-resistant print, confirmed with the sign maker.
- Print PDF with bleed and the hole layer set not to print; fonts outlined or embedded (keep an editable copy). Do not promise a CMYK file: `handoff.md` names `{{COLOR_PROFILE}}` as the printer's conversion.

## Hierarchy

1. `{{LISTING_TYPE}}`: letter height 120–150 mm, capitals tracked +5 %, in the upper half.
2. `{{PHONE}}`: figure height 90–110 mm, tabular figures, grouped in the blocks the market uses, in the lower half.
3. The logo: bottom left or right, 60–80 mm tall.
4. `{{LISTING_FACT}}` or the QR code (at least 80 mm, read from about 0.8 m, four-module quiet zone): only if there is room.

## Craft rules

- A QR code is generated, never drawn by hand: without `{{QR_FILE}}`, DesignCraft's `object.qrCode` (`type: "url"`, `content`: `{{URL}}` exactly, `rect`) in a small document of its own, exported as a PDF and placed in VectorCraft with `file.place`, so it stays vector; its reply's `content` is what the code holds. Without DesignCraft in the session the sign goes without the code and `handoff.md` says so.
- The phone number is the sign: never smaller for the sake of a logo or a slogan.
- No photo of the property (it is right behind the sign) and no generated images.
- The fact is exactly as `info.txt` states it; no "luxury", "best price" or other claims.
- Dark on light or light on dark, readable in rain and at dusk.

## Checks

- The phone number compared with `info.txt` digit by digit, and its grouping checked against the market's format.
- The distance test: render the sign about 170 px wide (at roughly one arcminute per pixel, what normal eyesight resolves from 20 m); the listing type and the number read.
- Contrast of text to background at least 7:1, measured.
- Nothing in the hole zones; the hole layer does not print (checked in the PDF).
- The QR code, when the sign has one: a generated one holds `{{URL}}` character by character (the `content` that `object.qrCode` answered); it is at least 80 mm with its quiet zone.
