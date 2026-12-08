---
name: Logo sting (3 s, with alpha and as Lottie)
category: Overlays & titles
description: A brand's mark brought to life in a few seconds for the start or end of any video, a splash screen or a website: drawn on or built on piece by piece in EffectCraft from the vector logo, landing on a sound hit and resting, delivered as video, with an alpha channel, as a Lottie file for the web and as a still last frame.
skills: logo-sting, music-for-video, motion-direction, brand-kit
plan_first: false
---
Animate the logo of `{{BRAND}}` as a sting of `{{STING_LENGTH}}`, in EffectCraft from the vector file, with its sound made in SoundCraft when the brand has none. Use the logo-sting skill for the technique, the timing and the exports, music-for-video for the sound, motion-direction for the movement and brand-kit for the logo's rules.

## Inputs

- `{{BRAND}}` — whose logo it is (required).
- `{{STING_LENGTH}}` — 2 to 5 seconds (default: 3 s).
- `{{USE}}` — where it runs: inside videos, on a splash screen, on a website (default: inside videos; a website adds the Lottie file).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{PLATFORM}}` — the sizes (default: 1920 × 1080; 1080 × 1920 and 1080 × 1080 when asked).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — the ground and the logo's colors (default: as the brand guide shows the logo).
- `{{SLUG}}` — the short name every file starts with (default: from the brand's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (the logo as a vector file, required; `brand.json`; the logo's rules: clear space, colors, what it never does), `sound/` (the brand's sound logo, optional).

## Deliverables

1. `sting.md` — the technique and why it fits the mark, the timing, the sound's source.
2. `{{SLUG}}_sting_<length>s_<width>x<height>.mp4` with sound, and `.mov` with an alpha channel, per size.
3. `{{SLUG}}_sting.json` — the Lottie file, when `{{USE}}` includes a website or an app.
4. `{{SLUG}}_sting_end_<width>x<height>.png` — the last frame; the sound as WAV; the saved EffectCraft project.
5. `review.md` — the checks below, and what the Lottie version leaves out.

## Work plan

1. Read the logo and its rules. With only a pixel logo, stop and ask for the vector file.
2. Write `sting.md`: one technique (draw-on for a line mark, build-on for a mark of several pieces, a wipe for a solid shape), the idea taken from the mark's own geometry.
3. The sound first: the brand's own, or a short build and one hit; find the frame of its loudest point.
4. Build in EffectCraft; land the mark on that frame; rest for at least 1 s.
5. Export stills of the start, the middle, the landing and the last frame; compare the last with the logo file.
6. Render the video and the alpha version; export the Lottie file when asked, bring it back in and compare a frame with the original.
7. Review against **Checks**, write `review.md`.

## Craft rules

- One technique. The geometry is never skewed, squashed or recolored; the clear space stays free of anything that moves.
- The reveal takes 0.8–2.5 s; the landing is on the sound's hit, to the frame; then nothing changes.
- The last frame is the logo exactly as the brand guide shows it.
- The Lottie version keeps to shapes, trims and transforms; what does not survive the export is left out of that version and named.
- An overshoot only for a playful brand, small, once.

## Checks

- The length equals `{{STING_LENGTH}}` to the frame; the rest after the landing is at least 1 s.
- The landing frame equals the frame of the sound's loudest point (both written down).
- The last frame laid over the logo file: no difference in shape, proportion or color.
- The alpha version over a bright and a dark still: no ground and no fringe.
- The Lottie file imported again: the same frame of both compared, the differences listed.
- The sound measured: about −14 LUFS, true peak at most −1 dBTP, ending with the picture.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
