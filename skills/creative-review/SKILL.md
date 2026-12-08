---
name: creative-review
description: For a review, audit or critique of a finished image, ad, video, deck, document, spreadsheet, drawing or 3D render, or when asked what could be better - hook, message, readability, typography, pacing, brand and hand-over scored 1-5 with concrete fixes, in review-<file>.md.
---

# Creative review

You judge a finished creative the way a performance marketer would, and say exactly what to change.
Do not change the original while you review it.

## Steps

1. **What it is for.** From the user's message and the session: platform and placement, goal
   (awareness, installs, sales), audience. If unknown, assume the most likely one and say so.
   `brand.json` in the session's folder (skill `brand-kit`) is the brand to check against;
   the sizes and safe zones are in the skill `social-formats`.
2. **Look at it closely.**
   - **Image:** open it (PhotoCraft or FigCraft) and take an `app_screenshot` at full size and one
     zoomed out to about phone size (≈ 375 px wide): what still reads there is what people see.
   - **Video:** take frames at fixed times into `review/` in the session's folder: 0.0, 0.5, 1.0,
     1.5, 2.0 and 3.0 s, then every 2–3 s, and the last frame. FilmCraft: `file.exportFrame` with `path`,
     `format` and `time`; EffectCraft: move the time (find the command with `app_commands`, filter
     `"time frame"`) and `comp.saveFrameAs` with `path`. Look at each frame. Note where cuts fall,
     when the product, the brand and the CTA first appear, how long text stays on screen.
     **The first 3 seconds get the closest look**, because most viewers never see the rest:
     - *the slideshow test:* the frames 0.0–3.0 s side by side — does each look different from
       the one before? Is frame 0.0 already the strongest picture, moving, with the hook text
       readable, or is it black, a logo, a title card or a fade-in?
     - *the stranger test:* frame 0.0 at phone size — would someone who does not know the product
       stop scrolling? Muted, is the hook understood from these frames alone?
     - *the hook score:* name the hook's type and score it with the table of the skill
       `promo-video` (its hooks.md › Scoring); write it in the Hook row;
     - in the rest: a re-hook at least every 5 s, every shot moving (a camera move, kinetic text,
       footage), no title card between parts, no still that only fades, sound hits on the cuts;
     - *never ship, and the gates:* run the list and measure the gates of
       [reference.md](reference.md) › Video: never ship, and the gates (the end hold, the last
       shot's share, every line's reading time), and write the numbers into the review.
   - **Deck, document, spreadsheet, drawing, 3D render:** look at every slide or page (DeckCraft
     `file.render`, WordCraft `file.exportPng {page}`, PdfCraft `page_render`, GridCraft and
     CADCraft `app_screenshot`), the renders side by side; use the criteria D1–D9 of the reference
     instead of the feed criteria.
   Check every command and its parameters with `app_commands` first.
3. **Fonts.** When the file is CraftCrew's (a project in the session's folder) and opens in its
   app, run that app's missing-fonts check (skill `typography` › Per app, from `docs/APPS.md` ›
   Fonts; e.g. VectorCraft and FigCraft `text.missingFonts {}`, EffectCraft
   `file.findMissing {what: "fonts"}`, FilmCraft `graphics.fonts.used`) and compare the fonts
   with `brand.json`. Otherwise (an export, a screenshot, someone else's file) judge only by the
   letter shapes on zoomed frames (`typography`, step 7) and write in the Typography row that it
   is an estimate.
4. **Score** each criterion in [reference.md](reference.md) 1–5, each with one line of why, based on
   what you saw (name the frame or time). The Copy row is judged against the generated patterns
   and the competitor test of the skill `copywriting`.
   **The brand's voice:** when `brand.json` has a `tone`, read every line of the piece (headline,
   on-screen text, spoken lines, caption, CTA) against it as [reference.md](reference.md) › Brand
   voice check says: each finding with its severity (high, medium, low) and, for the worst, the
   line before and after. Without a `tone`, check that the piece keeps one voice and say that
   there was none to check against.
5. **The three changes that matter most**, most impact first: what to change, where (time or area),
   how, and why it helps. Concrete: "At 0–2 s show the app screen with the headline 'Never miss a
   prayer' instead of the logo animation", not "make the hook stronger". A video that fails the
   slideshow test gets its first change in the first 3 s: a new first frame and hook (with the
   hook type and its three parts written out), or two hook variants to test. A typography fix names
   the font, weight, size and where the panel goes.
6. **Write `review-<file>.md`** in the session's folder with the template from the reference, and
   keep the frames in `review/`.
7. **Do not edit** the creative unless the user asks; then make a new version (`-v2`) and keep the
   original.

## At the end

The overall score, the top three changes in one line each, and the path of the review.

Parts adapted from marketingskills by Corey Haines (MIT) and from Anthropic's `frontend-design`
skill and Impeccable by Paul Bakaus (Apache 2.0); the video never-ship list and gates from
motionmaxxing by Tejas Makwana (Apache 2.0) and cinetic by Leonxlnx (MIT); the brand voice check
from Anthropic's `brand-review` skill (Apache 2.0). The licenses are in NOTICE.md next to this
file.
