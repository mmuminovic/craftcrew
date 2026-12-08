---
name: End-screen plate (20 s)
category: YouTube
description: The plate behind a video's end screen: 20 seconds at 1920 × 1080 with the channel's name and one ask on the left, and quiet, empty space where YouTube Studio places the next video and the subscribe button, as a still and as a slowly moving clip, with a guide that shows where each element goes.
skills: youtube-package, graphic-design, motion-direction, typography
plan_first: false
---
Make the end-screen plate for the channel `{{BRAND}}`: the last `{{PLATE_LENGTH}}` of a video, at 1920 × 1080, designed in FigCraft and set in slow motion in EffectCraft. The elements themselves (a video, a playlist, subscribe, a link) are placed in YouTube Studio, not in the file: the plate leaves their space empty. Use the youtube-package skill for the rules, graphic-design and typography for the layout, motion-direction for the movement.

## Inputs

- `{{BRAND}}` — the channel's name (required).
- `{{CTA}}` — the one ask, written or spoken (optional; default: watch the next video, named by what it gives).
- `{{ELEMENTS}}` — which elements will be placed (default: one video and subscribe).
- `{{PLATE_LENGTH}}` — 5 to 20 seconds (default: 20 s).
- `{{LANGUAGE}}` — of the text (default: the channel's language).
- `{{HEADLINE_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the channel's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (logo, fonts, colors), `background/` (a still or a clip from the channel's own videos for the ground, optional).

## Deliverables

1. `{{SLUG}}_end-plate_1920x1080.png` — the still plate, without the guide.
2. `{{SLUG}}_end-plate_guide_1920x1080.png` — the same with each element's box drawn and named.
3. `{{SLUG}}_end-plate_<length>s_1920x1080.mp4` — the moving plate, silent; the FigCraft file and the EffectCraft project.
4. `handoff.md` — which element goes in which box in YouTube Studio, the size of each box in pixels, and that the plate belongs under the last `{{PLATE_LENGTH}}` of the video.
5. `review.md` — the checks below with their results.

## Work plan

1. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. Lay out the plate in FigCraft on a guide layer first: a 16:9 box about a third of the frame wide for each video or playlist, a circle of about 300 px for subscribe, all inside the frame with a margin of at least 5 %.
3. Design around the guide: the channel's name and the one ask on the left third; the ground quiet everywhere an element will sit.
4. Export the plate without the guide and with it.
5. In EffectCraft, set the still in motion: only the ground moves, slowly, for the whole length; the text arrives once in the first second and then holds.
6. Render, review against **Checks**, write `handoff.md` and `review.md`.

## Craft rules

- One ask. The next video is named by what it gives the viewer, not by "watch more".
- Nothing of the video's own content (a face, captions, a logo) sits under an element's box.
- At most four elements; the boxes do not touch each other or the frame's edge.
- The ground has no detail and no strong contrast inside the boxes: the elements must read on top of it.
- The motion is slow and continuous; nothing flashes, nothing loops with a visible jump.

## Checks

- The guide and the plate laid over each other: every box covers only quiet ground, no text and no logo.
- Each box measured: its size and position in pixels written in `handoff.md`; every box at least 5 % in from the edges.
- The clip's length equals `{{PLATE_LENGTH}}` to the frame; the first and the last frame exported: the text is on both.
- The plate at 320 px wide: the channel's name and the ask still read.
- The missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
