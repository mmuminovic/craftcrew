---
name: graphic-design
description: For every static visual for social media or ads (post, ad, poster, carousel slide, thumbnail, cover, banner) - one focal point, a reading order, a grid with margins, a type scale for phones, brand colors, then checked at phone size in two rounds. With social-formats and ad-creative.
---

# Graphic design

A feed post is seen for about a second, on a phone, among hundreds of others. It works when one
thing is seen first, the message reads in that second, and nothing looks accidental. The numbers
below are for a 1080 px wide canvas; [reference.md](reference.md) has the layouts, the type scale
and the spacing for each size.

## Before you draw

1. **The concept.** What it says and which template it follows (skill `ad-creative`;
   `concepts.md` in the session's folder). Without a concept, write one line: the message, the
   audience, the one action. The headline, the supporting line and the CTA are written with the
   skill `copywriting`.
2. **The brand.** `brand.json` (skill `brand-kit`): colors, fonts, logo. Without one, choose a
   restrained palette (one dark, one light, one accent) and one sans-serif family, and say so.
3. **The material.** The picture carries most posts, so look first for the real one: the
   product photo, the app screen, the team, the place (skill `craftcrew-basics` › Material,
   references and quick questions). When this message may ask and the main picture is missing,
   ask for it in the quick quiz as a `files` question; when two directions really differ (photo-led
   or type-led, playful or premium), as a `choice`. Without it: a free stock photo for a setting or
   a mood (Unsplash, Pexels; `fetch_file` with source and license), retouched and cropped for
   this layout, or a type-led layout that needs no picture; never a stock photo pretending to be
   the user's product or team. A layout reference you found is described in
   `design-direction.md`, not copied.
4. **The reading order.** Write it down before drawing, at most three steps:
   1. the focal point (the headline *or* the picture, never both at the same size);
   2. the support (one line, or the product);
   3. the action or the sign-off (CTA, logo).
   Everything else is cut or made quieter.
5. **The direction**, in `design-direction.md` in the session's folder, before any frame:
   - **from the subject:** what the product's world looks like (its materials, places, objects,
     the words its people use); the distinctive choices come from there, not from "a modern ad";
   - **colors:** 4–6 named HEX values with roles, from `brand.json`;
   - **type:** the families and what each one does;
   - **layout:** two or three different layouts sketched as quick wireframes (text boxes, gray
     rectangles) or ASCII, and which one you chose and why;
   - **the one bold move:** the single thing people will remember (a huge word, an unusual crop,
     one strong color field). Everything around it stays quiet.
   Then **review the direction against the brief:** for each choice ask "would I make this for
   any product in this category?" If yes, it is a default, not a choice: change it and write
   what changed. The look-generated list in [reference.md](reference.md) shows today's defaults.
   A direction the user or the brand pinned down wins over this test.

## Rules

**Focal point.** One element is clearly the biggest and strongest: at least twice the size of
the next one. If two things compete, shrink one.

**Grid and margins.** Margins of at least 80 px on a 1080 frame (more in the platform's safe
zones, skill `social-formats`). Align every element to the same few edges: one left edge for all
text, or one center axis, not both. Spacing only from the scale 8, 16, 24, 32, 48, 64, 96, 128 px;
related things close (16–24 px), groups apart (64–96 px).

**Type.** One family (two at most: heading and body from `brand.json`). Sizes from the scale in
the reference: on a 1080 frame a headline is 96–150 px, a supporting line 44–56 px, body text
never under 36 px, the smallest legal line 28 px. Headlines: 2–4 lines, line height 1.0–1.1, the
breaks keeping phrases together (no single word alone on the last line), left-aligned unless the
whole layout is centered and short. Bold for the headline, regular for the rest; no outlines, no
glow, no more than two weights.

**Color.** About 60% background, 30% secondary (panels, photo), 10% accent. The accent marks only
the one thing to notice or press (the CTA, one highlight). A strong color owns a whole region
(a background, a panel) rather than being sprinkled in small spots. Text contrast at least 4.5:1
(3:1 for headlines over 60 px); check the pair, do not guess. Secondary text on a colored
background is a lighter or darker shade of that color, never gray. Light text on dark needs a
little more line height and one step more weight. Never text straight on a busy photo: put it on
the photo's empty area, a solid panel, or a scrim (reference › Photos and text).

**One bright element, quiet chrome.** The richness goes to one place. The focal picture, object
or chart carries the color, the material and the detail; everything around it (panels, labels,
buttons, the logo line) stays in the neutrals and the one accent, so the bright element reads at
once. A generated look does the reverse: it spreads color and effects over the chrome (the
backgrounds, borders, buttons and labels) and leaves nothing to look at. You can say in one
sentence what the bright element shows and why it belongs to this product; if you cannot, it is
decoration.

**Space.** At least a third of the frame is empty. Five or six elements at most: headline,
support line, picture, logo, CTA, and one badge only if it matters. When it looks crowded, remove
something; do not shrink everything. Rhythm comes from contrast between tight and generous
spacing (a headline and its line close, the groups far apart), not from one gap repeated
everywhere; more space above a group than inside it. Group by closeness before adding boxes or
lines. Nothing overlaps unless on purpose, nothing runs off the frame.

**Pictures.** One main picture, big (40% of the frame or more), cropped on purpose: faces and
products on the thirds, people looking toward the text, nothing important cut at the edge. The
key visual is a moment: the result or the human moment the product makes possible, rather than
the product on a pedestal. Plan the empty area for the text before choosing or making the
picture, so the headline never covers what matters. Real product screens only, cropped to the
part that matters and large enough that the UI text reads. Photos from PhotoCraft or LightCraft
(skill `product-photo`), placed with `transfer`.

**Generated pictures** (made with `generate_image`, skill `image-generation`, or brought by the
user from their own AI tool such as ArtCraft; prompts in `prompts.md`, skill `ad-creative`): no
text or logo generated into them — the headline, the copy
and the logo are set here, in the brand's fonts. Before using one, look at it zoomed in for
generated errors: hands and fingers, eyes and teeth, a warped product or label, fake letters on
signs and packaging, objects melting into each other. Fix them (PhotoCraft retouch, or another
variant), never place them as they are. A picture that must be wider or taller is extended
(content-aware fill, or the tool's outpainting), never stretched.

**Logo and CTA.** The logo small (about 8–12% of the frame width), in a corner or at the bottom,
with its clear space; never the focal point of an ad. The CTA, when there is one, as a button or
underlined line in the accent color, 40–48 px text, with padding 24 × 40 px.

**What makes it look generated or amateur, and is never done** (more in [reference.md](reference.md)
› Looks generated):
- everything centered and the same size; text boxes in every corner;
- gradients, glows, drop shadows, bevels or 3D text on everything;
- emoji as icons, mixed icon styles, clip-art;
- three or more fonts, or decorative fonts for body text;
- text touching or nearly touching an edge; elements placed by eye that almost line up;
- a stock photo of smiling people at a laptop; a fake interface;
- a rainbow of colors outside the brand; every line in its own colored box;
- filling every empty area "because it was empty";
- one word of the headline in another color or italic "for emphasis"; gradient text;
- a small ALL-CAPS label above every headline; numbers 01 / 02 / 03 on things that are not steps;
- system fonts (Impact, Arial Black) as the display face; a circle or blob cut around a photo
  instead of a real cut-out;
- identical rounded cards with the same soft shadow as the whole layout.

## Build

Check every command and its parameters with `app_commands` for the installed version first.

- **FigCraft** (preferred for layouts): one frame per format (`frame.create` with `width`,
  `height`), auto layout for stacks of text so spacing stays even, text styles for the type scale
  (find them with `app_commands`, filter `"text style"`), the logo and pictures placed with
  `file.import`. For a series, make the layout a component and change only the content.
- **VectorCraft:** an artboard per format, guides at the margins, the same type scale.
- **PhotoCraft:** photo work first (crop, retouch, scrim, cut-outs), then the type in FigCraft or
  VectorCraft; text set in PhotoCraft only for photo-led posts.
- **DesignCraft** for print: pages at the printed size with bleed, the print PDF from it.
- **A QR code is generated, never drawn and never left as a placeholder:** DesignCraft
  `object.qrCode` with `type: "url"`, `content` (the exact link, tracking included) and `rect`
  (where and how large); the reply's `content` is what the code holds: compare it with the link
  character by character. It is vector art in a swatch `color`: dark on a light background, a quiet
  zone of four modules all round, its side at least the scanning distance ÷ 10 (in the hand 25 mm,
  from 1 m 100 mm). A shorter link makes a coarser code that scans from farther. For a layout in
  another app, make the code in a small DesignCraft document, export it as a PDF (it stays vector)
  and place that file; where the app places only images, as a PNG of at least 1200 px a side,
  never scaled up afterwards. A scan with a phone from the printed proof is the user's: say so.
- Start from the template's layout (reference › Layouts), not from an empty frame.

### A picture from code (`render_html`)

For a layout that is mostly type, shapes, a chart or a table, the page can be the design: write
one HTML (or SVG) file in the session's folder and turn it into a PNG with `render_html {path,
width, height, name}`. It is rendered by the Chromium browser on this computer (Chrome, Edge,
Brave); without one the tool says so, and the layout is built in the apps instead.

- **One file per format**, sized for it: `html, body { margin: 0; width: 1080px; height: 1350px }`
  and the same `width` and `height` in the call. Size with CSS (px, `vw`, `vh`), not with script
  that measures the window.
- **Everything local.** Pictures, fonts (`@font-face` with a file from `fetch_file`, or a font
  the computer has) and scripts are files next to the page, linked by a relative path, or
  inline. A page that names a web address (a CDN script, a web font link) is refused, and
  nothing is loaded from the network.
- The same rules as any layout here: the grid, the type scale, one focal point, the brand's
  colors and fonts.
- The PNG lands in the assets folder and comes back in the answer: **look at it**, fix the page,
  render again (a new file each time, never over the last). When it is one piece of a bigger
  design, place it: FigCraft `file.import`, VectorCraft `file.place`, PhotoCraft as skill
  `craftcrew-basics` says (› Placing an image into PhotoCraft).

## Look, fix, look again (at least two rounds)

1. **Full size:** `app_screenshot` of the frame. Is everything on the grid, the spacing even, any
   text touching an edge, any word alone on a line?
2. **Phone size:** export a small copy (`file.export` with `scale` about 0.35, into `review/` in the
   session's folder) or zoom out and take an `app_screenshot` at about 375 px wide. Can you read the
   headline and the CTA? Is the focal point still the first thing you see?
3. **One-second test:** look at the small copy for a moment and write what you saw first, second,
   third. If it is not the reading order from step 4 above, change sizes or remove elements.
4. **Squint test:** blur your view (or look at an even smaller copy): only the focal point and the
   big shapes should remain. If everything melts into one gray, the contrast or the hierarchy is
   too weak.
5. **Grayscale test:** a copy in grayscale (PhotoCraft: the image's desaturate or grayscale
   command, found with `app_commands`, on a duplicate). The headline and the CTA must still stand
   out from what is behind them; if they melt in, the contrast is in the hue only: change the
   lightness.
6. **Specificity test:** could a competitor put their logo on it unchanged? Then it is generic:
   go back to the one bold move and the subject's world.
7. Fix the biggest problem, export again, look again. Write the rounds into `design-notes.md` in
   the session's folder: what you saw, what you changed.
8. **Last pass, remove one thing.** Before exporting the final, take away one element, effect or
   color that does not earn its place, as you would take off one accessory before leaving the
   house. Refine what is there; do not add new graphics in the last pass.

## Checklist

- [ ] One focal point, at least twice the size of the next element; reading order as planned.
- [ ] Margins ≥ 80 px and the platform's safe zones; every element on the grid.
- [ ] Type from the scale; nothing under 28 px on a 1080 frame; one or two families.
- [ ] The main picture is the user's real one, or free stock with its source and license noted
      (never standing in for the user's own product).
- [ ] Contrast checked for every text over its background, and in the grayscale copy.
- [ ] Generated pictures: no generated text or logo, no generated errors left.
- [ ] A third of the frame empty; at most six elements.
- [ ] Logo small with its clear space; one CTA in the accent color.
- [ ] Nothing from the "never" list.
- [ ] `design-direction.md` written and checked against the defaults; one bold move, the rest
      quiet.
- [ ] One bright element carries the color and the detail; no effect or second color on the
      chrome around it.
- [ ] Passes the specificity test: only this brand could publish it.
- [ ] Two rounds of look-and-fix done and the last remove-one pass, noted in `design-notes.md`.

## At the end

The files, and for each one the reading order you aimed for, the one bold move, and what changed
between the rounds.

Parts adapted from the `frontend-design` and `canvas-design` skills of Anthropic and from
Impeccable by Paul Bakaus (Apache 2.0), and the rule of one bright element and quiet chrome from
unslop by Damir Sokolovsky (CC BY 4.0). The licenses are in NOTICE.md next to this file.
