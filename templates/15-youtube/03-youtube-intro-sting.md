---
name: Channel intro sting (2–4 s, after the hook)
category: YouTube
description: A short sting for a channel, placed after a video's hook and never before it: the channel's own mark drawn on or built on in EffectCraft, landing on one sound hit and resting, as video, with an alpha channel to lay over footage, and with its sound made in SoundCraft when the channel has none.
skills: logo-sting, youtube-package, music-for-video, motion-direction
plan_first: false
---
Make the intro sting of the channel `{{BRAND}}`: `{{STING_LENGTH}}` in which the channel's mark arrives, lands on a sound and rests, built in EffectCraft from the vector logo. Use the logo-sting skill for the technique, the timing and the exports, music-for-video for the sound, motion-direction for how it moves, and youtube-package for where it goes in a video.

## Inputs

- `{{BRAND}}` — the channel's name (required).
- `{{STING_LENGTH}}` — 2 to 4 seconds (default: 3 s).
- `{{TONE}}` — three words for how it should feel (optional; default: from the brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand.json` (default: the logo's own colors).
- `{{SLUG}}` — the short name every file starts with (default: from the channel's name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `brand/` — the logo as a vector file (required: SVG, PDF or AI), `brand.json`, the rules for the logo.
  - `sound/` — the channel's own sound logo (optional).

## Deliverables

1. `sting.md` — the technique chosen and why it fits this mark, the timing (reveal, landing frame, rest), the sound and where it came from.
2. `{{SLUG}}_sting_<length>s_1920x1080.mp4` with sound, and `{{SLUG}}_sting_<length>s_1920x1080.mov` with an alpha channel.
3. `{{SLUG}}_sting_end_1920x1080.png` — the last frame; the sound alone as WAV; the saved EffectCraft project.
4. `review.md` — the checks below with their results; `handoff.md` — where the sting goes in a video (after the hook) and how to lay the alpha version over footage.

## Work plan

1. Read the logo and the brand's rules. With only a pixel logo, stop and ask for the vector file: the mark is never redrawn by eye.
2. Write `sting.md`: one technique (draw-on, build-on or wipe), the idea taken from the mark's own geometry, the timing.
3. The sound first: the channel's own, or a short build and one hit made in SoundCraft. Find the frame of its loudest point.
4. Build in EffectCraft: the mark's pieces as shape layers, the reveal, the landing on the sound's frame, at least 1 s of rest.
5. Export stills of the start, the middle of the reveal, the landing and the last frame; lay the last one over the logo file and compare.
6. Render the video, the alpha version and the last frame; review against **Checks**; write `review.md` and `handoff.md`.

## Craft rules

- One technique for the whole sting. The mark's geometry, colors and clear space are never changed.
- The reveal takes 0.8–2.5 s; the mark lands on the sound's hit, to the frame; then nothing moves.
- The last frame is the logo exactly as the brand shows it.
- No spoken channel greeting and no text beyond the mark and the channel's name.
- A sting is optional by nature: it must be short enough that a viewer who came for the video stays.

## Checks

- The total length equals `{{STING_LENGTH}}` to the frame; the rest after the landing is at least 1 s.
- The landing frame equals the frame of the sound's loudest point (both written in `review.md`).
- The last frame over the logo file: no difference in shape or color.
- The alpha version placed over a bright and a dark still: no ground, no dark fringe.
- The sound measured: about −14 LUFS, true peak at most −1 dBTP, ending with the picture.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
