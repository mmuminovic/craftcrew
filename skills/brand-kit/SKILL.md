---
name: brand-kit
description: For brand material the user gives (logo, style guide, colors), anything on-brand, and before any marketing skill when there is no brand.json yet - the brand's colors, fonts, logo versions and tone collected into brand.json in the session folder, so every file of a campaign matches.
---

# Brand kit

One file, `brand.json` in the session's folder, says how the brand looks and sounds. Every other
marketing skill (`social-formats`, `promo-video`, `ad-variants`, …) reads it, so v1, v2 and every
format of a campaign use the same colors, fonts and logo.

## When

- `brand.json` exists in the session's folder (`workspace_info` says where): read it and use it.
  Change it only when the user asks or gives new brand material, and say what changed.
- It does not exist and the task is on-brand work: make it first, with the steps below.
- An older `brand.json` whose fonts have no `style`, `files` or `apps` is still valid. When you use
  it, fill in what is missing for the apps you use (step 4), write it back and say what you added.

## Steps

1. **Look at the material.** The material folders the user gave (listed in your instructions under
   `## Material`) and the session's folder: logos (SVG, PDF, PNG), style guides, earlier work,
   screenshots of the product. A written style guide wins over what you measure.
   **Missing logo or colors** (shared rules: skill `craftcrew-basics` › Material, references
   and quick questions): when this message may ask, ask in the quiz for the logo file (SVG or a
   large PNG) and the style guide as `files`, and as a `text` question the website address; the
   logo drawn from scratch is never the brand's logo. Without them, read the brand's own website
   (the address the user gave, or found by searching for the brand's name) for its colors, fonts
   and tone, download its logo from there with `fetch_file` only when it is the user's own brand,
   and mark in `brand.json` which values were read from the web and need confirming.
2. **Logo.** Open each logo in VectorCraft (vector) or PhotoCraft (raster) — check the open command
   with `app_commands` (filter `"open"`). Note which versions exist: full and mark only, for light
   and for dark backgrounds. If only one exists, say so; make a version for the other background
   only when the user asks. When the kit has the logo only as one file, or the user asks for the
   logo files, write the set in one call into `logo/` in the session's folder: VectorCraft
   `document.exportForScreens` with `folder` and `exportPreset: "Logo Package"` (one of
   `document.exportPresets.list`), or with `formats` rows of your own (`svg`, `pdf`, and `png` at
   `scale` 1 and 2 and `width` 512). The files are named after the artboards: name those first
   (`<brand>-logo`, `<brand>-mark`, `<brand>-logo-dark`).
3. **Colors.** Read them, do not guess:
   - vector files: `app_call` with `document.inspect` (VectorCraft, DesignCraft, FigCraft) lists
     fills, swatches and styles;
   - raster files: look closely with `app_screenshot` and sample the main areas.
   Give each color a role: `primary`, `secondary`, `accent`, `background`, `text` (more if the guide
   has them). HEX, uppercase, `#RRGGBB`.
4. **Fonts.** The rules for choosing and checking fonts are in skill `typography`; the font
   commands of each app are in its reference (› Per app). Check every command with `app_commands`
   (filter `"font"`) for the installed version first. Roles: `heading`, `body` and `captions`
   (subtitles and burned-in captions on video).
   - **Sources:** the style guide; the fonts used in the brand's vector files (VectorCraft: after
     opening, `text.fonts {}` lists them and `text.missingFonts {}` names the ones this computer
     does not have; DesignCraft: `documentFonts` in the result of `file.open`, then `font.list`);
     and font files in the material (`.ttf`, `.otf`, `.ttc`).
   - **Font files:** copy each one from the material into `fonts/` in the session's folder, under
     its own name, as you do with the logos: a plain copy, never converted. Only files the user
     gave; never get a font from anywhere else.
   - **Every app, not once:** each app has its own font list. For every app the campaign will
     likely use (VectorCraft, EffectCraft, FilmCraft, DesignCraft, FigCraft, and PhotoCraft when it
     sets text) look each role's font up with that app's list command and write the exact name that
     app lists in `fonts.<role>.apps.<app>` ([reference.md](reference.md) › Fonts). DesignCraft has
     no list of installed fonts: set the font on a test text and read `font.list` (`missing`,
     `styleMissing`). LightCraft has no font choice (all its text is Inter SemiBold): leave it out.
   - **Missing, but the user gave the file:** add it where the app can ([reference.md](reference.md)
     › Adding fonts), look it up again in the list, and note what you added where. Adding a font to
     VectorCraft (`text.addFontFiles`) changes the app's Fonts folder, so CraftCrew asks the user to
     approve it: wait for the answer and never go around it (no other command, no copying into that
     folder yourself). If it is refused, the font is missing there.
   - **Missing and cannot be added:** `null` for that app; the role's `fallback` is used there. The
     fallback must be in the lists of those apps too. Never claim a font that is not there.
   - **No brand fonts** (no guide, no text in vector files, no files): pick a pair for the brand's
     tone from skill `typography` (reference › Pairs by tone), the likely installed ones first,
     check it in every app the same way, and write the pair and the tone you read in
     `assumptions`.
5. **Tone**, read from the brand's real texts, never made up. The guide's chapter on voice wins.
   Without one, collect what the brand has actually published: the website's pages, the store
   listing, emails and newsletters, posts, earlier ads, the product's own interface text (from
   the material; for the user's own brand also from its website). Five to twenty pieces, the
   recent ones first. Fewer than about 300 words in all: when this message may ask, ask for more
   as `files` or `text`. Read them as [reference.md](reference.md) › Tone says and write only what
   you can point to: `voice` (three words) with what each `means` here and what it does not,
   `rules` (habits you can count: sentence length, who speaks to whom, punctuation, emoji,
   numbers), `use`, `avoid`, `cta`, two or three `samples` quoted exactly with where each is from,
   and `source`. Two voices in the texts (a formal website, playful posts) are written as two
   under `channels`, never averaged. No texts at all: the tone read from the product and its
   audience, with `"source": "assumed"` and a line in `assumptions`, to be confirmed by the user.
6. **Rules.** Clear space around the logo, smallest logo size, what never to do (stretch, recolor,
   put on busy photos). **Motion**, when the campaign has video or animation: the brand's
   motion guide if there is one, else the character read from the tone
   ([reference.md](reference.md) › Motion).
7. **Write `brand.json`** in the session's folder, as in [reference.md](reference.md). Mark
   everything you assumed in `assumptions`.
8. **Check.** A small brand sheet: one frame with every color (name and HEX), every font in its
   role (the role's name, the pangram "The quick brown fox jumps over the lazy dog" and the figures
   "0123456789", in the role's style) and the logo on light and dark, exported as
   `brand-sheet.png` (FigCraft or VectorCraft). After the export, check it as skill `typography`
   says (step 7): the app's missing-fonts check reports nothing, the export has no fallback-font
   warning, and in `app_screenshot`, zoomed in, the letter shapes are the fonts you set, not Inter
   or Source Sans 3. Fix and export again until they are.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | what brand material exists (logos, style guide, font files, website) and what is missing; no work in the apps | the list of sources and gaps | every value to come has a source, or is marked as one to confirm |
| `logo-colors` | the logo versions noted and the colors read with their roles | the colors (role, HEX) and the logo versions | colors read from the files, not guessed; missing versions named |
| `fonts` | heading, body and captions fonts, looked up in every app the campaign uses, fonts copied to `fonts/` | the font table per app, with fallbacks | every role has the name each app lists, or a fallback that is there |
| `finals` | `brand.json` with the tone and its source and the assumptions marked, and `brand-sheet.png` | the brand sheet, and the tone with its samples | no fallback font on the sheet; the logo on light and dark; every tone entry traced to a text |

## Using it

- Colors only from `brand.json`; text in `colors.text` on `colors.background` (or what the guide
  pairs). Check that small text is readable; if a pairing is too weak, say so.
- Headings in `fonts.heading`, body in `fonts.body`, captions and subtitles in `fonts.captions`.
  In each app use the name from `fonts.<role>.apps.<app>` (and `fonts.<role>.style`); when it is
  `null`, use the `fallback` and say so. For an app that is not in `apps` yet, look the font up
  first (step 4) and add it.
- The logo from `logo` (the version for the background you use), never smaller than
  `rules.min_logo_px`, with `rules.clearspace` around it.
- Copy in the brand's `tone`: its `rules` kept, none of `tone.avoid`, and read beside
  `tone.samples` it sounds written by the same hand. A `tone` whose `source` is `"assumed"` is a
  guess: say so where the copy is delivered.
- Motion from `motion`: its character, its durations and what the logo may do (skill
  `motion-direction`, step 1). When it is `null` or missing, choose a character there and
  write it back.

## At the end

- Where `brand.json`, `brand-sheet.png` and `fonts/` are; which values came from the material and
  which you assumed; what is missing (e.g. no dark version of the logo).
- The tone in one line, and which texts it was read from (or that it is assumed).
- A table of the fonts:

  | Role | Font (family, style) | Available in | Fallback in |
  |---|---|---|---|
  | heading | Manrope ExtraBold | VectorCraft (added), FigCraft (loaded), DesignCraft | EffectCraft, FilmCraft: Avenir Next Bold |

- Then, separately: every font you added to an app (and that FigCraft's `text.loadFont` lasts only
  until the app quits), every font replaced by a fallback and why, an approval that was refused,
  and a pair you chose without a brand.

Reading the tone from the brand's own texts is adapted from the `brand-voice` skill of ECC by
Affaan Mustafa (MIT) and from the voice attributes of Anthropic's `brand-review` skill
(Apache 2.0). The licenses are in NOTICE.md next to this file.
