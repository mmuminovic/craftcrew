---
name: brand-kit
description: Collect a brand's colors, fonts, logo versions and tone into brand.json in the session folder, so every file of a campaign matches. Use it when the user gives brand material (logo, style guide, colors) or asks for anything on-brand, and before any other marketing skill when there is no brand.json yet.
---

# Brand kit

One file, `brand.json` in the session's folder, says how the brand looks and sounds. Every other
marketing skill (`social-formats`, `promo-video`, `ad-variants`, …) reads it, so v1, v2 and every
format of a campaign use the same colors, fonts and logo.

## When

- `brand.json` exists in the session's folder (`workspace_info` says where): read it and use it.
  Change it only when the user asks or gives new brand material, and say what changed.
- It does not exist and the task is on-brand work: make it first, with the steps below.

## Steps

1. **Look at the material.** The material folders the user gave (listed in your instructions under
   `## Material`) and the session's folder: logos (SVG, PDF, PNG), style guides, earlier work,
   screenshots of the product. A written style guide wins over what you measure.
2. **Logo.** Open each logo in VectorCraft (vector) or PhotoCraft (raster) — check the open command
   with `app_commands` (filter `"open"`). Note which versions exist: full and mark only, for light
   and for dark backgrounds. If only one exists, say so; make a version for the other background
   only when the user asks.
3. **Colors.** Read them, do not guess:
   - vector files: `app_call` with `document.inspect` (VectorCraft, DesignCraft, FigCraft) lists
     fills, swatches and styles;
   - raster files: look closely with `app_screenshot` and sample the main areas.
   Give each color a role: `primary`, `secondary`, `accent`, `background`, `text` (more if the guide
   has them). HEX, uppercase, `#RRGGBB`.
4. **Fonts.** From the style guide or the vector files' text. Check with `app_commands`
   (filter `"font"`) that the app can use them; if a font is not there, pick a close one that is,
   write both in `brand.json` (`fallback`) and say so in the summary. Never claim a font that is not
   installed.
5. **Tone.** From the guide or earlier copy: a few words for the voice, words to use, words never
   to use, how CTAs are written.
6. **Rules.** Clear space around the logo, smallest logo size, what never to do (stretch, recolor,
   put on busy photos).
7. **Write `brand.json`** in the session's folder, as in [reference.md](reference.md). Mark
   everything you assumed in `assumptions`.
8. **Check.** A small swatch sheet: one frame with every color (name and HEX), the fonts in use and
   the logo on light and dark, exported as `brand-sheet.png` (FigCraft or VectorCraft). Look at it
   with `app_screenshot`.

## Using it

- Colors only from `brand.json`; text in `colors.text` on `colors.background` (or what the guide
  pairs). Check that small text is readable; if a pairing is too weak, say so.
- Headings in `fonts.heading`, body in `fonts.body`.
- The logo from `logo` (the version for the background you use), never smaller than
  `rules.min_logo_px`, with `rules.clearspace` around it.
- Copy in the brand's `tone`; none of `tone.avoid`.

## At the end

Say where `brand.json` and `brand-sheet.png` are, which values came from the material and which you
assumed, and what is missing (e.g. no dark version of the logo).
