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

## Video: never ship, and the gates

For a video, run these two lists on the frames before you score. They are what makes a film
read as generated or unfinished, whatever its idea. How each is avoided while building: skill
`motion-direction`.

**Never ship.** Any one of these caps the named criterion at 2, and taking it out is among the
first changes:

| # | In the film | Criterion |
|---|---|---|
| 1 | page furniture over a shot: a name or a label in a corner, a scene number or counter ("02 / SPEAK"), a timecode, a progress bar, header or footer bars, corner brackets | Pacing |
| 2 | a slide layout: a headline block held on the left with a picture on the right, a small label above every headline, a title followed by its content | Pacing |
| 3 | generic interface cards with invented names and numbers where the real product has real ones | Message |
| 4 | invented proof: a statistic, a customer logo, a quote or a result that is not in the user's material; a wall of numbers | Copy |
| 5 | slogan copy: three one-word sentences, "Not just X. It's Y.", "Unlock…", "Meet X", "the future of…" | Copy |
| 6 | the first thing the name suggests as the idea (stars for a star name, a rocket for a launch) | Message |
| 7 | an empty, black or still first frame; a logo or a title card first | Hook |
| 8 | the same transition on every seam; a cross-fade, a color wipe or an empty frame between scenes | Pacing |
| 9 | a small card alone on an empty ground; one object pinned at the same place through three or more shots | Pacing |
| 10 | a headline typed letter by letter with a caret outside the product's own input field; a screen shake or flash; text that fades while it rises; wide-spaced letters pulling together | Typography |
| 11 | a move used more than twice; a beat too fast to follow; a held frame with nothing to read | Pacing |
| 12 | a website-footer ending (logo, tagline, button and address at once), a still logo card, a fade to nothing | Call to action |

**Gates.** Measure each on the exported file and write the number into the review: a gate is
passed or failed, never "about right". The times come from the frames you exported (step 2),
from the cut points of a CraftCrew project (FilmCraft `sequence.inspect`) or from the plan's cue
sheet; say which.

| Gate | Passes when | Measure |
|---|---|---|
| the render | it plays, is not black, the picture moves, the length is the planned one, sound is there when planned | the export's reply and the frame series |
| first frame | frame 0.0 is not empty and differs from the frame at 0.5 s | those two frames |
| no hole | at no seam more than 3 empty or flat frames in a row | the frames 2 before and 2 after each seam |
| reading time | every line stays on screen at least **words ÷ 3 + 0.5 s** (and at least 1.5 s when no voice says it), still while it is read | the time it appears and the time it leaves |
| end hold | at the end, a picture in which nothing changes lasts **at most 1.4 s**; the end card as a whole 1.5–2.5 s (2 s or more when it carries the CTA) | frames at 1.4 s, 0.7 s and 0 s before the end |
| last shot | from the last cut to the end is **at most a quarter of the film**; claim and end card together about a fifth | the time of the last cut and the length |
| one hero | two panels in one frame only if one has at least twice the other's area, or the camera moves between them | the frame series |
| the proof is readable | interface text at least 4 % of the frame height; the fragment shown at least 55 % of the frame width | a frame of each product shot |
| statements | contrast at least 7:1; no word under the smallest size of the skill `typography` (reference › Hierarchy for video) | frames with text, zoomed in |
| flashing | nothing flashes more than three times a second | the frames around every hit |

A failed gate goes into "What to change first" with its number and the fix ("the end card is
frozen for 3.2 s: cut it to 2 s and keep the light drifting"). For a still image or a deck
these two lists do not apply.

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

## Brand voice check

For a piece of a brand whose `brand.json` has a `tone` (skill `brand-kit`, reference › Tone). Read
every line of copy in the piece, in this order:

1. **`tone.avoid`:** a word or pattern from it anywhere in the piece.
2. **`tone.rules`:** each habit: sentence length, who speaks to whom, punctuation, emoji, numbers.
3. **`tone.voice` and `tone.means`:** does the line sound like each word, or like what that word
   is said not to mean?
4. **Beside `tone.samples`:** would the same hand have written both?
5. **`tone.cta`**, and the names of the product and its features, spelled and capitalized as the
   brand writes them.
6. **Claims**, with or without a `tone`: a superlative with nothing behind it ("best", "fastest",
   "the only"), a guarantee, a health or money promise, a comparison with a competitor, a quote
   without a name. List them as claims to back or to remove; whether one is allowed is for the
   user and their lawyer, not for the review.

| Severity | When | It costs |
|---|---|---|
| **High** | contradicts the voice in the headline, the hook or the CTA; a word of `tone.avoid` in any of them; a claim nothing in the material backs | the Copy and Brand rows score 2 at most; it is among the three changes that matter most |
| **Medium** | off the rules in the body (a sentence twice the usual length, "users" where the brand says "you"), a feature name written another way | one point in the Copy row |
| **Low** | a matter of taste the tone does not settle | listed under "Also worth fixing" |

Each finding: where (the time or the area), the line as it is, what of the tone it breaks, the
severity, and the line rewritten. A rewrite keeps the fact and the offer and changes only the
voice; a number that is not in the material is never added to make a line stronger.

| Where | Before | After | Why |
|---|---|---|---|
| Headline, 0–2 s | "Revolutionize your prayer routine!!" | "Know every prayer time, wherever you are." | High: "revolutionize" and "!!" are in `tone.avoid`; "calm" means no urgency words |
| Body, 6 s | "Users can configure notification preferences in settings." | "Choose which prayers remind you." | Medium: the brand says "you", in sentences of 6–12 words |
| CTA | "Click here to learn more" | "Download the app" | Medium: `tone.cta` is a short verb first, the action itself |

With a `tone` whose `source` is `"assumed"`, say that the findings are measured against a guess,
and keep the severities one step lower. Without a `tone`: only that the piece keeps one voice from
the first line to the last, and the claims.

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

## Gates (video)
| Gate | Measured | Result |
|---|---|---|
| End hold | 0.9 s without change; the end card 2.1 s | pass |
| Last shot | 3.0 s of 15.0 s (20 %) | pass |
| Reading time | "Never miss a prayer" (4 words) on screen 1.2 s; needs 1.8 s | fail |
| … | | |

Never-ship items found: <number and where, or "none">.

## Brand voice
Checked against: <`brand.json` › tone, read from … | assumed | no tone: one voice and claims only>

| Where | Before | After | Severity | Why |
|---|---|---|---|---|
| Headline, 0–2 s | "…" | "…" | High | … |

Claims to back or remove: <the line and what would back it, or "none">.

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
