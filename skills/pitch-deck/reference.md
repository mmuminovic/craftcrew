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

## The deck as a narrated video

The deck is the script; the video is built again from it, not recorded off the slides.

1. **One line first:** the single thing the viewer should be able to repeat afterwards. Every
   slide moves that line forward, or goes. The order: what is broken → what everyone misses →
   the answer → why it works → the one ask. The first slide earns attention in 5 s (no agenda,
   no held logo); the last holds the ask.
2. **Narration** from the speaker notes (`slide.notes`), about 150 words a minute, one point
   per slide. Record it with `narrate` (skill `voice-over`), one clip per slide.
3. **The voice owns the clock.** Each slide lasts exactly as long as its clip plus 0.3–0.5 s;
   the lengths come from the `.srt`, never from a guess.
4. **Pictures:** export the slides as PNG (`file.export` with `format: "png"`, `all: true`,
   `width: 1920`). For a slide that builds, export one PNG per state (duplicate the slide and
   take elements off), or rebuild the slide in EffectCraft.
5. **Assemble** in FilmCraft: a 1920 × 1080 sequence, the clips on a voice track, each slide's
   PNGs over its clip (`timeline.place` with `seconds` and `duration`). An element appears when
   the voice reaches it, never before: 0.25–0.5 s each, 0.15–0.4 s apart; titles, the logo and
   the ground do not move. No fly-in, spin, bounce or typed text (skill `motion-direction`).
6. **The change between two slides marks the logic:** a quiet one for "and also", a larger
   move for a new part, the same kind for the same step.
7. A chart builds in the order it is explained: the axes, the series, then the one number that
   matters.
8. Captions from the `.srt` (skill `captions`); music, if any, far under the voice (skill
   `music-for-video`).
9. A half-size preview before the final; the file is
   `<project>_deck-video_<length>s_1920x1080.mp4`.
