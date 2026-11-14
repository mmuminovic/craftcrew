---
name: ui-design-system
description: Build a UI design system in FigCraft from the brand - color variables with Light and Dark modes, text styles, spacing and radius scales, and core components with variants and states (buttons, inputs, cards, navigation, modals) - so every screen is built from the same parts. Use it before designing app or website screens, or when the user asks for a design system, UI kit, style guide, tokens or components.
---

# UI design system

Screens built from one system look consistent and change in one place. Make the system first,
then the screens (skill `ui-screens`).

## When

- A design system file is in the session's folder (`design-system.figcraft`): open it and use it;
  add what is missing.
- None yet: build it with the steps below. The brand comes from `brand.json` (skill `brand-kit`)
  or what the user gave; without either, propose a neutral palette and say so.

## Steps

Check every command and its parameters with `app_commands` for FigCraft (filter e.g.
`"variable style component"`) before you use it; with the official `figcraft__…` tools,
`run_command` runs the same commands.

1. **Start.** `file.newFromTemplate` with `template: "design-system"` gives a ready structure
   (styles, variables with Light/Dark, components) to adapt; or `file.new` for an empty file.
2. **Color variables.** A collection `Color` (`variable.createCollection`) with the modes `Light`
   and `Dark` (`variable.addMode`), then one variable per semantic role (`variable.create`,
   `variable.set` per mode) — the roles in [reference.md](reference.md). Brand colors go into the
   roles (`primary` = brand primary), not straight onto layers.
3. **Fonts**, before the text styles. Follow the skill `typography`.
   - **Websites:** the brand's fonts from `brand.json` (the name in
     `fonts.<role>.apps.figcraft`), else a pair from the `typography` reference.
   - **Apps:** the platform's system font for everything (iOS and macOS SF Pro, Android Roboto,
     Windows Segoe UI Variable); the brand's font only for headings, or more, when the brand asks.
   - **Check in FigCraft:** `text.fonts {family}` must return that family with the style (for an
     unknown family it answers for Inter, so compare the returned `family`). A font that is not
     there (SF Pro and Segoe UI often are not; Roboto is built in): the closest one that is (Inter
     for SF Pro and Segoe UI), the same style names, and say in the overview that the app uses the
     system font.
4. **Text styles** (`style.create` with `type: "text"`, names like `Type/Heading L`): the type scale
   for the platform from the reference, each with family, style (weight), size and line height
   set. Figures in tables and lists that are compared in tabular figures (`tnum`; `text.fonts
   {family, features: true}` says whether the font has it).
5. **Spacing, radius, elevation:** number variables (`Space/1`…`Space/10`, `Radius/S|M|L`) and
   effect styles for the shadows (`style.create` with `type: "effect"`).
6. **Components** (`component.create` from a frame with auto layout; variants with
   `component.addVariant` / `component.combineVariants`, properties with `component.addProperty`):
   the list in the reference, each with its variants, sizes and states. Every fill, stroke and text
   bound to a variable or style (`variable.bind`, `style.apply`), never a raw hex.
7. **Check** both modes: switch the mode (`variable.setMode`) and look at every component with
   `app_screenshot`. Contrast and sizes from the checklist. Then the fonts: `text.missingFonts {}`
   lists nothing (it reports families only and opens a window in the app; if it names a family
   that `text.fonts` has, ask again a moment later, after the font scan); compare each style's
   `fontStyle` with `text.fonts {family}` (a missing style is not reported); look at the type
   scale on the overview zoomed in: the letter shapes are the planned font, not Inter
   (`typography`, step 7). A fallback font is an error: fix it before handing over.
8. **Save and show:** `file.saveAs` with `path` → `design-system.figcraft` in the session's folder;
   a page "Overview" with the palette, type scale and components, exported with `file.export` as
   `design-system.png`.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the platform, the brand's source (`brand.json` or a neutral palette), the fonts checked in FigCraft, the component list | the palette roles, the fonts and the component list | every role has a color; every font is there or has a named stand-in |
| `foundations` | color variables in Light and Dark, text styles, spacing, radius and shadows | an `app_screenshot` of the palette and the type scale in both modes | AA contrast in both modes; every text style complete |
| `components` | the components with their variants and states, bound to variables and styles | an `app_screenshot` of every component in Light and Dark | every state there; no raw colors or sizes |
| `finals` | `design-system.figcraft` and the overview `design-system.png` | the overview | the checklist passes; no fallback font |

## Using it in screens

Screens use instances of the components (`instance.create`) and only the variables and styles —
if a screen needs something new, add it to the system first, then use it.

## Checklist

- [ ] Every color role exists in Light and Dark; text on its background reaches WCAG AA:
      4.5:1 for body text, 3:1 for large text (≥ 24 px, or 18.5 px bold) and UI parts (borders, icons).
- [ ] Every component has all its states (default, hover, pressed, focus, disabled; error for
      inputs); focus is visible.
- [ ] Touch targets ≥ 44 × 44 pt (iOS) / 48 × 48 dp (Android); on the web ≥ 24 × 24 px with
      spacing.
- [ ] Names follow one pattern: `Button/Primary/M/Default`, `Color/text-muted`, `Type/Body`.
- [ ] No raw colors or font sizes in components.
- [ ] No fallback font in any text style (checked in FigCraft and on the overview export).
- [ ] Every text style has its family, weight, size and line height; the scale follows the
      reference for the platform.

## At the end

The file and the overview, the roles and components made, and what you assumed (palette, fonts).
The fonts per style group (family, styles), and any platform font drawn with a stand-in in
FigCraft (e.g. "SF Pro → Inter: not installed here; the app uses the system font").
