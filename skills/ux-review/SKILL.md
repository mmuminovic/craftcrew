---
name: ux-review
description: For a review, audit or critique of a UI, UX, screen, flow, app or website design (a FigCraft design, screenshots or a live product) - usability heuristics, accessibility (WCAG AA), consistency, hierarchy and flow, scored 1-5 per screen with the top problems and fixes, in ux-review-<name>.md.
---

# UX review

You find what will stop or slow users, rank it by how much it hurts, and say exactly how to fix
it. Do not change the design while you review it.

## Steps

Check every FigCraft command and its parameters with `app_commands` first (or the official
`figcraft__…` tools: `inspect_document`, `get_node`, `screenshot`).

1. **Context.** Product type, platform, users and their main tasks (from the user, `brief.md` in
   the session's folder, or assume and say so). Read the product type's rules in the skill
   `ui-screens` (its reference files: website, web app, desktop, mobile, e-commerce,
   productivity) and the design system (skill `ui-design-system`) if there is one.
2. **Look at every screen at real size.**
   - **FigCraft:** open the file, `app_call` with `document.inspect` (frames, components,
     styles, variables), then an `app_screenshot` of each frame zoomed to the device width; read
     colors and sizes from the layers (`node.get`) instead of guessing.
   - **Screenshots or exports** (from the material): open them in FigCraft (`file.open` with
     `path`) or PhotoCraft and look at each at the size people see.
3. **Walk the main tasks** screen by screen (the prototype if there is one: `proto.preview`):
   count the steps, note every place a user could get stuck, guess wrong or lose work.
4. **Check** each screen against the criteria in [reference.md](reference.md): contrast from the
   real colors (WCAG AA), text sizes, touch target sizes, states that exist and states that are
   missing. Typography too: hierarchy, line length, text that can grow (Dynamic Type, font
   scaling to about 200 %), and fallback fonts (FigCraft `text.missingFonts {}`; on screenshots,
   the letter shapes, skill `typography`).
5. **Signs of a generated look.** Go through [signs.md](signs.md) group by group (surfaces and
   color, type, icons, spacing, copy, components, heroes, pictures, motion) and list each sign you
   find with where it is. Then state the level: **heavy**, **light** or **none**. At "none" say
   so and suggest at most two or three refinements with exact values: never change a good screen
   to make it different. A real brand's color, typeface and logo are not signs.
6. **Score** each criterion 1–5 per screen (or for the product), with one line of evidence (screen
   and element).
7. **Problems** ranked by severity (critical, major, minor, cosmetic), each: screen, element, what
   is wrong, why it matters (the heuristic or rule), the fix. Concrete: "Checkout › Pay button:
   gray `#9AA0A6` on white is 2.6:1 — use `primary` with `on-primary` (≥ 4.5:1)". A sign of a
   generated look is cosmetic alone; many of them together are one major problem, with the level
   and the list.
8. **Quick wins:** the fixes that take minutes and help most.
9. **Write `ux-review-<name>.md`** in the session's folder with the reference's template; keep
   the screenshots you used in `review/`.
10. **Do not edit** the design unless the user asks; then make a new version (`-v2`). Asked to fix
    a generated look: the polish pass of the skill `ui-screens`, as far as the level says.

## At the end

The overall score, the critical and major problems in one line each, the level of the generated
look, and the path of the review.

The signs of a generated look are adapted from unslop by Damir Sokolovsky (CC BY 4.0; the license
and the changes are in NOTICE.md next to this file).
