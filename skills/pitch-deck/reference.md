# Decks: kinds, sizes and DeckCraft's export options

## Kinds of decks

| deck | slides, in order | length |
|---|---|---|
| **Investor pitch** | title + one-line pitch · problem · solution · product (screens) · why now · market (size, who) · business model · traction (one chart) · competition (a 2×2 or a table) · team · the ask (amount, use of funds) · contact | 10–14 |
| **Sales deck** | the customer's situation · cost of the problem · what changes with the product · how it works (3 steps) · proof (case, numbers, logos) · offer and pricing · next step | 8–12 |
| **Quarterly / KPI review** | summary (3 numbers) · goals vs results (table) · one slide per area with one chart · what went wrong and why · next quarter's goals · asks | 8–15 |
| **Case study** | client and goal · challenge · what we did · results (numbers first) · quote · what's next | 6–8 |
| **Webinar / talk** | title · who's speaking · agenda · one idea per section · recap · Q&A · contact | 15–30 |

## Sizes

- 16:9 widescreen: `file.new {size: [960, 540]}` (points; renders 1920 × 1080 at `scale: 2`).
- 4:3: `[720, 540]`. A4 portrait handout deck: `design.slideSize {preset: …}` — check
  `app_commands "design.slideSize"`.
- PNG per slide: `file.export {path, format: "png", all: true, scale: 2}` → `<name>1.png`, `<name>2.png`, …

## Type on slides

| element | size (presented) | size (read on screen) |
|---|---|---|
| slide title | 32–44 pt | 28–36 pt |
| body | 20–28 pt | 16–20 pt |
| chart labels, captions | 14–18 pt | 12–14 pt |
| footnotes, sources | 10–12 pt | 9–10 pt |

Two families at most (the theme's major and minor fonts). DeckCraft maps Office fonts to bundled
ones (Calibri → Carlito, Arial → Liberation Sans, Aptos/Segoe → Inter): a brand that needs
Calibri metrics is safe, a brand font that is not bundled needs the user's font file.

## Export options (`file.export`)

- PDF: `layout: slides | notes | handouts`, `perPage: 1|2|3|4|6|9`, `paper: letter|a4|legal|a3`,
  `dpi` 36–600 (200), `slides: "1-3,5"`, `includeHidden`.
- PPTX: the deck as it is, for PowerPoint or Keynote users.
- GIF: `width`, `secondsPerSlide`, `loop` — a looping preview for chat or social.
- There is no DOCX, XLSX, SVG or video export: a video of the deck goes through EffectCraft or
  FilmCraft from the PNGs.
