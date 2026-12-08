---
name: spec-ad
description: For a spec ad, brand film, launch spot, product reveal or a "one-take" commercial that should look like a big-brand TV spot - one continuous camera move through a 2.5D world in EffectCraft on a beat grid shared with SoundCraft's music, then 16:9, 9:16, 1:1 and 4:5 from the same scene.
---

# Spec ad (one-take commercial)

A spec ad is a short film where **one camera travels through a designed world**: the hook, the
problem, the product reveal, the proof and the end card are places in that world, and the camera
moves from one to the next instead of cutting. Every event sits on a beat of the music, and the
sound is placed to the frame. It looks expensive because nothing is approximate.

It fails in four ways: the camera flies through **empty space** between the places (a slideshow
with slide animations), it **stops dead** at each place, the world is **flat** (one layer per
frame, no depth), or the sound is **near** the picture instead of on it. Every rule below fights
one of these.

Hooks, captions, edit grammar and generated clips are in the skill `promo-video`; easing,
durations, reading time, text entrances and the tempo table of the beat grid in
`motion-direction`; sizes and safe zones in `social-formats`; fonts in `typography`; the end card
in `graphic-design`; music in `music-for-video`; a narrator in `voice-over`. This skill adds the
one-take method on top.

## The mindset

- **Places, not shots.** The spot is 4–7 stations; each is a place in the world with one idea
  and at most one line of copy. The camera's path between them means something.
- **One grid.** A tempo whose beat is a whole number of frames; every station, camera key, word,
  hit and music change is a beat on it, written down before anything is built.
- **The world never freezes.** Between its arrival and its departure the camera keeps drifting;
  it comes to rest once, on the last frame.
- **Depth in every frame**: something near, the station in the middle, something far.
- **Sound is the second camera.** A whoosh peaks where the camera is fastest, the impact lands on
  the reveal's beat, and a breath of silence comes before the biggest hit.

## Material first

What makes the spot far better (shared rules: skill `craftcrew-basics` › Material, references
and quick questions):

- **the product itself**: a cut-out photo (PNG with transparency), the logo file (SVG or PNG), or
  a 3D model of it (GLB, from the skill `product-3d`);
- the **brand's palette and fonts** (`brand.json`, skill `brand-kit`);
- the **facts that may be shown**: specs, numbers, a quote with permission — the proof list;
- a **spot the user likes** as a reference for pace and look (described, never copied).

Not in the material folders and this message may ask (see your instructions)? Ask for the product
cut-out and the logo as `files` questions with a one-line `why`; ask a `choice` question when the
tone really splits (calm and luxurious, or fast and loud). Without them: build the product from
shapes when it is geometric (a card, a box, a device in silhouette), take textures and backgrounds
from free sources with `fetch_file`, and say in the summary what material would make the next
version better. Never stand stock in for the user's product.

## Plan

Everything in this section goes into `spot.md` in the session's folder before any app work.

1. **Brief, one page.** The product in one sentence; the **proof list** (facts we can show, each
   with its source) and the claims we may not make; the audience and what they should believe
   after 15 seconds; one single-minded proposition (if it has an "and", it is two); three tone
   words and what to avoid; the brand system; lengths and formats; voice-over yes or no; the
   mandatories (legal line, CTA wording, URL). Mark every line that is your guess `ASSUMPTION`.
2. **Stations.** Write the spot as 4–7 stations: hook, tension, turn or reveal, proof, end card.
   One idea and 3–7 words of copy each (a 15 s spot carries about 20 words). Each station names
   its near, mid and far content. A station without depth is a slide; go back and add it. A
   shape from the brand's own mark can carry the path from station to station
   ([reference.md](reference.md) › The mark as the motif). The copy of every station, the end
   card and the voice-over is written and edited with the skill `copywriting`.
3. **The beat grid.** Pick a tempo that gives whole frames per beat (the table is in the skill
   `motion-direction` › Beat grid; 120 BPM is 15 frames at 30 fps). Give each station a length in
   beats; frames are **computed** (start frame = beats before it × frames per beat), never typed
   by eye. Check that
   the beats add up to the length exactly. With a voice-over, record it first and fit the grid
   to it (reference › With a voice-over: the voice first).
4. **The world.** Give each station a position, so the transits mean something: a sideways move
   for "meanwhile", a push into depth for "inside, deeper", a pull back for "the bigger picture".
   Station spacing and camera speeds: [reference.md](reference.md) › Camera grammar.
5. **Camera moves.** Per station an arrival and a departure key, a slow drift between them, a
   transit of 1.5–3 beats to the next. Name the transit content: what the camera passes (shapes,
   particles, fragments of the product, light streaks). No transit through empty space.
6. **The cue sheet.** One row per event: beat, frame, seconds (frame ÷ 30), the picture event,
   the sound. Whoosh rows get a `measured peak` column, filled in once the camera is keyed.
7. **Fonts.** One display face and one text face from the skill `typography`, checked in
   EffectCraft with `text.fonts {query}`. Tight tracking on the display face, normal on text.
8. **The hero frame.** Mark the one frame that is the poster and thumbnail.

A 15 s example, 120 BPM (15 f/beat), 30 beats = 450 frames = 15.0 s. The brand, Fennick, and
its Halo headphones are fictional; the features row shows facts from the brief's proof list, not
invented ones.

| # | Station | Beats | Frames | Place | Camera | On screen | Sound |
|---|---|---|---|---|---|---|---|
| 1 | hook | 6 | 0–89 | origin | moving on frame 0, slow push of 400 px | "Noise" on f0, "*everywhere.*" on f15; city shapes near and far | a hit on f0, a tick on f15, a pad |
| T1 | whip | 2 | 68–98 | 2,400 px to the right | whip, roll 1.5° and back | sound-wave strips streak past near the lens | whoosh, peak on the measured speed peak (about f83) |
| 2 | chaos | 6 | 90–179 | 2,400 px right | drift 150 px | floating notification shapes; "Every sound wants you." | pulse and hats join on f90; a pop per shape; riser f135 → f195 |
| T2 | push | 3 | 143–188 | 3,600 px deeper | push into depth | the shapes fly at the lens and fade before they reach it | whoosh 2 (measured, about f165); the bed drops out f188–f194 |
| 3 | reveal ★ | 8 | 180–299 | the deep place, dark | slow push 300 px, yaw 2° | the headphones land on f195, a glow behind them; "Then: *quiet.*" | impact and the full arrangement on f195; shimmer on the light sweep |
| 4 | features | 5 | 300–374 | the same place, closer | drift | three facts from the proof list, one per beat (f315, f330, f345) | a tick per fact |
| 5 | endcard | 5 | 375–449 | pull back 300 px | eases to rest on f449 | logo on f390, "fennick.example" on f405 | soft whoosh on the pull back, soft impact on f390, the last chord rings out by f449 |

The logo holds 2.0 s and the CTA 1.5 s. Other lengths (a 6 s bumper, a 30 s) get their own
station table; a 6 s is hook, reveal and end card, not the first 6 s of this one.

## Build

Check every command and its parameters with `app_commands` for the installed version first. The
rig step by step, with parameters, is in [reference.md](reference.md) › The EffectCraft rig.

1. **The master, 16:9.** `file.newProject`, then `comp.new` at 1920×1080, 30 fps, the exact
   duration, `shutterAngle` 180, `renderer: classic3D` (a 3D model from `layer.newModel` switches
   it to Advanced 3D). A comp marker per station and per cue (`comp.addMarker {time, comment}`).
   Save the project (`file.saveAs {path}`) now and after every step.
2. **Background** as a 2D layer at the bottom of the stack with motion blur off: it does not move
   with the camera and never blurs.
3. **The world.** Every station's layers as 3D layers (`layer.setSwitch {switch: threeD}`) at
   their depths, the copy on the station plane, near and far layers around it. Glows and contact
   shadows on their own flat layers just behind the product.
4. **The camera.** A two-node camera with depth of field, its focus linked to its point of
   interest, which sits on each station's plane. Arrival and departure keys, linear path between
   keys, explicit ease speeds, a stop only on the last frame.
5. **Measure.** Sample the camera's position frame by frame over every transit: the speed peak
   goes into the cue sheet, and no frame between the first and last has speed zero.
6. **Stills.** `comp.saveFrameAs {path, time, scale: 0.5, transparent: false}` at every arrival,
   departure and transit peak; look at them side by side before you go on.
7. **Sound** in SoundCraft (skill `music-for-video` for the music): the same tempo, a marker per
   station and cue at the same seconds, sound effects on their own tracks placed on the cue
   sheet, whooshes by their peak. Sync rules: [reference.md](reference.md) › Sound sync.
8. **Voice-over** only when the user asked for one: `narrate` line by line with the skill
   `voice-over`, recorded before the music, one line per station at most, never over the biggest
   hit. Captions for it as in `promo-video`.
9. **Preview**: half resolution (`resolution: "half"` on `renderQueue.add`), motion blur off,
   draft 3D, with the rough mix.
10. **Formats.** After the preview is approved, duplicate the master per format and lay out each
    one for itself: [reference.md](reference.md) › Per-format layout.
11. **Finals**: full resolution, best quality, motion blur on, draft 3D off, the final mix.

## Review in four passes

The maker cannot see their own work fresh. Before the user sees the preview or the finals, review
it in four separate passes, each looking only at the frames (two per second, every format), the
brief and its own list — not at your notes about what you meant:

| Pass | Looks at | Fails on |
|---|---|---|
| Design | hierarchy, alignment, near, mid and far depth in every frame, the brand's exact colors, at most two font families | clutter, an off-palette color, a flat frame |
| Readability | every line readable at phone size for its reading time (`motion-direction`: words ÷ 3 + 0.5 s), contrast, safe zones per format | text under the platform's buttons, text too small in 9:16 |
| Pacing and motion | the hook in under 1.5 s, the product by 3 s, no dead stop, whips that streak without stepped copies, hits on beats, the end card at least 2 s, nothing from the "looks generated" list of `motion-direction` | a slideshow feel, a static hold, stepped motion blur |
| Brand and claims | the supplied logo file, the name spelled right, CTA and URL exact, every claim in the proof list | an invented claim, a redrawn logo, a wrong URL |

Write the findings to `review.md` as frame → issue → fix, fix them, render what changed, and only
then hand it over. For a deeper audit use the skill `creative-review`.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | `spot.md`: the brief, the proof list, the stations on the beat grid, the camera moves, the cue sheet, the fonts; no work in the apps | the station table and the cue sheet | the beats add up to the length; every station has one idea, near, mid and far content; every claim is in the proof list |
| `world` | the 16:9 master: the world at its depths, the camera keyed, depth of field on, the speed peaks measured | a contact sheet of every arrival, departure and transit peak | every frame has depth; the copy is sharp; no transit through empty space |
| `voice` | the voice-over clips (skill `voice-over`), only when the user asked for one | the clips' lengths against the stations, and one line listened to | every line recorded and inside its station |
| `preview` | the 16:9 at half resolution, motion blur off, draft 3D, with the rough music and sound effects; the cue sheet with measured offsets | the half-resolution MP4 with sound, and the cue sheet | no dead stop; every whoosh within 2 frames of its speed peak; the length is exact |
| `formats` | the 9:16, 1:1 and 4:5 comps laid out from the approved master; the four review passes done and fixed | a contact sheet per format, one still per station | safe zones and phone-size reading pass in every format; nothing open in `review.md` |
| `finals` | every format at full size with motion blur, the final mix at about −14 LUFS, a poster frame per format, the projects saved | the poster frames, one frame per format at a transit peak, the loudness report | the whole checklist passes; names as in Deliver |

## Check before you deliver

- [ ] Every station has near, mid and far content; no transit passes through empty space.
- [ ] The camera never stops before the last frame; it never drifts backwards before a whip.
- [ ] The copy is on its station plane, sharp, inside the safe zone in all four formats.
- [ ] Depth of field: the station plane crisp, far layers soft; nothing important out of focus.
- [ ] Motion blur streaks the whips (a smooth streak, not separate copies); the drifts stay sharp;
      the background and the grain never blur.
- [ ] No plane bursts across the lens: near layers fade out before the camera reaches them.
- [ ] Every whoosh peaks within 2 frames (0.067 s) of its measured camera speed peak; every hit
      lands on its beat; the riser ends on the impact frame.
- [ ] A breath of silence or a drop before the hero reveal.
- [ ] End card: the supplied logo at least 2 s, the CTA readable at phone size.
- [ ] Every on-screen claim is in the proof list; name, CTA and URL exact.
- [ ] No fallback font (`file.findMissing {what: "fonts"}` is empty; frames with text, zoomed in,
      show the planned letter shapes; skill `typography`).
- [ ] About −14 LUFS integrated, true peak at most −1 dBTP; the music ends on the last frame, no
      hard stop and no fade running past it.
- [ ] Exact length and size per format; MP4 H.264, 30 fps, AAC audio.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Deliver

- `<campaign>_spec-ad_<length>s_<w>x<h>.mp4`, e.g. `halo-launch_spec-ad_15s_1080x1920.mp4`; the
  preview `…_preview_960x540.mp4`; new versions `-v2`, never over an older file.
- A poster frame per format from the hero frame, PNG with the same name.
- The mix `<campaign>_spec-ad_mix_<length>s_<bpm>bpm.wav` and its stems; the EffectCraft project
  and the SoundCraft session (`.scraft`) saved in the session's folder; `spot.md` and `review.md`.

## At the end

A table: format, length, size, file, poster. Then the tempo and frames per beat, the stations with
their frames, the measured speed peak and whoosh offset of every transit, the loudness of the mix,
the fonts per role (and any fallback, in which app). Which material came from the user and which
from the web (source and license), and what would make the next version better (the real product
cut-out, a 3D model, the brand's own sound). Then 3–5 sentences for the client: why this path
through the world tells the story, and one alternative (another order of stations, another reveal).

Parts adapted from marketing-videos by Sub Level and product-launch-video by Every Media, Inc. (MIT; the licenses are in NOTICE.md next to this file).
