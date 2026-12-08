---
name: product-demo-video
description: For a product demo or walkthrough video of an app, a website or software, built only from its real screens - FigCraft frames or the user's screenshots and recordings in a device frame, with a cursor and clicks, zooms on the region that matters, callouts, narration and music.
---

# Product demo video

A demo shows the product being used: real screens, one task carried from start to result, a
voice that says what the viewer cannot see. It is not an ad (`promo-video`, `spec-ad`), not the
store's preview clip (`app-store-assets`) and not the explanation of an idea
(`explainer-video`). How things move is in the skill `motion-direction`; fonts in `typography`.

**Only real screens.** Every screen in the film is a screenshot, a recording or a design frame of
the product as it is. Never draw an interface that does not exist, never fill a screen with
invented names, numbers or customers, never "improve" a screen. When a screen the story needs is
missing, the film waits for it or the step goes.

## Material first

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **The screens**, in this order of preference: the user's screen recordings (for motion that is
  hard to rebuild: a drag, a live chart, an animation of the product itself); screenshots at
  twice the size they will be shown (a 1920 × 1080 film that zooms to 200 % needs 3840 px wide
  screens); the product's design file in FigCraft, exported frame by frame (`file.export` with
  `ids`, `format: "png"`, `scale: 2`).
- **Data that may be shown.** Screens with real customers, people, prices or anything internal
  are shown only when the user says so; otherwise the user gives a demo account's screens, or
  the private parts are blurred. You never retype a screen with made-up data.
- **The brand**: `brand.json` (skill `brand-kit`), the logo, the product's own colors and fonts as
  they are on the screens.
- **Where it will live**, and who watches.

Not there and this message may ask: the screens as a `files` question (say which ones, by step),
the placement as a `choice`. Without screens there is no demo: write the plan, list the screens
it needs with their sizes, and stop there. Check what came with `image_info`: a screenshot
smaller than the frame cannot be zoomed.

## Plan

Everything here goes into `demo.md` in the session's folder before any app work.

1. **Where it lives decides the depth.**

   | Placement | Viewer | The demo |
   |---|---|---|
   | a homepage or landing page | has never seen the product | 1–3 features, 45–90 s, benefit first |
   | sent after a sales call | is evaluating, has to convince others | more detail, the viewer's own use case, 2–4 min |
   | a help page, a release note | already uses it | one task, as long as the task, no selling |

2. **The storyline in one sentence**: who does what with the product and what they get ("A shop
   owner sees today's orders, finds the late one and tells the customer, in under a minute").
   A product too big for one line gets several demos, one per use case or role.
3. **The steps.** Six or seven is right; past thirteen people stop watching. Cramming is the
   commonest failure: cut steps before you speed them up. The shape: the problem in one line
   (at most 5 s) → the product used for real, feature by feature → the result on screen → the
   logo and one ask.
4. **The step table**, one row per step:

   | # | Screen (file) | What happens | Zoom on | Callout (at most 6 words) | The voice says | Seconds |
   |---|---|---|---|---|---|---|

   - *Screen* names the file. A row without a file is not built.
   - *The voice says* what the screen cannot: the benefit, the result, the "so what". Not
     "here you click Reports and see a chart" but "see which channel brings paying customers,
     without exporting anything".
   - *Seconds* are an estimate (2.5 words a second) until the narration is recorded; then they
     come from its files.
5. **Narration first**, when the demo is narrated: record it with `narrate` (skill `voice-over`),
   one clip per step; each step lasts as long as its clip plus 0.3–0.5 s. The voice is never
   recorded together with the screen, so one step can be redone without the other.
6. **The storyboard**: one still per step with the zoom region drawn as a box and the callout in
   its place (skill `storyboard`, or the screens laid out in FigCraft). The user approves it
   with the step table before anything is animated.

## Build

Check every command and its parameters with `app_commands` for the app first (the names below
are examples; they change between versions), and run them with `app_execute`.

**The look grows from the product.** Ground, accent, corner radius and type come from the
screens themselves and from `brand.json`, so the film reads as the product and not as a skin
laid over it. One accent color, used for the callouts and nothing else.

**From screenshots: EffectCraft.**

- A composition per format (`comp.new` with `width`, `height`, `frameRate`, `duration`), a
  marker per step at its start (`comp.addMarker`); the narration clips imported with
  `file.import` and moved to their starts with `layer.timing`.
- **The device frame** is plain: a rounded rectangle in the product's own radius, a thin edge and
  a soft shadow (`layer.newShape`), or a simple browser bar with the product's real address. No
  branded phone or laptop unless the user gave the frame art. The screens sit inside it in
  their own composition (`layer.precompose`); frame and screens hang on one null
  (`layer.newNull`, `layer.setParent`) that the "camera" moves.
- **A change of screen** happens on the click's frame: a cut, or a swap of 4–6 frames. A long page
  scrolls as one tall screenshot moving inside the frame, eased, never at constant speed.
- **Cursor and click.** One cursor (a small image or shape layer), moving on a slightly curved
  path in 0.4–0.8 s with a long tail, resting 0.15–0.3 s before it presses. A click is shown by
  what it causes: the cursor dips for 2–3 frames and the target answers (its pressed state, then
  the next screen) within 2–4 frames. No rings, no pulses. On a phone screen a touch dot, never
  an arrow. The cursor never jumps and never waits in the middle of a screen for no reason.
- **Zoom on the region.** The camera goes to the event: key the null's position and scale
  (`keys.set` on `transform/position` and `transform/scale`, eased with `keys.setEase`), one
  move per step, 0.5–0.8 s. The region fills at least 55 % of the frame's width and its text is
  at least 4 % of the frame's height; never more zoom than the screenshot's pixels hold. Go
  straight from one region to the next when they are close; pull back to the whole screen
  between features, so the viewer knows where they are. One or two strong zooms per feature:
  constant zooming makes people dizzy.
- **Callouts**: a short label beside the element with a thin leader line, appearing when the
  voice names it and leaving when the voice moves on; the rest of the screen dims to about
  40 % instead of circles and arrows being drawn over it. One callout at a time.
- **Typing** appears only in the product's own input field, in an uneven human rhythm.

**From recordings: FilmCraft** (skill `video-editing` for the cut). Place the recording, cut the
waiting (a spinner, a page load) or run it faster with `clip.speedDuration`; a zoom is keyframes
on the clip's motion effect (`effects.setParam` with `effect: "motion"`, eased); callouts are
graphic text (`graphics.newText`). A recording whose cursor wanders is trimmed to the moves
that matter.

**Rests.** After the product's name lands, at least 1 s without a new move; after a group of
elements has arrived, half a second of rest; the opening action gets its full time. At most
three full-frame hits in the film.

**Sound and captions.** The voice, then music far under it (skill `music-for-video`), a few
quiet clicks and one whoosh per large move at most. Captions from the narration's `.srt` files
(`captions_merge`, skill `captions`). Two finals when there is music: with it, and with voice and
effects only, so the user can lay their own track under it.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `plan` | `demo.md`: the placement, the storyline, the step table with a real screen file per step, and the screens still missing; no work in the apps | `demo.md` | every step names its file; six or seven steps, or the reason for more |
| `storyboard` | one still per step with the zoom region and the callout, and the narration's first line recorded as a sample | the stills in order and the sample | every still is a real screen; the regions are readable |
| `draft` | the whole demo at half size with the narration, cursor, zooms and callouts, no music yet | the draft MP4 and a frame per step | the checklist passes; step lengths match the narration |
| `finals` | full size, with music and without, captions, a poster frame, the projects saved | the files and one frame per feature | the checklist passes again on the final files |

## Checklist

- [ ] **Only real screens**: every step names the screenshot, recording or design frame it
      shows; no drawn or retyped interface; no invented name, number or customer.
- [ ] Private data is blurred or replaced by the user's demo data, and the user said what may
      be shown.
- [ ] Six or seven steps (thirteen at the very most); one storyline sentence; the result is on
      screen before the logo.
- [ ] Every line of the voice says more than the screen shows.
- [ ] Zoomed regions: text at least 4 % of the frame's height, the region at least 55 % of its
      width, the screenshot still sharp at the largest zoom.
- [ ] One cursor, eased, never jumping; every click is answered by the screen; a touch dot on a
      phone.
- [ ] One callout at a time, on its word; one accent color.
- [ ] Frame 0 already shows the product or the problem; no logo or title card first.
- [ ] The checklist of the skill `motion-direction` passes; at most three full-frame hits.
- [ ] Step lengths come from the narration's files; captions match the voice.
- [ ] No fallback font (skill `typography`); exact size and length per format.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<product>_demo_<length>s_<w>x<h>.mp4`, the version without music `…_no-music.mp4`, the draft
`…_draft.mp4`, the poster frame `.png` under the same name, the plan `demo.md`; new versions
`-v2`, never over a file. Sizes and a website's hero version: skill `social-formats`.

## At the end

The storyline, the step table with each step's screen file and length, which screens were
screenshots, recordings or design frames, what was blurred, the files with their sizes and
lengths, and which screens or recordings would make the next demo better.

Parts adapted from video-shotcraft by Vincentwei1021 (Apache 2.0); the license is in NOTICE.md next
to this file.
