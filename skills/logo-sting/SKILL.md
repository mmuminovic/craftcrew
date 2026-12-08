---
name: logo-sting
description: For a logo sting, logo animation, intro or outro bumper of 2-5 seconds - the brand's own mark drawn on or built on piece by piece in EffectCraft, landing on a sound hit and then still, delivered as video, with an alpha channel and as Lottie for the web.
---

# Logo sting

Two to five seconds in which the brand's mark arrives, lands on a sound and rests. One idea, the
mark's own geometry, a clean last frame. It opens or closes a video, sits on a splash screen or
a website.

How it moves: skill `motion-direction`. Where it goes in a YouTube video: `youtube-package`.

## Material first

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **The logo as a vector file** (SVG, PDF, AI), from `brand.json` (skill `brand-kit`). With only
  a PNG the mark can move as a whole (scale, opacity, a wipe) but cannot be drawn on or built
  piece by piece: ask for the vector file, never redraw the logo by eye.
- **The brand's rules for its logo**: clear space, colors, what it never does (`brand.json` ›
  `rules`, and `motion.logo` when it has one).
- **The sound**, if the brand has a sound logo. Otherwise one is made (› Sound).

## One technique

Choose one for the mark, never all three:

| Technique | Fits | How it goes |
|---|---|---|
| **Draw-on** | line marks, monograms, signatures | each stroke draws itself from start to end; fills settle in after |
| **Build-on** | marks made of several pieces | the base or container first, then the accents, the name last, so the eye ends on it |
| **Wipe** | solid shapes, gradients | the finished mark is revealed from one side, or grows out of a simple shape |

- **The geometry is never distorted**: no skew, squash or stretch, no recoloring, no extra glow
  the brand does not have. Scale and opacity are safe.
- The clear space around the mark stays free of anything that moves.
- The idea comes from the mark as drawn (a line it contains, a corner, a ring), never from the
  first thing the brand's name suggests.
- An overshoot only for a playful brand, small, once.

## Timing

| Part | Length |
|---|---|
| the reveal | 0.8–2.5 s |
| the landing | on the sound's hit, to the frame |
| the rest | at least 1 s with nothing moving; the last frame is the logo exactly as the guide shows it |
| in all | 2–5 s (2–3 s inside a video, up to 5 s on its own) |

Inside a video the sting comes after the hook, never before it. A sting on a loop (a loader)
is a separate piece with a seamless cycle.

## Sound

Decide the sound before the picture is timed: find the frame of its loudest point and land the
mark there. A sting without the brand's own sound gets a short build and one hit, made in
SoundCraft (skill `music-for-video`, reference › Cue map: a riser that ends on the impact), at
about −14 LUFS, ending with the picture. No sound at all is fine for a splash screen or a web
page: say which version is which.

## Build in EffectCraft

Check every command and its parameters with `app_commands` for EffectCraft first (the names
below are examples; they change between versions), and run them with `app_execute`.

1. `comp.new` at 1920 × 1080 (and the other shapes asked for), 30 fps, the length from the
   table; `file.import` the logo. The pieces that move need to be shape layers: look for the
   command that turns a vector layer into shapes (`app_commands` with `"shape"`), or trace a
   simple mark with `shape.newPath` from the vector's own points and compare it with the
   imported logo laid over it.
2. **Draw-on**: a trim on each stroke (`layer.addShapeItem` with `kind: "trim"`), its end keyed
   from 0 to 100 %; strokes overlap by a third; the fills fade in over the last 4–6 frames.
   **Build-on**: each piece arrives with scale and opacity from its own center, the pieces
   offset with `layer.sequence`. **Wipe**: a matte over the finished mark (`layer.setTrackMatte`).
3. Arrivals land on a long tail (`keys.setEase`); the last key of the whole sting sits on the
   sound's hit; after it nothing changes.
4. `comp.addMarker` on the landing frame; the sound imported and moved so its hit is on that
   marker (`layer.timing`).
5. **Stills** with `comp.saveFrameAs`: the start, the middle of the reveal, the landing and the
   last frame. The last one, laid over the logo file, matches it exactly.
6. **Render**: `renderQueue.add` with `format: "h264"` for the video; with `format: "prores"`,
   `proresProfile: "4444"`, `channels: "rgba"` for a version to lay over footage; then
   `renderQueue.render` (the hub follows the render; if the answer says the queue still
   renders, wait with `app_wait` and `app: "effectcraft"` alone: the queue has no job id to
   pass, and it is followed as a whole). The last frame also as a PNG.
7. **Lottie for the web**: `file.exportLottie` with `path` (`.json` or `.lottie`). It carries
   shapes, trims and transforms; effects, pictures and some text do not survive. Keep the Lottie
   version to those, bring it back with `file.importLottie` and compare a frame of it with the
   same frame of the original; say what differs, or that this sting cannot be a Lottie.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `concept` | the technique and why, the timing, the sound, and three stills: start, middle, landed | the three stills and the plan | one technique; the landed still matches the logo file |
| `preview` | the sting at half size with its sound | the preview MP4 and the landing frame | the landing is on the hit; at least 1 s of rest |
| `finals` | the video, the version with alpha, the Lottie file when asked, the last frame as PNG, the project saved | the files | the checklist passes |

## Checklist

- [ ] The mark comes from the vector file; its geometry, colors and clear space are untouched.
- [ ] One technique; no move from the "looks generated" list of the skill `motion-direction`.
- [ ] 2–5 s in all; the reveal 0.8–2.5 s; at least 1 s of rest at the end.
- [ ] The landing frame is the frame of the sound's hit.
- [ ] The last frame equals the logo as the guide shows it, and is delivered as a PNG.
- [ ] The alpha version shows no ground; the Lottie file was brought back and compared.
- [ ] Each file names its size and length; versions with and without sound are told apart.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<brand>_sting_<length>s_<w>x<h>.mp4`, the alpha version `.mov`, `<brand>_sting.json` (or
`.lottie`), the last frame `<brand>_sting_end_<w>x<h>.png`, the project `<brand>_sting.ecproj`;
new versions `-v2`, never over a file.

## At the end

The technique and why it fits the mark, the timing (reveal, landing frame, rest), where the
sound came from, the files with their formats, and what the Lottie version leaves out.
