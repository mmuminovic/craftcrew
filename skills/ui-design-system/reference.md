# Tokens

## Color roles (collection `Color`, modes `Light` and `Dark`)

| Variable | Use | Light (typical) | Dark (typical) |
|---|---|---|---|
| `bg` | the page / window | white or near white | near black (`#0F1115`-ish), not pure black |
| `surface` | cards, sheets, menus | white | a step lighter than `bg` |
| `surface-2` | inputs, hovered rows, wells | light grey | a step lighter than `surface` |
| `border` | dividers, input borders | light grey (3:1 against `surface` for inputs) | mid grey |
| `text` | body and headings | near black | near white |
| `text-muted` | secondary text, hints | grey (still 4.5:1 on `bg`) | light grey (4.5:1) |
| `primary` | main actions, links, selection | brand primary | brand primary, lifted for dark |
| `on-primary` | text and icons on `primary` | white or black, whichever reaches 4.5:1 | same rule |
| `focus` | focus ring | `primary` or a blue with 3:1 | same |
| `success` / `warning` / `danger` | states, validation | green / amber / red | lifted versions |
| `on-danger` | text on `danger` | white | white |

## Type scale (text styles)

One ratio for the whole scale: 1.25 for websites and roomy apps, 1.2 for dense apps (tables,
tools); sizes rounded to whole pixels and line heights to the 4-pt grid. Line height about 1.5 for
body text, 1.2–1.3 for headings. Body text lines 45–75 characters on the web (wider columns get
`Body L` or a narrower column). The fonts and the reasons for them are in the skill `typography`.

**Web and desktop** (px; 1.25 from 16; never body under 16 px on the web, 13 on macOS, 14 on
Windows):

| Style | Size / line height | Weight | Use |
|---|---|---|---|
| `Type/Display` | 40 / 48 | 700 | landing heroes |
| `Type/Heading L` | 32 / 40 | 700 | page titles |
| `Type/Heading M` | 24 / 32 | 600 | section titles |
| `Type/Heading S` | 20 / 28 | 600 | card titles |
| `Type/Body L` | 18 / 28 | 400 | long reading |
| `Type/Body` | 16 / 24 | 400 | default text (never below 16 on mobile inputs) |
| `Type/Body S` | 14 / 20 | 400 | dense UI, tables |
| `Type/Caption` | 12 / 16 | 500 | labels, meta |
| `Type/Numeric` | as `Body S` or `Body` | 400–500, tabular figures | tables, prices, timers |

**iOS** (pt, Apple's text styles; body 17, never under 11 for a caption; they grow with Dynamic
Type, so leave room): `Large Title` 34 / 41 · `Title 1` 28 / 34 · `Title 2` 22 / 28 · `Title 3` 20
/ 25 · `Headline` 17 / 22 semibold · `Body` 17 / 22 · `Callout` 16 / 21 · `Subheadline` 15 / 20 ·
`Footnote` 13 / 18 · `Caption 1` 12 / 16 · `Caption 2` 11 / 13. Name them `Type/iOS/Body` and so on.

**Android** (sp, Material 3; body 16, they scale with the font size setting): `Display S` 36 / 44 ·
`Headline M` 28 / 36 · `Headline S` 24 / 32 · `Title L` 22 / 28 · `Title M` 16 / 24 medium · `Body L`
16 / 24 · `Body M` 14 / 20 · `Label L` 14 / 20 medium · `Label S` 11 / 16 medium.

## Spacing, radius, elevation

- Space (4-pt grid): `Space/1` 4, `/2` 8, `/3` 12, `/4` 16, `/5` 20, `/6` 24, `/8` 32, `/10` 40, `/12` 48, `/16` 64.
- Radius: `Radius/S` 4, `Radius/M` 8, `Radius/L` 12, `Radius/XL` 16, `Radius/Full` 999.
- Elevation (effect styles): `Shadow/1` cards (0 1 2, 8%), `Shadow/2` menus (0 4 12, 12%), `Shadow/3` modals (0 12 32, 18%). In Dark, rely more on `surface` steps than shadows.

## Components

| Component | Variants | Sizes | States |
|---|---|---|---|
| Button | primary, secondary, ghost, danger; with/without icon | S 32, M 40, L 48 (mobile ≥ 44) | default, hover, pressed, focus, disabled, loading |
| Icon button | ghost, filled | 32, 40, 44 | same as button |
| Input / text field | text, with icon, with suffix; label + hint | M 40, L 48 | default, focus, filled, error (+ message), disabled |
| Select / dropdown | — | M, L | closed, open, disabled |
| Checkbox, radio, switch | on/off (indeterminate for checkbox) | 20–24 control, 44 target | default, focus, disabled |
| Card | plain, with media, interactive | — | default, hover, pressed |
| List item / row | one line, two lines, with avatar/icon/trailing action | 48, 56, 72 | default, hover, selected |
| Navigation | top bar, tab bar (mobile, 3–5 items), sidebar (desktop/web), breadcrumbs | — | item default, active, hover |
| Tabs / segmented control | — | — | default, active, disabled |
| Modal / dialog, sheet | with 1–2 actions | S, M | — |
| Toast / snackbar, banner | info, success, warning, danger | — | — |
| Badge, tag, avatar | — | S, M | — |
| Empty state | icon/illustration + title + text + action | — | — |
| Skeleton | line, block, avatar | — | loading |
