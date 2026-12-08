---
name: Live stream overlay pack
category: Overlays & titles
description: The graphics of a live stream as one system: starting-soon, break and ending screens, a frame for the camera, a name strap and a short transition, designed in FigCraft and animated in EffectCraft from the brand, delivered as loops and clips with an alpha channel and as stills, with a map of what goes on which layer. The look is approved on one board first.
skills: lower-thirds, logo-sting, graphic-design, brand-kit, motion-direction
plan_first: true
---
Build the stream overlay pack of `{{BRAND}}` for `{{STREAM_TOPIC}}`: full screens, a camera frame, a name strap and a transition, as one system; the stills in FigCraft, the motion in EffectCraft. Use graphic-design for the layouts, brand-kit for the brand's values, lower-thirds for the strap and the alpha renders, logo-sting for the transition and motion-direction for the loops.

## Inputs

- `{{BRAND}}` — the channel or brand (required).
- `{{STREAM_TOPIC}}` — what the streams are about, for the tone of the screens (required).
- `{{HOST_NAME}}`, `{{HOST_ROLE}}` — for the name strap (required; a guest strap takes its text later).
- `{{SCREEN_TEXT}}` — the words of the starting, break and ending screens, exactly as written (optional; default: proposed and marked ASSUMPTION).
- `{{LAYOUT}}` — what shares the frame: the camera alone, the camera with a shared screen, two cameras (default: the camera with a shared screen).
- `{{PLATFORM}}` — the size and frame rate (default: 1920 × 1080 at 30 fps).
- `{{LANGUAGE}}` — of the text (required).
- `{{HEADLINE_FONT}}`, `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the brand's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (logo as a vector file, fonts, colors, `brand.json`), `sound/` (the brand's sound logo, optional).

## Deliverables

1. `pack.md` — the system and a table of every piece: what it is, its size, its length, whether it loops, its file, the layer it sits on.
2. `{{SLUG}}_starting_1920x1080.mp4`, `{{SLUG}}_break_1920x1080.mp4` and `{{SLUG}}_ending_1920x1080.mp4` — loops of 10–20 s with a seamless seam.
3. `{{SLUG}}_frame_<layout>_1920x1080.png` — the camera and screen frame with transparent windows, with each window's position and size in pixels.
4. `{{SLUG}}_lower-third_<name>_1920x1080.webm` with alpha, and `{{SLUG}}_transition_1920x1080.webm` with alpha, 0.8–1.2 s.
5. The FigCraft file, the EffectCraft project, `review.md`, and `handoff.md` with the layer order for the stream tool.

## Phases

1. **System** — `pack.md` and one board with every piece as a still; nothing moving; review: the look and the screens' words.
2. **Stills** — the screens and the frame at full size, with a test picture in each window; review: the stills.
3. **Motion** — the loops, the strap and the transition as half-size previews, each loop played twice in a row; review: the previews.
4. **Finals** — every file, `review.md` and `handoff.md`; review: the finished pack.

## Craft rules

- One system: the same fonts, accent, corner and motion character in every piece.
- The frame serves what is inside it: thin, quiet, never covering the corners of the camera or the shared screen; each window keeps its source's shape (16:9 stays 16:9).
- A loop is slow, has no visible seam and nothing that flashes; a viewer may look at it for minutes.
- The screens' text is large enough to read in a small player; no clock, countdown or schedule unless the user gives one, and never a fixed date.
- The strap is still while it is read and empty on its first and last frame; the transition covers the whole frame at its middle frame, so the cut hides under it.
- No platform's interface, alert, emote or logo is copied.

## Checks

- Each loop's last frame and first frame exported and compared: no jump; the loop's length written.
- Each window of the frame measured: its shape equals its source's, its position and size are in `pack.md`.
- The transition's middle frame: fully opaque over the whole frame; its first and last frame fully transparent.
- The strap: first and last frame transparent, inside title-safe, readable over a dark and a bright picture.
- Every screen at 640 px wide: its words still read.
- Every file's size, frame rate and length equal to its row in `pack.md`; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
