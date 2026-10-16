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
3. **Text styles** (`style.create` with `type: "text"`, names like `Type/Heading L`): the type scale
   from the reference, in the brand's fonts.
4. **Spacing, radius, elevation:** number variables (`Space/1`…`Space/10`, `Radius/S|M|L`) and
   effect styles for the shadows (`style.create` with `type: "effect"`).
5. **Components** (`component.create` from a frame with auto layout; variants with
   `component.addVariant` / `component.combineVariants`, properties with `component.addProperty`):
   the list in the reference, each with its variants, sizes and states. Every fill, stroke and text
   bound to a variable or style (`variable.bind`, `style.apply`), never a raw hex.
6. **Check** both modes: switch the mode (`variable.setMode`) and look at every component with
   `app_screenshot`. Contrast and sizes from the checklist.
7. **Save and show:** `file.saveAs` with `path` → `design-system.figcraft` in the session's folder;
   a page "Overview" with the palette, type scale and components, exported with `file.export` as
   `design-system.png`.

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

## At the end

The file and the overview, the roles and components made, and what you assumed (palette, fonts).
