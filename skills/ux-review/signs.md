# Signs of a generated look

A screen made in a hurry, by a person or by a model, fails in the same ways: every surface glows,
every label has an emoji, the spacing is whatever was typed that day and the copy shouts. None of
it blocks a task, so the heuristics pass it; together it says that nobody decided anything, and
users trust the product less for it.

Go through every group and write down each sign you find with where it is (screen › element), one
line each. Each line below pairs the sign with its fix. With the file open in FigCraft, read the
values from the layers (`node.get`, `document.inspect`) instead of judging a screenshot by eye.

## How much to change: three levels

Count the signs before you recommend anything.

| Level | When | What the review asks for |
|---|---|---|
| **Heavy** | many signs, across color, type, icons and copy | the whole polish pass of the skill `ui-screens`, in its polish.md: a direction first, then nine passes in order |
| **Light** | a designed screen with a few signs left | only the signs found, fixed inside the palette, the type and the layout it has; a bigger idea is a suggestion, not a change |
| **None** | no sign, or one or two that the brand chose | say so plainly; two or three small refinements at most, with exact values. Never change a good screen to make it different |

A real brand is not a sign: a logo file, a color or a typeface that somebody chose stays. A violet
to blue gradient, sparkles and glow are signs even inside a logo, unless the user says they are
the brand.

## Surfaces and color

- Purple to blue or violet to pink gradients on backgrounds, cards, buttons or the active
  navigation item → one neutral surface; the accent only where it means something.
- Gradient text in headings, figures or the logo → the solid primary text color.
- Colored glows and colored shadows around cards, pills or icons → none; depth from surface steps
  and hairlines.
- Radial color washes or blurred blobs behind content → removed.
- Neon or high-contrast colored borders → a hairline: the text color at 6–10 % opacity.
- Many near-identical tints of one hue for text (five lavenders) → three text roles from one
  neutral ramp: primary, secondary, muted.
- Everything highlighted, so nothing stands out → one accent, used once or twice a screen.
- Glass cards with a white inner highlight and a colored shadow → a plain raised surface with a
  hairline.

## Type

- Headings at weight 800 or 900 → 400–500, and size for the hierarchy.
- Uppercase labels with wide letter spacing ("NAVIGATION", "PAID THIS MONTH") → sentence case at
  normal spacing.
- Too many sizes and weights on one screen → a few sizes from the scale, two weights.
- Numbers in mixed formats ("$48,210" beside "$124,860.40") → one format, tabular figures.
- Negative letter spacing on small text → zero or slightly positive.
- Italic for emphasis → color or weight.

## Icons

- Emoji as navigation icons, label decoration or status → one line-icon set, or nothing.
- Emoji inside pills and counts → the plain number.
- Icons in many sizes and colors → one size, one stroke, the color of their text role.
- Icons nudged off their column → the same icon box width in every row.
- A sparkle for anything "AI" → removed, or a plain icon where it explains something.

## Spacing

- One-off values (13, 7, 31 px) → steps of the 4 px scale.
- Rows of one list with different heights or gaps → one height, one gap.
- A group closer to its neighbour than to its own items → smaller gaps inside a group, larger
  between groups.
- Uneven padding in sibling cards → one padding.
- A large empty gap above a section and a cramped one below → one rhythm.

## Copy

- A greeting as the headline ("Welcome back, Sara!") → the page or the period as the title.
- Exclamation marks → a plain statement.
- A change with no reference ("+12%!!") → "+12% vs last month".
- Wordy placeholders ("Search anything...") → "Search".
- Hype words (supercharge, seamless, unlock, magic, revolutionize) and "AI-powered" on everything
  → what the thing does.
- A full stop after labels and buttons → none.
- Data that looks fake ("$123,456", "[X]") → plausible numbers and names.

## Components

- Glowing pills for counts, plans, shortcuts or status → quiet text, or a small keycap for a
  shortcut.
- "PRO", "New", "Beta" badges everywhere → removed, or one quiet text badge the product needs.
- Everything a full pill, from the search field to the cards → radius by size; an inner radius is
  the outer one minus the padding between them.
- Charts with rainbow bars, glowing bars or uppercase day labels → one or two series, a muted
  grid, one highlight color.
- Every chart in several shades of the accent, so nothing leads → neutral steps, the accent on the
  one thing that matters.
- A sparkline, tally or mini bar in every stat card → the number, its label and its change.
- Equal cards side by side with the same chart or layout → one main chart, compact figures, varied
  widths.
- The logo as a gradient tile with a sparkle, a glossy orb or a gradient wordmark → the product's
  name as text and a simple flat mark in one color.

## Landing pages and heroes

- A pill badge above the headline ("Introducing X 2.0") → removed, or a quiet text link when it is
  real news.
- A headline that fits any product ("Supercharge your workflow with AI") → what this product does
  and for whom.
- Floating blobs, orbs, grids and glowing lines behind the hero → a plain background, or one real
  view of the product.
- Everything stacked and centered (headline, text, buttons, a picture below) → a split, or text
  over a large view of the product.
- Three or more buttons, or chips and avatars stacked under them → one primary action and at most
  one secondary.
- "Trusted by 10,000+ teams", rows of avatar dots or five stars with no source → ask whether it is
  true; then quiet and specific, or removed.
- Feature cards with an emoji, a bold title and a vague line each → fewer features, concrete copy.

## Pictures

- Glossy 3D blobs, orbs, liquid chrome or a purple nebula as the main picture → the product
  itself, or one concrete picture of what it does.
- Robots, glowing brains, circuit lines or holograms for anything "AI" → removed, or what the
  feature actually produces.
- Text, buttons or a logo baked into a generated picture → real text in the layout over a clean
  picture.
- A picture with a hard edge and another black than the page → its background matched to the page,
  a soft mask at the edges.
- A picture in every section → one where it helps, usually only the hero.

## Motion (the prototype and the notes for development)

- Pulsing or breathing elements that are not live → still.
- Cards and buttons that grow on hover → a color or surface step on hover, a small scale down on
  press.
- Bouncy springs and overshoot on plain UI → one ease-out curve.
- Everything flying in from different sides on load → one short fade and rise, lightly staggered.
- Parallax and elements that float on scroll → a still layout.

## Right-to-left screens (Arabic, Persian, Urdu, Hebrew)

- The text aligned left, or the sidebar, the logo and the back arrow still on the left → the whole
  layout mirrored, text aligned to the start.
- Back and next arrows pointing the left-to-right way → directional icons mirrored; media controls
  and objects stay as they are.
- Progress bars filling from the left → from the right.
- Letter spacing on Arabic, usually inherited from an uppercase label style → 0.
- Fake bold or italic on Arabic, or a Latin family falling back to a system Arabic font → a family
  drawn for the script, with real weights.
- Western and Arabic-Indic digits on one screen → one digit system.
- A sign that jumps to the end of its number ("12%+") → the number kept in its own left-to-right
  run.
- Line height tuned for Latin cutting dots and vowel marks → 1.6–1.8 for body text, 1.3–1.4 for
  headings.
- Latin punctuation in Arabic text → the script's own comma and question mark.
- Gradient text, glow or animation on Quranic or other quoted text → plain text in a reading face,
  exact from a verified source.

## The template look

Not signs, but what a cleaned screen falls back to when nobody decided. Look for them after the
fixes.

- A pure grey page, the default interface font, white text and the old brand color on one button,
  for a product whose world is warm or bright → neutrals tinted toward that world, an accent from
  it.
- A headline that would fit another product with the name swapped → this product's own nouns.
- A hero picture that is an empty box or a generic image → a view of the product, or a picture
  from its world.
- Every product with the same layout, type and palette → the direction decides.

Adapted from unslop by Damir Sokolovsky (@heydamir, https://github.com/heydamir/unslop), CC BY 4.0:
the signs and the three levels, rewritten for designs in FigCraft. The license and the changes are
in NOTICE.md next to this file.
