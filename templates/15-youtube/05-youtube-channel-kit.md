---
name: Channel kit (banner, picture, watermark, name strap, sting, end screen)
category: YouTube
description: The fixed pieces a channel uses on every video, designed as one system from the brand: the channel banner with its safe middle, the profile picture, the video watermark, a name strap with an alpha channel, a short intro sting and an end-screen plate. The look is approved on a board before the pieces are built.
skills: youtube-package, brand-kit, graphic-design, lower-thirds, logo-sting, social-formats
plan_first: true
---
Build the channel kit of `{{BRAND}}` as one system: the still pieces in FigCraft (and PhotoCraft for any photo), the moving pieces in EffectCraft. Use brand-kit for the brand's values, social-formats for the sizes and safe areas, graphic-design for the layouts, lower-thirds and logo-sting for the moving pieces, and youtube-package for the end screen and where the sting goes.

## Inputs

- `{{BRAND}}` — the channel's name as it is written (required).
- `{{KEY_MESSAGE}}` — what the channel gives its viewers, in one line, for the banner (optional; MISSING when not given: the banner then carries the name alone).
- `{{SCHEDULE}}` — when new videos come, if the banner should say it (optional; only as the user states it).
- `{{HOST_NAME}}`, `{{HOST_ROLE}}` — the name and role for the name strap (optional; default: the channel's name alone).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{HEADLINE_FONT}}`, `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the channel's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (the logo as a vector file, fonts, colors, `brand.json`), `host/` (a real photo of the host who agreed to be shown, optional), `sound/` (the channel's sound logo, optional).

## Deliverables

1. `kit.md` — the system: colors, fonts, the logo's use, the motion character, and a table of every piece with its size and file.
2. `{{SLUG}}_banner_2560x1440.png`, with everything important inside the middle 1546 × 423.
3. `{{SLUG}}_picture_800x800.png` (it is shown as a circle) and `{{SLUG}}_watermark_150x150.png` with a transparent ground.
4. `{{SLUG}}_lower-third_<name>_1920x1080.mov` with an alpha channel.
5. `{{SLUG}}_sting_<length>s_1920x1080.mp4` and `.mov` with alpha; `{{SLUG}}_end-plate_1920x1080.png` with its guide.
6. The FigCraft file, the EffectCraft project, `review.md`, and `handoff.md` saying where each file is set in YouTube Studio.

## Phases

1. **System** — `kit.md` and one board in FigCraft with the banner, the picture, the watermark, a still of the name strap and the end-screen plate side by side; nothing moving; review: the look as a whole and the banner's line.
2. **Stills** — the banner, the picture, the watermark and the end-screen plate at their final sizes, with the banner shown as a television, a desktop and a phone crop it; review: the stills and the crops.
3. **Motion** — the name strap and the sting as half-size previews with their first, middle and last frames; review: the previews.
4. **Finals** — every file at full size, `review.md` and `handoff.md`; review: the finished kit.

## Craft rules

- One system: the same two fonts, the same accent, the same corner and the same motion character in every piece.
- The banner is seen whole only on a television: the name and the line live in the middle 1546 × 423, and the rest is ground that may be cropped away.
- The profile picture is shown at the size of a fingernail and as a circle: the mark alone, or the host's face from chin to hairline; no small text.
- The watermark is one shape in one color on a transparent ground; it sits over every video's corner.
- The name strap is still while it is read and empty on its first and last frame; the sting lands on its sound's hit and comes after a video's hook, never before it.
- A schedule, a subscriber count or a claim only as the user states it; nothing is promised for the channel.

## Checks

- The banner cropped to 1546 × 423 (phone), 2560 × 423 (desktop) and whole (television): the name and the line are complete in all three.
- The picture exported at 98 × 98 px inside a circle, and the watermark at 150 × 150 px over a bright and a dark frame: both still read.
- The name strap: the first and last frame empty, every pixel at least 5 % in from the edges, laid over a bright and a dark still with no ground showing.
- The sting: its length to the frame, the landing frame equal to the sound's loudest frame, the last frame equal to the logo file.
- The end-screen plate with its guide: every box over quiet ground.
- Every file's size in pixels equals its row in `kit.md`; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
