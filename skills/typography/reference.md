# Typography reference

## Pairs by tone

Use only fonts that are installed or that the user gave you, never "something similar from the
internet". First the fonts that are likely there: macOS fonts the apps list, and the fonts the
apps bring themselves (Inter almost everywhere; Source Sans 3 and Source Serif 4 in VectorCraft,
DesignCraft and FigCraft; Noto Serif in EffectCraft and FilmCraft; Roboto, Montserrat, Lato, Open
Sans, Poppins, Playfair Display and Merriweather in FigCraft, `docs/APPS.md` › Fonts). Check every
one with the app's font list first. "SF Pro", the macOS interface font, is not offered by that
name: do not use it. Free fonts marked "if installed or given by the user" only then. (The macOS
fonts below were all in VectorCraft's list on a Mac on 2026-10-24; another computer may differ.)

| Tone | Headline + body | Good for | Avoid |
|---|---|---|---|
| Calm, warm | Georgia + Avenir Next | wellness, food, lifestyle | Georgia under 28 px on video |
| | Baskerville + Gill Sans | books, craft, heritage | Gill Sans for long body text |
| | Source Serif 4 + Source Sans 3 | anything editorial; bundled in several apps | — |
| Energetic, sport | Futura (Bold, Condensed ExtraBold) + Avenir Next | sport, fitness, events | Futura for body text |
| | DIN Condensed + DIN Alternate | stats, scores, timers | lowercase DIN Condensed headlines |
| | Bebas Neue + Inter (if installed or given by the user) | posters, promos | Bebas Neue below 60 px; it has no lowercase |
| Luxury, elegant | Didot + Avenir Next (Regular, Medium) | fashion, beauty, jewelry | Didot under 48 px: its hairlines disappear, worst over video |
| | Bodoni 72 + Gill Sans | premium products, invitations | heavy weights next to it |
| | Playfair Display + Lato | elegant without Didot (FigCraft has both) | Playfair in all caps with no letter spacing |
| Technical, modern | Helvetica Neue + Menlo | tech, SaaS, data | Menlo for headlines over 2 lines |
| | Inter + JetBrains Mono | apps, UI, dashboards; bundled in most apps | more than two weights of Inter in one piece |
| | Avenir Next (Demi Bold) + Avenir Next (Regular) | one family, clean | Avenir Next Ultra Light |
| Playful, kids | Chalkboard SE + Avenir Next | kids, school, games | Chalkboard SE for long text |
| | Arial Rounded MT Bold + Avenir Next | friendly brands | rounded fonts for finance or legal |
| | Poppins + Nunito Sans (FigCraft; else if installed or given by the user) | apps, education | Poppins Black for body text |
| Serious, finance | Baskerville + Helvetica Neue | banks, law, reports | decorative fonts, condensed bodies |
| | Charter + Source Sans 3 | reports, long reading | Charter under 24 px on video |
| | Merriweather + Open Sans (FigCraft; else if installed or given by the user) | annual reports, publishing | more than one serif |

Rules for any pair: one family for headlines, one for the rest; contrast by weight and size, not by
a third family; a script, handwritten or display font only for one short line, never body text.

## Hierarchy for images

Sizes in px at export size (the same scale as skill `graphic-design`). Line height: headlines
1.0–1.1, everything else 1.3–1.4. Line length: 6–10 words for body text, a headline at most 3
lines. All caps: letter spacing +5% to +10% (+50 to +100 in apps that use 1/1000 em); headlines
over 100 px: −1% to −2%.

| Format | Headline | Subhead | Body | CTA | Smallest |
|---|---|---|---|---|---|
| 1080 × 1080 | 96–150 | 44–56 | 36–40 | 40–48 | 28 |
| 1080 × 1350 | 96–150 | 44–56 | 36–40 | 40–48 | 28 |
| 1080 × 1920 | 110–160 | 48–60 | 40–44 | 44–52 | 32 |
| 1200 × 628 | 64–96 | 32–40 | 28–32 | 30–36 | 22 |
| App Store 1320 × 2868 | 120–180 (2–3 lines) | 56–72 | 44–52 | — | 40 |

## Hierarchy for video

| Format | Title, hook | On-screen text | Captions | Smallest |
|---|---|---|---|---|
| 1080 × 1920 | 100–150 | 64–90 | 52–64 | 44 |
| 1920 × 1080 | 90–140 | 56–80 | 44–56 | 36 |
| 1080 × 1080 | 90–130 | 56–80 | 44–56 | 40 |

- At most about 7 words on screen at once.
- On screen for its reading time, words ÷ 3 + 0.5 s (7 words ≈ 2.8 s), and at least 1.5 s when
  no voice says the line; longer for numbers (skill `motion-direction` › Reading time and holds).
- In and out: a short fade or slide (0.2–0.4 s), the same for every piece of text; nothing that
  makes it hard to read while it moves.
- Weight over footage: Regular or Medium and up, never Light, Thin or hairline serifs.

## Text over footage

- **Panel:** a box behind the text at 60–80 % opacity in the darkest (or lightest) brand color,
  padding about half the text size.
- **Outline:** 2–4 px (at 1080) in a dark color, or a soft shadow (blur 8–16 px, offset 0–4 px,
  50–70 % black) when the background is busy but not flat.
- **Contrast:** at least 4.5:1 for text under 60 px, 3:1 for larger; check on the brightest and
  darkest frames under the text, not on one.
- Never text on a moving face, on a logo or across a hard edge of the picture.

## Captions

- One or two lines, about 32–42 characters per line; break at a phrase, not in the middle of one.
- Above the bottom safe area of the format (skill `social-formats`: the bottom 340–480 px of
  1080 × 1920 is covered by the platforms); the same position in the whole video.
- The same font, style, size, color and box in the whole video and in every cut.
- Each caption on screen as long as its sentence is spoken; never before it.
- Karaoke-style word highlighting only when the user or the brand asks for it.
- Captions show their font only when they are burned into the video; a sidecar `.srt`/`.vtt`
  carries no font (FilmCraft: `file.exportMedia` with `burnCaptions`).

## Per app

What each app does with fonts (`docs/APPS.md` › Fonts, the installed versions of 2026-10-24).
Check every command with `app_commands` first. In all of them an unknown font name is accepted and
drawn in a fallback without an error: only the missing-fonts check shows it.

| App | List | Add | Missing check | Replace | Set |
|---|---|---|---|---|---|
| VectorCraft | `text.fontList {}`; `{family}` gives the styles and errors on a family it does not have | `text.findFontFiles {folder}`, wait for `done`, then `text.addFontFiles {files}` (risky: needs approval) | `text.missingFonts {}` must give `count: 0`; export `warnings` ("fallback font") | `text.replaceFont {from, to}` | `font` + `style` on `text.create`, `text.setStyle`, `text.setRangeStyle` |
| PhotoCraft | `type.fonts {}`; `{family}` gives styles and `postscriptName` | none: needs the font installed on the computer | `warnings` of every `type.*` call and of saving; `type.resolveMissingFonts {}` | `type.resolveMissingFonts {map}` | `font` + `fontStyle` on `type.create`, `type.setStyle` |
| LightCraft | none: no font choice | not possible | — | — | no font keys (they are errors); all text is Inter SemiBold. For another font, make a PNG elsewhere and use it as `watermark.image` |
| DesignCraft | only the document's fonts: `font.list` | none; the user's font files in a `Document Fonts` folder next to the document, then `file.open` | `font.list` (`missing`, `styleMissing`) or `preflight.run` | `font.replace {family, toFamily}` | `type.char {attrs: {fontFamily, fontStyle}}`, styles; weight is the style name |
| EffectCraft | `text.fonts {query}` (or the official `list_fonts`) | none on the channel | `file.findMissing {what: "fonts"}` must be empty | none: `layer.setText` per layer | `font` + `style` on `layer.newText`, `layer.setText` |
| FilmCraft | `fonts.list` | none | `graphics.fonts.used`: no `missing: true` | `file.replaceFonts {from, to}` (does not check `to`: list it first) | `font` + `fontStyle` on `graphics.newText`; captions `captions.setStyle {track, font}` (always SemiBold) |
| FigCraft | `text.fonts`; `{family}` gives styles | `text.loadFont {path}` (this session only) | `text.missingFonts {}` (families only; a missing style is not reported) | none: `select.sameFont` + `text.style` | `text.style {fontFamily, fontStyle or fontWeight}`, `node.set` |
| SoundCraft | none: no text | — | — | — | — |

Fallbacks to recognize in the letter shapes: **Source Sans 3** (VectorCraft, DesignCraft),
**Inter** (PhotoCraft, EffectCraft, FilmCraft, FigCraft, LightCraft).

## Licenses

Use only fonts that are installed on this computer or that the user gave you as files. Never get
a font from anywhere else, and never add a font to an app unless the user gave it and may use it.
When a brand font is missing, use the closest installed one and say so.
