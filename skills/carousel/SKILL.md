---
name: carousel
description: Make a swipeable carousel for Instagram, LinkedIn (a PDF document post) or TikTok photo mode - one of five slide-by-slide structures, a first slide that works alone in the feed, one idea per slide, the same template on every slide, one CTA at the end - exported as numbered PNGs (and a PDF for LinkedIn) with the caption. Use it when the user asks for a carousel, slides, a swipe post, a LinkedIn document or a multi-image post.
---

# Carousel

A carousel is not a blog post cut into squares. Every slide does two jobs: say one thing, and
make the next swipe worth it.

## Steps

1. **Content and goal.** What the carousel teaches or shows, for whom, and the one action at the
   end. The brand from `brand.json` (skill `brand-kit`); claims only from real material (skill
   `ad-creative`, `proof.md`).
2. **Structure** from [frameworks.md](frameworks.md):

   | The content is… | Structure |
   |---|---|
   | a list of tools, tips or resources | A: Value stack |
   | a result with the system behind it | B: Problem and proof |
   | several named techniques on one theme | C: Technique list |
   | a strong opinion about a common practice | D: Opinion |
   | a product or workflow you can show | E: Walkthrough |

3. **Write the slides** in `carousel.md` in the session's folder before designing: slide number,
   the one idea, the text (a title of up to ~8 words and at most ~25 words more), the picture.
   Cut any slide that repeats another. A number promised on slide 1 is delivered exactly. The
   slide texts and the caption follow the skill `copywriting`: in the request's language, specific,
   checked against its list of generated patterns.
4. **Slide 1 is the thumbnail.** It must stop the scroll alone, without anyone knowing more slides
   follow: the hook as a bold headline (skill `graphic-design` › Big type), a hint to swipe (an
   arrow or "→" at the right edge, small). Write 3–5 slide-1 hooks of different types first (a
   number, a contrarian claim, a result, a curiosity gap, a POV pain; the skill `promo-video`,
   its hooks.md, has the types and the scoring) and keep the one a stranger would stop for. The
   last inside slide re-hooks into the CTA ("Save this for…", the payoff of slide 1).
5. **One template for the inside slides:** one FigCraft component (or one VectorCraft artboard
   style) with the same grid, margins, type scale, title position, slide number or progress dots,
   and logo position. Only the content changes. The first and the last slide may differ from it.
6. **Build** in FigCraft: one frame per slide, side by side in order, named `01`, `02`, …
   (`frame.create` with `width` and `height`; instances of the template component). Sizes:
   Instagram 1080 × 1350, LinkedIn 1080 × 1350 or 1080 × 1080, TikTok photo mode 1080 × 1920
   (safe band from the skill `social-formats`). Check every command with `app_commands` first.
7. **Look** at every slide with the skill `graphic-design` (full size and phone size), and at the
   whole row of slides at once: the same layout, nothing jumping between slides.
8. **Export:** each slide as PNG, `<campaign>_<platform>-carousel_<NN>_<w>x<h>.png`
   (`file.export` with `ids`, `format`, `path`); for LinkedIn also one PDF of all slides in order
   (`file.exportFramesPdf` with `path`), `<campaign>_linkedin-document.pdf`.
9. **Caption** in `caption.md`: its own hook in the first line (not a copy of slide 1), the
   context, the CTA, hashtags within the platform's limits (skill `ad-creative`, copy limits).
   LinkedIn: the post text above the document is written as a post of its own.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | `carousel.md`: the goal, the structure, 3–5 scored slide-1 hooks, every slide's idea and text; no work in the apps | the slide list and the chosen hook | one idea per slide; a promised count delivered exactly |
| `template` | slide 1 and the inside-slide template in FigCraft | slide 1 and one inside slide at phone size | slide 1 works alone and has a swipe hint |
| `slides` | every slide built from the template | one `app_screenshot` of the whole row of slides | the same layout everywhere; text readable at phone size |
| `finals` | the numbered PNGs, the LinkedIn PDF when asked, `caption.md` | the PNGs and the caption's first line | the checklist passes |

## Checklist

- [ ] Slide 1 works as a post on its own, with the best of several scored hooks; a swipe hint is there.
- [ ] One idea per slide; no filler slides; any promised count delivered exactly.
- [ ] Every inside slide uses the same template; slide numbers or dots in the same place.
- [ ] Text readable at phone size (nothing under 32 px on 1080 wide).
- [ ] One CTA, on the last slide.
- [ ] Numbered PNGs (and the PDF for LinkedIn) and `caption.md` in the session's folder.

## At the end

The structure used, the slide list (number and idea), the files, and the caption's first line.

Adapted from the carousel frameworks of marketingskills by Corey Haines (MIT; the license is in
NOTICE.md next to this file).
