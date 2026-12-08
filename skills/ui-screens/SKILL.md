---
name: ui-screens
description: Design the screens and flows of a website, web app, desktop app, mobile app, e-commerce store or productivity app in FigCraft - brief, user flows, wireframes, high-fidelity screens from the design system with every state, responsive sizes, a clickable prototype and a Dev Mode hand-off. Use it when the user asks for UI or UX design, screens, a landing page, a dashboard, an app design, a prototype, wireframes or mockups.
---

# UI screens

Design what users need to get their tasks done, with the parts of one design system, in every
state they will meet. Check every FigCraft command and its parameters with `app_commands` first
(or use the official `figcraft__…` tools: `run_command`, `batch`, `create_node`,
`set_properties`, `inspect_document`, `screenshot`, `export`).

## Read the rules for the product type

Read only the one(s) that fit (they have sizes, required screens, patterns and common mistakes):

- marketing website, landing page: [website.md](website.md)
- web app, SaaS, dashboard, admin: [web-app.md](web-app.md)
- desktop app (macOS, Windows): [desktop-app.md](desktop-app.md)
- mobile app (iOS, Android): [mobile-app.md](mobile-app.md)
- online store, product pages, checkout: [ecommerce.md](ecommerce.md)
- productivity (tasks, notes, documents, calendar, mail): [productivity.md](productivity.md)

And, with any of them, when the work includes a screen that asks for a decision — a pricing page,
a paywall or upgrade screen, a popup or banner, a signup form, the first run: what each must
have, its order, the common mistakes and three ideas to test are in
[conversion.md](conversion.md).

The sizes and platform conventions are as of 2026-10; say which ones you used, and the user's win.

## Steps

1. **Brief** (write it to `brief.md` in the session's folder): the product, who uses it, their
   3–5 main tasks, the platform(s), what success looks like. Assume what is missing and say so.
   What makes it much better (shared rules: skill `craftcrew-basics` › Material, references and
   quick questions): screenshots of the current product, the brand, 1–3 sites or apps the user
   likes. When this message may ask and the direction is open, ask in the quick quiz: those as
   `files` or `text` (links), and a `choice` for the style when two fit (dense and tool-like, or
   airy and marketing). Without them, look at 2–3 leading products of the category on the web for
   patterns (described in `brief.md`, never copied); icons and illustrations only from free
   libraries whose license allows it (`fetch_file` with source and license).
2. **Flows and screens:** for each main task, the steps and the screens it passes through; one
   list of screens (`screens.md`). Fewer screens and steps is better.
3. **Design system:** use the one in the session's folder; if there is none, make it first with
   the skill `ui-design-system` (brand from `brand-kit`).
4. **Wireframes:** grey boxes and real labels for each screen at its main size
   (`file.newFromTemplate` with `wireframe-kit`, or frames with auto layout). Check the flow end to
   end before adding detail. FigCraft's templates `mobile-app`, `landing-page` and `dashboard` are
   a good start for those types.
5. **High fidelity:** one frame per screen and size (`frame.create` with `width`, `height`,
   `name`), auto layout everywhere (`layout.add`; `node.set` with `layout`, `gap`, `padding`,
   `sizingH`/`sizingV`), instances of the system's components (`instance.create`), only its
   variables and styles. Every text uses one of the system's text styles (`style.apply`), never a
   font, size or weight set on the layer; a role the system lacks is added there first. Real content: names, numbers and copy that fit the product (no lorem
   ipsum where you can avoid it); headlines, buttons, empty states and errors are written with the
   skill `copywriting`.
6. **Every state:** for the screens that have them — empty (first use), loading (skeletons), error
   (what happened, how to fix it), success, long content, no permission, offline (mobile).
7. **Sizes:** the breakpoints or devices of the product type; re-lay out, do not just scale.
8. **Prototype:** connect the screens of each main flow (`proto.interaction.add` from the tapped
   element to the next frame; one `proto.flow.add` per flow) and look at it with `proto.preview`.
9. **Hand-off:** mark the finished frames ready for development (`node.set` with
   `devStatus: "readyForDev"`), annotate what is not obvious (behavior, limits, edge cases).
10. **Look and export:** `app_screenshot` of every screen at real size (zoomed to the device
    width); `file.export` each frame as PNG, and one overview of each flow (`flows.png`). Save the
    file (`file.saveAs`, `<product>.figcraft`). Then the fonts: `text.missingFonts {}` lists
    nothing, and the exported screens, zoomed in on the text, show the system's fonts, not Inter
    where another font was planned (skill `typography`, step 7). A fallback font is an error:
    fix the style and export again.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | `brief.md` and `screens.md`: the main tasks, their flows and the list of screens; no work in the apps | the flows and the screen list | every main task has a flow; no screen that could go |
| `wireframes` | grey wireframes of every screen at its main size, the design system ready (skill `ui-design-system`) | a PNG of each wireframe, in flow order | every flow works end to end |
| `screens` | high fidelity at the main size from the system's components and text styles | a PNG of each screen at real size | nothing outside the design system |
| `states-sizes` | every state (empty, loading, error…) and the other sizes, re-laid out | the PNGs of the states and sizes | every state where it can happen; every size re-laid out, not scaled |
| `finals` | the prototype, the dev hand-off, PNGs, `flows.png`, the `.figcraft` file | `flows.png` and the prototype | the checklist passes; no fallback font |

## Names

Frames and files: `<product>_<flow>_<nn>-<screen>_<w>x<h>`, e.g.
`habit_onboarding_02-goals_393x852.png`; states as `-empty`, `-error`; new versions `-v2`.

## Checklist

- [ ] Every main task can be done in the prototype, start to end.
- [ ] Same components, spacing and type everywhere; nothing outside the design system.
- [ ] Every text in a text style of the system; no fallback font (checked in the app and on the
      export).
- [ ] Every screen has its empty, loading and error states where they can happen.
- [ ] Contrast WCAG AA; touch targets 44 pt / 48 dp on mobile; visible focus on web and desktop.
- [ ] The product type's rules (the reference file you read) are met.
- [ ] Copy is short, specific and in the brand's tone; buttons say what they do.

## At the end

The flows and their screens, the files (`.figcraft`, PNGs, `flows.png`), the states covered,
the fonts (from the design system, and any platform font drawn with a stand-in), what you
assumed, and open questions for the user.
