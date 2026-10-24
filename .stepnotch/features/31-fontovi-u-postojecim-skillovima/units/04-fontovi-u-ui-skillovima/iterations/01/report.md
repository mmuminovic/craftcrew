---
schema_version: 1
iteration: 1
intent: initial
summary: ui-design-system gets a Fonts step (brand fonts for websites, the platform's system font for apps, checked in FigCraft with a stand-in when it is missing), fully specified text styles with tabular figures, a fallback check and a type scale in reference.md (ratio, line height, line length, web/desktop, iOS and Android scales); ui-screens uses only text styles and checks for fallback on export; ux-review gets a Typography criterion
created_at: 2026-10-24T22:30:00+02:00
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "I ran FigCraft 0.10's `text.fonts` with the installed `figcraft-cli` (headless, HOME in a temp folder). On this Mac it lists Inter, Roboto and Helvetica Neue, but not SF Pro or Segoe UI. So the skill says to draw a missing platform font with a stand-in (Inter), keep the style names, and say so in the overview and the summary. Another Mac with SF Pro installed would list it."
  - "`--no-system-fonts` (for renders that match on every machine) exists only on `figcraft-cli` and as the `FIGCRAFT_NO_SYSTEM_FONTS` variable, not as a FigCraft command. Agents work only through the MCP tools, so the skills don't mention it. A CraftCrew option to start FigCraft headless with it would make it usable."
  - "The iOS (Apple text styles) and Android (Material 3) sizes in `ui-design-system/reference.md` come from the platforms' published defaults as I know them, not from a source checked in this unit; check them against the current HIG and Material pages."
  - "Only `cargo test -p craftcrew-core skills` ran (8 passed); the full `cargo xtask ci` is left to stepnotch's check."
---

## What I did
- **`skills/ui-design-system/SKILL.md`**
  - **3. Fonts** (new, before the text styles), criterion 1:
    - follow `typography`;
    - websites use the brand's fonts (`fonts.<role>.apps.figcraft`), else a `typography` pair;
    - apps use the platform's system font (SF Pro, Roboto, Segoe UI Variable), with the brand font only for headings when the brand asks;
    - the font is checked in FigCraft with `text.fonts {family}`, comparing the returned `family` (an unknown family answers for Inter);
    - a font that is missing gets a stand-in, and the overview says so.
  - **4. Text styles:** the platform's scale from the reference; family, weight, size and line height always set; tabular figures (`tnum`, checked with `text.fonts {family, features: true}`) for compared numbers.
  - **7. Check:** `text.missingFonts {}` is clean (with FigCraft's quirks: families only, a window opens, ask again after the font scan); each style is compared with `text.fonts {family}` (a missing style isn't reported); the type scale is looked at zoomed in (`typography` step 7).
  - **Checklist:** "No fallback font in any text style", and every text style has family, weight, size and line height following the reference.
  - **At the end:** fonts per style group, and any stand-in.
- **`skills/ui-design-system/reference.md` › Type scale**, criterion 1:
  - one ratio (1.25, or 1.2 for dense apps), line heights (about 1.5 for body, 1.2–1.3 for headings), line length 45–75 characters on the web;
  - minimum body size: 16 px on the web, 13 on macOS, 14 on Windows;
  - a `Type/Numeric` style with tabular figures;
  - the iOS scale (Apple text styles, body 17 pt, Dynamic Type) and the Android scale (Material 3, body 16 sp).
- **`skills/ui-screens/SKILL.md`**, criterion 2:
  - every text uses a text style from the system (`style.apply`), never a font, size or weight set on the layer;
  - after export, `text.missingFonts {}` and zoomed exported screens; a fallback is fixed in the style;
  - a checklist item; the summary lists the fonts.
- **`skills/ux-review`**, criterion 3: step 4 checks typography (hierarchy, line length, Dynamic Type or scaling to about 200 %, fallback fonts); `reference.md` gets criterion **12 Typography** and a sample row in the template.
- `cargo test -p craftcrew-core skills`: 8 passed (criterion 4).
