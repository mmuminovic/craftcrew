---
schema_version: 1
iteration: 1
ran_at: '2026-10-16T20:49:17.810Z'
all_passed: false
checks:
  - command: cargo xtask ci
    passed: false
    exit_code: 1
    duration_ms: 274410
---

## cargo xtask ci

_✗ failed (exit 1) · 274410 ms_

```text
mary in English: what you did, in which apps, where the results are (paths) and
what did not work, if anything did not.

## Notes for the apps

- Under automation PhotoCraft refuses commands that work with paths (`file.open`, `file.save`, `file.saveAs`, `file.saveACopy`, `file.export.*`, `layer.exportAs`). Open with the `app_call` method `app.open {"path": …}`, and save and export with `app.save {"path": …}` (format by extension: `.psd` and `.pcraft` keep the layers, `.png` and `.jpg` are flattened), with paths in ~/CraftCrew; send to another app with the `transfer` tool.

## Session

This is message 3 of a session the user is having with you. All of the session's work is in one folder, `/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm`: save every file you make there (results, exports, files moved between apps), and find the files of the earlier messages there. Go on from what is already done; do not start over unless the user asks.

## Session journal

`crew.md` in the session folder is CraftCrew's journal of this session: who did what, with which files. Read it before you start; do not edit it. Its newest entries you do not remember:

<!-- craftcrew task ss4dbd -->
## Message 1 · 16.10. 22:49 · Claude · VectorCraft, PhotoCraft · done

**Asked:** Draw a logo with a fox

**Result:** OK

**Files:** none

<!-- craftcrew task 8z62sh -->
## Message 2 · 16.10. 22:49 · Claude · VectorCraft · done

**Asked:** Make it red

**Result:** OK

**Files:** none

## Skills

How-tos for common jobs, in `/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills`. Before a job one of them fits, read its `SKILL.md` and follow it:

- `ad-variants` — Make A/B test variants of an ad from one master, each changing one thing (headline, CTA, color, visual or layout), named consistently and listed in variants.csv with the hypothesis behind each. Use it when the user asks for ad variants, A/B or split tests, several versions of a creative, or options to test. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/ad-variants/SKILL.md`)
- `app-store-assets` — App Store and Google Play screenshots, the Play feature graphic and an app preview video - sizes, a consistent set with device frames and benefit headlines, made in FigCraft and exported without transparency. Use it when the user asks for store screenshots, store listing graphics, an app preview or launch assets for an iOS or Android app. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/app-store-assets/SKILL.md`)
- `brand-kit` — Collect a brand's colors, fonts, logo versions and tone into brand.json in the session folder, so every file of a campaign matches. Use it when the user gives brand material (logo, style guide, colors) or asks for anything on-brand, and before any other marketing skill when there is no brand.json yet. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/brand-kit/SKILL.md`)
- `campaign-pack` — Package a finished campaign for hand-off - final files exported into deliverables/<platform>/, source projects kept, thumbnails and poster frames, a contact sheet of everything and a README of what is where - without deleting or overwriting anything. Use it when the user asks to package, deliver, hand off, wrap up or export everything of a campaign or session. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/campaign-pack/SKILL.md`)
- `craftcrew-basics` — How to work in the ArtCraft apps (VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft, FigCraft) through the CraftCrew tools. Use it for any task that opens, edits, exports or moves files in these apps. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/craftcrew-basics/SKILL.md`)
- `creative-review` — A marketing audit of a finished image, ad or video - hook, message, readability, safe zones, pacing, captions, brand and call to action, each scored 1-5 with concrete fixes - written to review-<file>.md. Use it when the user asks to review, audit, critique or improve a creative, or asks what could be done better. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/creative-review/SKILL.md`)
- `product-photo` — Turn product photos into a consistent set for a web shop, social media and ads - develop and match them in LightCraft, clean or white backgrounds, shadow, retouch and crops per channel in PhotoCraft - without touching the originals. Use it when the user gives product photos to edit, asks for e-commerce or catalog images, packshots, or a matching photo set. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/product-photo/SKILL.md`)
- `promo-video` — Make a short promo or ad video for social media in EffectCraft or FilmCraft - hook, problem, product, proof, call to action and end card - in 15, 30 and 60 second cuts with burned-in captions, then export MP4 and a poster frame. Use it when the user asks for a promo, teaser, ad, reel, trailer or launch video. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/promo-video/SKILL.md`)
- `social-formats` — Sizes, safe zones and export settings for Instagram, TikTok, YouTube, Facebook, LinkedIn, X and Pinterest, and how to make every format from one master design or video. Use it when the user asks for social media posts, stories, reels, thumbnails or covers, or for "all formats" of a visual. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/social-formats/SKILL.md`)
- `ui-design-system` — Build a UI design system in FigCraft from the brand - color variables with Light and Dark modes, text styles, spacing and radius scales, and core components with variants and states (buttons, inputs, cards, navigation, modals) - so every screen is built from the same parts. Use it before designing app or website screens, or when the user asks for a design system, UI kit, style guide, tokens or components. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/ui-design-system/SKILL.md`)
- `ui-screens` — Design the screens and flows of a website, web app, desktop app, mobile app, e-commerce store or productivity app in FigCraft - brief, user flows, wireframes, high-fidelity screens from the design system with every state, responsive sizes, a clickable prototype and a Dev Mode hand-off. Use it when the user asks for UI or UX design, screens, a landing page, a dashboard, an app design, a prototype, wireframes or mockups. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/ui-screens/SKILL.md`)
- `ux-review` — A UX and UI audit of app or website screens - a FigCraft design, screenshots or a live product - against usability heuristics, accessibility (WCAG AA contrast, text size, touch targets, focus), consistency with the design system, hierarchy, flow and platform rules, scored 1-5 per screen with the top problems by severity and fixes, in ux-review-<name>.md. Use it when the user asks to review, audit, critique or improve a UI, UX, screen, flow, app or website design. (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpmGwvUe/workspace/sessions/gxjywm/.claude/skills/ux-review/SKILL.md`)

---

Now a PNG
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    a_session_goes_on_in_one_folder_and_another_is_independent

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.12s

error: test failed, to rerun pass `-p craftcrew --test sessions`
error: cargo test --workspace: exited with exit status: 101
```
