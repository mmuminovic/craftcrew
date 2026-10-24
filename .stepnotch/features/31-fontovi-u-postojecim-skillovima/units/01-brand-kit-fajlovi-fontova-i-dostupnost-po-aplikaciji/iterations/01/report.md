---
schema_version: 1
iteration: 1
intent: initial
summary: brand-kit checks every role's font in each app of the campaign, copies the user's font files to `fonts/` and adds them where the app can; brand.json fonts gain `style`, `files`, `apps.<app>` and the `captions` role; no brand → a pair from `typography` written as an assumption
created_at: 2026-10-24T21:25:00+02:00
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Copying font files from the material into `fonts/` is described as a plain copy 'as you do with the logos' (the skill already copies logos that way). The brief mentions `transfer` or an app command, but `transfer` moves documents between apps, not files, and no app has a 'copy file' command. If agents should not copy with their own file tools, a CraftCrew tool for copying material into the session folder is missing."
  - "VectorCraft `text.findFontFiles`/`text.addFontFiles`, FigCraft `text.loadFont` and DesignCraft's `Document Fonts` folder are taken from `docs/APPS.md` › Fonts (read from source, not run). Not checked in a running app; `docs/SMOKE.md` › Fonts lists them."
  - "Only `cargo test -p craftcrew-core skills` ran (8 passed); the full `cargo xtask ci` is left to stepnotch's check."
---

## What I did
- **`skills/brand-kit/SKILL.md`:**
  - **When:** an older `brand.json` (without `style`, `files`, `apps`) is still valid. When the agent uses one, it fills in what is missing, writes the file back and says what it added.
  - **Step 4, Fonts**, rewritten:
    - rules come from skill `typography`, commands are checked with `app_commands`; the roles are heading, body and captions;
    - sources: the style guide, the vector files' fonts (VectorCraft `text.fonts`/`text.missingFonts` after opening, DesignCraft `documentFonts` from `file.open` and `font.list`) and font files in the material;
    - the files are copied to `fonts/` in the session's folder;
    - each font is looked up in **every** app the campaign will likely use (VectorCraft, EffectCraft, FilmCraft, DesignCraft, FigCraft, PhotoCraft when it sets text), and that app's exact name goes in `fonts.<role>.apps.<app>`. DesignCraft is checked with a test text and `font.list`; LightCraft is left out (no font choice);
    - a missing font is added where the app can when the user gave the file. VectorCraft `text.addFontFiles` is a risky command (Profile), so it goes through approval and is never worked around; a refusal means the font is missing there;
    - otherwise the app gets `null`, and the fallback must be in that app's list;
    - with no brand fonts, the agent picks a pair from `typography` › Pairs by tone, checks it in every app and writes it in `assumptions`.
  - **Step 8, Check:** `brand-sheet.png` shows every font in its role (pangram plus figures). After the export, the `typography` check runs: the missing-fonts check is clean, there is no fallback warning, and the letter shapes match.
  - **Using it:** use the name from `fonts.<role>.apps.<app>`; when it is `null`, use the fallback and say so; look up and add an app that isn't checked yet.
  - **At the end:** a table of role → font → available in → fallback in, then what was added (FigCraft only until it quits), what was replaced, refused approvals, and a pair chosen without a brand.
- **`skills/brand-kit/reference.md`:**
  - the example `brand.json` with `style`, `weight`, `files`, `fallback`, `apps.<app>` (with `null`) and the `captions` role;
  - a **Fonts** section: the meaning of each key, how `apps.<app>` holds the exact name as that app lists it, and that the older form is still valid and filled in on use;
  - an **Adding fonts** table per app, from `docs/APPS.md` › Fonts:
    - VectorCraft `text.findFontFiles` → `text.addFontFiles`, with approval;
    - FigCraft `text.loadFont`, until it quits;
    - DesignCraft `Document Fonts/` before `file.open`;
    - EffectCraft, FilmCraft and PhotoCraft: no command, the user installs the font;
    - LightCraft: not possible.
- Test: `cargo test -p craftcrew-core skills`: 8 passed (frontmatter, tool names, links).
