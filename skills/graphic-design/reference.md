# Design reference

## Type scale per canvas

Sizes in px at export size. Line height: headlines 1.0–1.1, the rest 1.3–1.4. Letter spacing:
headlines over 100 px −1% to −2%, the rest 0.

| Canvas | Headline | Big number | Support line | Body | CTA | Smallest (legal, credit) |
|---|---|---|---|---|---|---|
| 1080 × 1350 feed, 1080 × 1080 | 96–150 | 260–400 | 44–56 | 36–40 | 40–48 | 28 |
| 1080 × 1920 story, reel cover | 110–160 | 300–420 | 48–60 | 40–44 | 44–52 | 32 |
| 1200 × 627 link, LinkedIn | 64–96 | 180–260 | 32–40 | 28–32 | 30–36 | 22 |
| 1280 × 720 YouTube thumbnail | 110–180 (at most 3 words; skill `youtube-package`) | — | — | — | — | — |
| 1000 × 1500 Pinterest | 90–130 | 240–360 | 40–52 | 34–38 | 38–44 | 26 |

A headline of 3–8 words at these sizes fills 2–4 lines. If it needs smaller than the low end to
fit, the text is too long: shorten it.

## Spacing

Scale: 8, 16, 24, 32, 48, 64, 96, 128.

| Between | Space |
|---|---|
| headline lines | the line height |
| headline → support line | 24–32 |
| support line → CTA | 48–64 |
| text block → picture | 64–96 |
| groups of content | 96–128 |
| outer margin (1080 wide) | 80–96; 64 minimum on 1200 × 627 |

## Layouts

Coordinates as x, y, width, height on the canvas; margins 80 px unless said.

**1080 × 1350 (4:5)**

- **Headline on top, picture below** (Demo, Callout, Problem/solution): headline block at
  80, 96, 920, ~420; picture 80, 560, 920, 620 (or full width 0, 560, 1080, 790); logo bottom left
  at 80, 1230, ~120 high.
- **Big type** (Bold headline, Big number): headline block at 80, 160, 920, ~700, left-aligned;
  support line under it at +32; logo and CTA on one baseline at y ≈ 1210.
- **Split** (Before/after, Us vs. them): two panels 0, 0, 1080, 675 and 0, 675, 1080, 675, or two
  columns 0–540 and 540–1080; the labels at the same position in each panel; a title band on top
  only if needed (0, 0, 1080, 220).
- **Full-bleed photo** (Lifestyle, Origin): photo 0, 0, 1080, 1350; text in the photo's empty area
  or in a bottom scrim 0, 850, 1080, 500 with the text at 80, 960, 920.
- **Grid** (Product grid): 2 × 3 tiles of 440 × 330 with 40 px gutters starting at 80, 300; title
  at 80, 120.

**1080 × 1080:** the same layouts with the picture shorter (about 480 high) and the headline
block at most 360 high.

**1080 × 1920 (story, reel cover):** everything important inside x 180–900, y 250–1420 (the band
safe on every platform). Headline in the upper part of the band (y 300–700), the picture in the
middle, the CTA no lower than y 1350; the bottom 500 px for background only.

**1200 × 627:** text on the left 55% (x 64–640), picture on the right 45%, vertically centered.

**1280 × 720 thumbnail:** a face or the product on one side at 40–50% of the height, 3–5 words
huge on the other; the bottom-right corner empty (duration badge).

## Photos and text

Ways to make text readable over a photo, best first:
1. **Empty area:** choose or crop the photo so the text sits on sky, wall, table or a soft
   background.
2. **Solid panel:** a block in the brand's background color behind the text, full width or from
   one edge, never a floating rounded box in the middle.
3. **Scrim:** a gradient from the text's side, black (or the brand's darkest) from 0% to 55–70%
   opacity over 40–50% of the frame. Check the contrast on the darkest and the brightest spot
   under the text.
4. **Blur or darken** the whole photo only when it is background, never when it is the subject.

Photos: one light direction across a set; cut-outs with the same soft shadow; no filters that
change the product's real colors.

## Color

- Proportion about 60 : 30 : 10 (background : secondary : accent).
- Dark text on light: `brand.json` `colors.text` on `colors.background`. Light on dark: the
  background color as the text.
- **Contrast ratio** = (L1 + 0.05) / (L2 + 0.05), L the relative luminance of the lighter (L1) and
  the darker (L2) color. At least 4.5 for text under 60 px, 3 for larger. White on a brand color
  often fails: check it, and darken the color for the panel if needed (and say so).
- A series of posts keeps the same background family; vary one color per post at most.

## Series and carousels

The same grid, margins, type scale, logo position and CTA position on every piece; only the
content changes. A slide number or progress dots in the same corner on every slide.

## Looks generated

Generated design clusters around a few looks. Each is fine when the brief or the brand asks for
it; reached for by default, it reads as "made by AI":

1. a warm cream background (about #F4F1EA) with a high-contrast serif and a terracotta or clay
   accent (about #D97757);
2. near-black with one acid-green or bright vermilion accent;
3. a newspaper look: hairline rules, square corners, dense columns;
4. content chopped into identical rounded cards, one radius everywhere, the same gray shadow
   under each, gradient washes as decoration;
5. template trimmings on any subject: a tracked-out ALL-CAPS label above every heading, lines like
   "A · B · C", "WORD — fragment" labels, tinted near-black (#0B0B0B, #111) instead of the brand's
   dark, a monospace face for small labels, "→" after every CTA;
6. one word of the headline in another color, weight or italic;
7. glow, glass and blur as decoration; gradient text; thick colored bars on the left of boxes;
   hard offset shadows; emoji or unicode symbols as icons;
8. a big number with a small label and a row of supporting stats, when the number is not the
   message.

Too loud instead of generic: lower the saturation, use fewer colors, step the weights down
(900 → 600, 700 → 500), keep one element bold. Quiet still needs a point of view: gray text on
white in one weight with identical boxes is generic, not restrained.

## Fixing a weak design (what to try, in order)

1. Remove an element.
2. Make the focal point bigger, the rest smaller.
3. Align everything to one left edge and the spacing scale.
4. Shorten the headline.
5. Change the picture's crop, or put the text on a panel.
6. Reduce the colors to background, text and one accent.
