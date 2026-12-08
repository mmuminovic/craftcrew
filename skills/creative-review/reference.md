# Criteria (score 1–5)

| # | Criterion | 5 means | Look at |
|---|---|---|---|
| 1 | **Hook** (video: first 1–3 s; image: first glance) | a reason to stop scrolling at once: motion on frame 1, a face, a bold claim, a result, the product in use; picture, spoken line and on-screen text each do a different job (none just repeats another); scores ≥ 4 on the hook table in hooks.md of the skill `promo-video`; never a logo, a black frame, a title card or a fade-in first | frames 0.0–3.0 s (every 0.5 s); the thumbnail at phone size |
| 2 | **Message** | one idea, clear in 3 s, benefit before feature, specific (a number, a moment), in the customer's words; it takes a position someone could disagree with, fits the brand's position (`strategy.md`, skill `marketing-strategy`) and gives a reason to share or save it | headline, the first line of copy |
| 3 | **Design** (image, end card) | one focal point at least twice the size of the next element; a clear reading order; elements on a grid with even spacing and margins; a third of the frame empty; nothing from the "never" list of the skill `graphic-design` | full-size and phone-size screenshots, a one-second look |
| 4 | **Copy** | no generated-sounding phrases (the patterns in tells.md of the skill `copywriting`), within the platform's text limits, every claim backed by real material | the copy, `proof.md` |
| 5 | **Specificity** (image, end card) | made for this brand: a competitor could not publish it with their logo; not one of the looks in the skill `graphic-design` › Looks generated | the whole piece at phone size |
| 6 | **Readability** | every word readable at phone size; ≤ 7 words on screen at a time; contrast at least 4.5:1 for small text | zoomed-out screenshot, frames with text |
| 7 | **Typography** | the planned fonts (`brand.json`, else the ones chosen with the skill `typography`), no fallback; at most two families; a clear hierarchy with one dominant level; over footage a weight of Regular or heavier with an outline, a shadow or a panel; captions in one style throughout; all caps with added letter spacing; no single word alone on the last line of a headline, and no headline line ending on a stranded word | text zoomed in (frames or `app_screenshot`), the app's missing-fonts check when the file is open in it (skill `typography` › Per app), `brand.json` |
| 8 | **Safe zones and format** | right size and aspect for the placement; nothing important under the platform's UI | `social-formats` reference |
| 9 | **Pacing** (video) | a change every 1–2 s in the first 6 s; a re-hook at least every 5 s; every shot moves (footage, a camera move on stills, kinetic text); no title cards between parts and no still that only fades (the slideshow look); cuts and moves land on the music's beat with sound hits; no dead frames; length fits the placement | the frame series side by side |
| 10 | **Sound off** (video) | understood muted: burned-in captions, text carries the story | frames with and without captions |
| 11 | **Brand** | brand visible in the first 3 s, colors from `brand.json` (fonts as in Typography), logo used right | frames, `brand.json` |
| 12 | **Call to action** | one clear CTA, a verb, on screen long enough (≥ 2 s), at the end and early | last frames, end card |
| 13 | **Technical** | sharp, no compression artifacts, no cut-off text, clean audio levels; in generated pictures and clips no generated errors (hands, eyes, a warped product or label, fake letters, faces or objects that change or melt between shots) | full-size screenshots, frames zoomed in |

Overall score: the average of the 13 criteria (leave out the ones marked "(video)" for an image
and "(image, end card)" for a video without an end card, and say so), rounded to one decimal.

## Decks, documents, spreadsheets, drawings and 3D

For these the 13 criteria above do not fit (hook, pacing and safe zones are about feeds). Score
these instead, each 1–5, with the same template; say which kind of deliverable was reviewed.

| # | Criterion | 5 means | Look at |
|---|---|---|---|
| D1 | **Structure** | the answer or the ask first; the titles alone tell the story (a deck) or the headings (a document); nothing that does not move the decision | the slide titles or the contents list |
| D2 | **Facts** | every number, price, date and quote traced to the user's material; totals add up; placeholders marked and listed | the source files, a spreadsheet's control totals |
| D3 | **Layout** | one grid, even margins, a clear hierarchy; at most ~40 words a slide; no widow headings, split tables or text over the margins | every page or slide (`file.render`, `file.exportPng`, `page_render`) |
| D4 | **Typography** | the planned fonts embedded or available (DeckCraft `missingFonts`, WordCraft `font.missing`, CADCraft styles with `trueType: true`, PdfCraft `doc_info` fonts); sizes readable where it is used (presented: ≥ 24 pt body; read: 10–12 pt) | the app's font check, pages zoomed in |
| D5 | **Charts and tables** | real charts with titles that say the answer, labelled axes, one question each; tables with header rows and aligned numbers | each chart and table |
| D6 | **Brand** | colours, logo and fonts from `brand.json`; logo sharp (vector) | cover, first slide, title block |
| D7 | **Accuracy of measures** (drawings, 3D) | sizes match the brief to the millimetre; drawn 1:1 with the scale stated; a 3D model's proportions true | dimensions, `measure` / `app_inspect` |
| D8 | **Material and light** (3D renders) | the material reads as the real one; one consistent light and background across shots; a contact shadow | the renders side by side |
| D9 | **Hand-over** | the formats asked for (PPTX + PDF, DOCX + PDF, XLSX + CSV + PDF, DXF + PDF, PNG + GLB); names with versions; files open; nothing written over | the folder (skill `delivery-handoff`) |

Overall score for these: the average of the criteria that apply (D7 only for drawings and 3D, D8
only for 3D renders), rounded to one decimal.

**With numbers from the ad account**, read them in order to find the part to fix:

| Weak | The problem is | Fix |
|---|---|---|
| 3-second views (thumb-stop) | the opening picture | a new first frame and hook (two or three variants of other hook types); keep the rest |
| views to 15 s or 50% | what follows the hook (s 3–15) does not carry its promise | rework s 3–15, not the hook |
| click-through | the promise, the offer or the CTA is unclear | sharpen one of them |
| conversion after the click | the landing page does not continue the ad | fix the page or the claim |
| too early to tell | an ad is judged before about 3–5 × the target cost per result was spent | keep it running; add-to-carts, checkouts or sign-ups without sales point at the page, not the ad |

A strong thumb-stop with weak clicks is a hook that attracts the wrong people.

# Template

```markdown
# Review: <file>

Placement: <platform, placement, size> · Goal: <goal> · Audience: <audience> · Assumed: <what you assumed>

| Criterion | Score | Why |
|---|---|---|
| Hook | 3 | The logo animation takes the first 2 s; the app appears at 2.5 s. |
| … | | |
| Typography | 2 | 0–3 s: the headline is Inter, not Manrope ExtraBold (fallback: `file.findMissing` lists it); Light weight over footage at 4 s. |
| … | | |

One row per criterion, all 13 in the order above (n/a with the reason for a criterion that does
not apply).

**Overall: 3.4 / 5**

## What to change first
1. **<what>** — at <time/area>: <how>. Why: <effect>.
   Typography fixes name the font, weight, size and where the panel goes: "Headline at 0–3 s:
   Manrope ExtraBold 120 px (was Inter, the fallback), on a 70 % `#1B1B1B` panel behind the
   text, padding 60 px".
2. …
3. …

## Also worth fixing
- …

## What works
- …

Frames: `review/<file>-<time>.png`
```
