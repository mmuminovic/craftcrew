# Criteria (score 1–5)

| # | Criterion | 5 means | Look at |
|---|---|---|---|
| 1 | **Hook** (video: first 1–3 s; image: first glance) | a reason to stop scrolling at once: motion, a face, a bold claim, the product in use; picture, spoken line and on-screen text each do a different job (none just repeats another) | frames 0–3 s; the thumbnail at phone size |
| 2 | **Message** | one idea, clear in 3 s, benefit before feature, specific (a number, a moment), in the customer's words | headline, the first line of copy |
| 3 | **Design** (image, end card) | one focal point at least twice the size of the next element; a clear reading order; elements on a grid with even spacing and margins; a third of the frame empty; nothing from the "never" list of the skill `graphic-design` | full-size and phone-size screenshots, a one-second look |
| 4 | **Copy** | no generated-sounding phrases (the list in the skill `ad-creative`), within the platform's text limits, every claim backed by real material | the copy, `proof.md` |
| 5 | **Specificity** (image, end card) | made for this brand: a competitor could not publish it with their logo; not one of the looks in the skill `graphic-design` › Looks generated | the whole piece at phone size |
| 6 | **Readability** | every word readable at phone size; ≤ 7 words on screen at a time; contrast at least 4.5:1 for small text | zoomed-out screenshot, frames with text |
| 7 | **Safe zones and format** | right size and aspect for the placement; nothing important under the platform's UI | `social-formats` reference |
| 8 | **Pacing** (video) | a change every 1–2 s early on; no dead frames; length fits the placement | the frame series |
| 9 | **Sound off** (video) | understood muted: burned-in captions, text carries the story | frames with and without captions |
| 10 | **Brand** | brand visible in the first 3 s, colors and fonts from `brand.json`, logo used right | frames, `brand.json` |
| 11 | **Call to action** | one clear CTA, a verb, on screen long enough (≥ 2 s), at the end and early | last frames, end card |
| 12 | **Technical** | sharp, no compression artifacts, no cut-off text, clean audio levels | full-size screenshots |

Overall score: the average, rounded to one decimal.

**With numbers from the ad account**, read them in order to find the part to fix:

| Weak | The problem is | Fix |
|---|---|---|
| 3-second views (thumb-stop) | the opening picture | a new first frame; keep the rest |
| views to 15 s or 50% | what follows the hook (s 3–15) does not carry its promise | rework s 3–15, not the hook |
| click-through | the promise, the offer or the CTA is unclear | sharpen one of them |
| conversion after the click | the landing page does not continue the ad | fix the page or the claim |

A strong thumb-stop with weak clicks is a hook that attracts the wrong people.

# Template

```markdown
# Review: <file>

Placement: <platform, placement, size> · Goal: <goal> · Audience: <audience> · Assumed: <what you assumed>

| Criterion | Score | Why |
|---|---|---|
| Hook | 3 | The logo animation takes the first 2 s; the app appears at 2.5 s. |
| … | | |

**Overall: 3.4 / 5**

## What to change first
1. **<what>** — at <time/area>: <how>. Why: <effect>.
2. …
3. …

## Also worth fixing
- …

## What works
- …

Frames: `review/<file>-<time>.png`
```
