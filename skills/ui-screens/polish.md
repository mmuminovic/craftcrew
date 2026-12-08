# The polish pass: a direction, then nine passes in order

For a screen that works and still looks generated: every surface glows, every label has an icon,
the spacing is uneven and the copy shouts. The pass keeps the product (its features, its content,
the order of its sections, its name, a real logo) and makes every size, color, word and picture a
decision. Removing the generated look is half of it: a clean screen that could belong to any
product is the next template.

Use it on your own screens after the high-fidelity step, before the states and sizes multiply
them; when the user asks to polish, clean up or redesign a screen "so it stops looking generated";
and when a review (skill `ux-review`) set the level.

## 1. Audit, and how much to change

List every sign you find, one line each with where it is. The whole list, each sign with its fix,
is signs.md of the skill `ux-review`; each pass below also names what it removes. Then choose the
level honestly:

- **Heavy** (many signs across color, type, icons and copy): the direction and all nine passes.
- **Light** (a designed screen with a few signs left): fix only what the audit found, inside the
  palette, the type, the layout and the picture it has. A bigger idea goes into the summary as a
  suggestion.
- **None:** say so. Two or three small refinements at most, with exact values, applied only when
  the user agrees. **Never change a good screen to make it different.**

## 2. The direction: five lines, then stop

Heavy level only. Write them into `design-direction.md` in the session's folder, from what the
product does and who it is for, never from what is in fashion:

- **Product:** what it does and for whom, one plain sentence.
- **Character:** two or three concrete words ("calm, exact, a little warm"). Not clean, modern,
  sleek, minimal or premium: they describe every template.
- **World:** the place or material the product belongs to (a notes app: paper and ink; a
  monitoring tool: instruments and night shifts). It sets the tint of the neutrals, the accent and
  the picture.
- **Moments:** the one or two places that get rich color, material and detail, taken from what the
  product shows (a chart whose colors each mean a series, a rendered card inside the preview).
- **Signature:** one small detail only this product would have, used consistently (a live status
  dot, keycaps, a route line). One, not five.

A real brand (`brand.json`, skill `brand-kit`) is kept and the direction is built around it. Show
the audit and the direction before any change: in a session that works in phases they are what the
user reviews; otherwise ask when this message may ask, and when it may not, go on and put both
first in the summary. A direction changed later means every pass again.

## 3. The nine passes

Finish one pass on every screen before the next begins. The order matters: spacing first, because
everything reads differently once the rhythm is right; copy before type and layout, because the
headline's length decides its size and place; pictures and motion last, because they must fit a
screen that already works without them. The values are starting points: a design system the
session already has (skill `ui-design-system`) wins, and the pass then fixes how it is used.

1. **Spacing.** Every margin, padding, gap and fixed height is a step of the 4 px scale (4, 8, 12,
   16, 20, 24, 32, 40, 48, 64, 80, 96, 128), set through auto layout and the spacing variables.
   Same thing, same size: rows of a list share one height and gap, cards of a row one padding.
   Space shows grouping: less inside a group than between groups. Icons in one column, labels on
   one line, numbers right-aligned. Navigation is the densest part: rows 32–36, 2–4 between them,
   a section label 24 above and 8 below. Page edges 24–32, cards 20–24, landing sections 80–128.
2. **Color.** One neutral ramp for background, raised surfaces, borders and text, tinted slightly
   toward the world. In apps and dashboards the surfaces stay grey: people look at them for hours
   and the content carries the color. Three text roles (primary, secondary, muted). One accent,
   used rarely: the primary action, the selection, the one figure that matters; text on it at
   4.5:1. Semantic colors only where they mean something, toned to sit in the palette. Out: hue
   gradients on surfaces, gradient text, colored glows and shadows, color washes and blobs behind
   content, neon borders. Borders are hairlines (the text color at 6–10 %). On dark themes depth
   comes from surface steps, not shadows.
3. **Icons.** Every emoji used as an icon becomes a line icon from one set: one size (16 or 18)
   and one stroke (1.5), the color of its text role, the same icon box and gap (8 or 10) in every
   row. Icons that add nothing go.
4. **Copy.** With the skill `copywriting`. The headline says what the product does for whom, so it
   could not fit another product, from facts already on the page. No exclamation marks, no
   greeting headline, short labels ("Search"), a change with what it compares to ("+12% vs last
   month"), no full stop after a headline, label or button, no hype words. A claim that cannot be
   checked ("Loved by 10,000+ teams") is asked about and listed, never kept on trust. Sample data
   is plausible. Badges ("New", "Pro") go unless the product needs them.
5. **Type.** The family for the character; a real brand font stays. One family for the interface
   and at most one partner (a mono for figures, or a display face for large headlines only). A few
   sizes and two weights, 400 and 500, 600 for rare emphasis: hierarchy from size and color, not
   weight. Sentence case; no uppercase labels with wide spacing; no negative spacing under 16 px;
   no italic for emphasis; tabular figures in one number format. Every text in a text style of the
   system (`style.apply`).
6. **Layout.** The sections and their order stay. An app keeps app proportions: the shell fills
   the frame, a sidebar of 240–280, fluid content capped near 1440–1600; never a narrow centered
   column. A landing hero is a split (text on one side, the picture at least half the width) or
   text over a large view of the product; everything stacked and centered only for a short hero
   with no picture. Long headlines align left. One primary action and at most one secondary. The
   first screen is composed as a whole, with no dead empty band. On small sizes the parts stack in
   reading order and a dense preview is simplified, not scaled down.
7. **Details.** Radius by size (controls 8–10, cards 12–16, panels 14–20), an inner radius = the
   outer one − the padding between them, never under 4. Counts and meta are quiet text, shortcuts
   small keycaps. One main chart is clearly the largest thing and has one accent on what matters;
   other data is smaller and of another kind (a ranked list, a short table). Stat cards are a
   label, a figure and a change with its reference, nothing added to fill them. The active state
   is a surface step with a hairline. Hover and focus states exist, with a visible focus ring. The
   signature detail appears where it belongs and nowhere else.
8. **Pictures.** Decoration that says nothing about the product goes (blobs, orbs, floating cubes,
   glowing grids, robots). A landing hero shows something true: the product's own screen with
   plausible data, or one picture from its world with calm empty space where the text sits. App
   screens almost never need a generated picture: their moments are a chart drawn with care,
   figures set well, real content. A picture that has to be generated: the skill `ad-creative`
   writes the prompt, and no text or logo is generated into it. An empty slot is a plain surface
   of the exact size with no text in it, so nothing unfinished ships by accident.
9. **Motion** (the prototype's transitions and the notes for development). Out: loops on things
   that are not live, growth on hover, bouncy springs, parallax. Kept: motion that explains (a
   hover is a color or surface change, a press a small scale down, a menu fades and rises a few
   pixels). One curve and a few durations: 120–180 ms for feedback, 160–220 ms for menus, 300–500
   ms for entrances; at most one entrance on load.

## Never

- Rename the product, or redraw a real logo. A logo that is itself a sign (an emoji or a sparkle
  in a gradient tile) is redrawn flat only when the user agrees.
- Change what the product is, or invent features, claims or data.
- Replace removed decoration with new decoration, or one trend with another (glass, grain, neon,
  bento grids).
- Fall back to the same look for every product: the direction decides, not habit.

## Checks

- [ ] The level is stated; at the heavy level the five lines are written and every pass follows
      them.
- [ ] Every spacing value on the 4 px scale; equal things equal; icons, labels and numbers each in
      one column.
- [ ] One neutral ramp, three text roles, one accent with enough contrast; no hue gradient,
      gradient text, glow, colored shadow or blob.
- [ ] No emoji in the interface; one icon set at one size and stroke.
- [ ] Weights 400–600; no uppercase spaced labels; numbers in one format.
- [ ] No exclamation mark, no greeting headline, no claim that was not checked.
- [ ] Nested radii add up; one main chart; one primary action per screen.
- [ ] One rich moment a screen, quiet chrome around it.
- [ ] The template check: with another product's name on it, would the screen still fit? If yes,
      push the direction in the copy, the picture and the signature detail.

In the summary: the level, the direction, a few lines per pass on what changed, the claims you
asked about and any picture left as an empty slot with its prompt.

Adapted from unslop by Damir Sokolovsky (@heydamir, https://github.com/heydamir/unslop), CC BY 4.0:
the direction, the order of the passes and their values, rewritten for designs in FigCraft. The
license and the changes are in NOTICE.md next to this file.
