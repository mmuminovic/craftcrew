---
name: On-screen reminders with alpha (follow, link below, next video)
category: Overlays & titles
description: A small set of reusable reminders to lay over any video: an ask to follow or subscribe with the channel's own handle, a pointer to the link in the description, a next-video pointer and a corner mark, each a short clip with an alpha channel built in EffectCraft from the brand, with no platform's logo or button copied.
skills: lower-thirds, motion-direction, typography, brand-kit
plan_first: false
---
Make the on-screen reminders of `{{BRAND}}`: short clips with an alpha channel that an editor lays over a video, built in EffectCraft as one family. Use the lower-thirds skill for everything a graphic over footage needs (its own backing, title-safe, empty edge frames, the alpha render), motion-direction for the movement, typography for the type and brand-kit for the brand's values.

## Inputs

- `{{BRAND}}` — the channel or brand (required).
- `{{HANDLE}}` — the channel's handle or name as it is written (required).
- `{{REMINDERS}}` — which to make and each one's words (default: follow, the link in the description, the next video, and a corner mark; the words are proposed and marked ASSUMPTION).
- `{{PLATFORM}}` — the size and frame rate (default: 1920 × 1080 and 1080 × 1920 at 30 fps).
- `{{LANGUAGE}}` — of the text (required).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{HEADLINE_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the brand's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (logo as a vector file, fonts, colors, `brand.json`).

## Deliverables

1. `reminders.md` — each reminder: its words, its place in the frame, its length, when in a video it is meant to appear.
2. `{{SLUG}}_reminder_<what>_<width>x<height>.mov` per reminder and size, ProRes 4444 with alpha (WebM with alpha when a stream tool is named).
3. `{{SLUG}}_corner-mark_<width>x<height>.png` with a transparent ground.
4. A hold still of each over a dark and a bright picture, the saved EffectCraft project, `review.md`.
5. `handoff.md` — how to lay the clips over a video and where each belongs (never over the first seconds, never over captions).

## Work plan

1. Write `reminders.md`: at most five words per reminder plus the handle; a place for each that keeps it off faces, captions and the platform's own buttons.
2. Design the family as stills, with the longest wording.
3. Animate each: in (0.3–0.6 s), a still hold of 3–4 s, out (0.2–0.4 s); the pointer reminders point with their shape, not with a bouncing arrow.
4. Export the first, middle and last frame of each; render with alpha for each size, laid out again for the vertical frame.
5. Review against **Checks**, write `review.md` and `handoff.md`.

## Craft rules

- The design is the brand's own: no platform's logo, button, bell or color is copied or imitated.
- One ask per reminder, at most five words and the handle.
- Small and quiet: a reminder covers a few percent of the frame and never the middle of it.
- Still while it is read; one motion in, one out; empty on the first and last frame.
- In the vertical frame everything sits inside the band the platforms leave free; the corner mark sits where no platform puts a button.
- The handle is written exactly as given.

## Checks

- Every reminder's words and the handle read against the brief, letter for letter.
- The first and last frame of every clip: completely transparent.
- Each reminder's bounds in pixels against the safe area of its format (written in `review.md`).
- The hold still over a dark and a bright picture: every word reads.
- The hold of each is at least its reading time (words ÷ 3 + 0.5 s) and at least 3 s.
- Each file's size, frame rate and length measured; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
