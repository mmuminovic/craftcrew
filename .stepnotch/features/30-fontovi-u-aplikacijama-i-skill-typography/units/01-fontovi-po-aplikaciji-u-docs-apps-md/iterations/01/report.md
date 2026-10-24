---
schema_version: 1
iteration: 1
intent: initial
summary: docs/APPS.md › Fonts — per-app table (list, adding, missing, replace, fallback), notes per app with sources at the installed tags, "Font facts for skills"; runtime checks as steps in docs/SMOKE.md
created_at: 2026-10-24T23:50:00+02:00
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Sources are the installed versions' tags (`<app>/<path>@v<version>:<line>`), not the local checkouts. The brief asked for the local repos, but they are 11–15 Oct HEADs (VC 0.9, PC 0.7, …) and the apps installed now are VC 0.16, PC 0.15.1, LC 0.13, DC 0.12, EC 0.16, FC 0.12, FigCraft 0.10, SC 0.12.1; their font commands differ (e.g. FigCraft gained `text.missingFonts`/`text.loadFont`). The local repos were not changed (git status empty; HEADs as in the table at the top: vectorcraft 2ac3ba2b, photocraft 308ef632, lightcraft 76b53778, designcraft 835edae, effectcraft 0b2d85b8, filmcraft 0800a8b0; FigCraft and SoundCraft have no local repo). The tags read are in that table's 'refreshed against' column."
  - "Not verified in a running app: written as steps in docs/SMOKE.md › Fonts (VectorCraft's Missing Fonts dialog and findFontFiles→addFontFiles, PhotoCraft's missing-font display and the Missing Glyph Protection command, DesignCraft font.list/font.replace/preflight against the app, EffectCraft's warning on open, FilmCraft burned-in caption font and template fonts after a restart, FigCraft's missingFonts during the background scan and loadFont outside the read root)."
  - "DesignCraft and FigCraft were read from source and checked only with `describe`/`--help`/`commands`; the other six were checked with headless `run`/`exec` where the notes say 'checked'."
  - "For the typography skill: DesignCraft has no list of installed fonts on the channel, LightCraft has no font choice at all (Inter SemiBold), SoundCraft has no fonts. The skill has to say so per app."
---

## What I did
- **Research:** four parallel agents read the installed tags (source tarballs from codeload.github.com), the installed command lists and MCP tool names, and ran the installed `<app>-cli` headless with HOME and the profile variable in a scratch folder (no app launched, no system font folder touched).
- **`docs/APPS.md` › Fonts** (before the app sections):
  - a table for all 8 apps: list, adding, missing (how reported), replace, what the text draws in when its font is missing;
  - a "Common to all" note: an unknown family never fails anywhere; it is stored as given and drawn in the fallback;
  - one subsection per app with List / Sources / Adding / Missing / Replacing / Setting / Special, each claim with a source;
  - **Font facts for skills**: a few lines per app for the typography skill to take.
- **Missing capabilities are stated explicitly:**
  - LightCraft: "no font list on the channel and no font choice";
  - DesignCraft: "no list of installed fonts on the channel";
  - SoundCraft: "no text, no fonts";
  - "no command" for PhotoCraft adding, EffectCraft and FigCraft replacing.
- **`docs/SMOKE.md` › Fonts (by hand, not run yet):** six steps for what needs a running app.

## Main findings
- **Fallbacks:** VectorCraft and DesignCraft draw missing fonts in Source Sans 3 (DesignCraft tries a metric twin first). PhotoCraft, EffectCraft, FilmCraft and FigCraft draw them in Inter (EffectCraft also tries a metric alias). LightCraft is always Inter SemiBold.
- **Where it is reported:**
  - Only PhotoCraft warns in the command result itself.
  - VectorCraft warns on PDF/PNG/EPS export but not on open or SVG.
  - DesignCraft reports through `font.list` and `preflight.run`, not `file.open`.
  - EffectCraft reports through `file.findMissing`, FilmCraft through `graphics.fonts.used`, FigCraft through `text.missingFonts` (families only).
- **Adding a font:**
  - only VectorCraft (`text.findFontFiles` → `text.addFontFiles`, risky Profile) and FigCraft (`text.loadFont`, session only) have commands;
  - DesignCraft has `Document Fonts/` and `font.reload`, EffectCraft `EFFECTCRAFT_FONT_DIRS`;
  - PhotoCraft and FilmCraft need an OS install and a new process.
