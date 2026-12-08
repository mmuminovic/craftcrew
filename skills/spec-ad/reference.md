# Spec ad: reference

Commands are from EffectCraft 0.24 and SoundCraft 0.20; check each with `app_commands` for the
installed version before you use it. Property paths: read them with `layer.tree {layer}` (nodes
come with their `path`), e.g. `transform/position`, `transform/poi`, `transform/opacity`,
`cameraOptions/focusDistance`.

## Station design

- 4–7 stations: hook, tension, turn or reveal, proof, end card. One idea, one line of copy.
- Each station has three depths: **near** (300–800 px in front of the station plane: particles,
  fragments, out-of-focus shapes), **mid** (the station plane: the copy and the product), **far**
  (1,000–3,000 px behind it: a skyline, big soft shapes, light).
- A layer twice as far from the camera shows at half the size: scale a far layer by (its distance
  to the camera ÷ the plane's distance) to keep its intended size on screen.
- Transit content fills every path between stations, so the camera always passes something;
  scatter it unevenly (clusters and gaps), not on a grid.
- Copy budget: 3–7 words per station; one accent word in the brand's accent color or weight
  (`layer.setText {range, fill}`).

## The mark as the motif

One simple shape that is already in the brand's mark (a line, a curve, a dot, a corner, a ring)
can do every job in the spot, so the film reads as the brand before the logo shows.

- Write one sentence into `spot.md`: "<the shape> does every job: <its job at station 1>, <at
  station 2>…, and comes back as the logo on the last hit." When the sentence cannot be written,
  the mark has no usable motif: do not force one.
- One job per station, taken from the customer's own path (looking, finding, choosing, getting,
  enjoying): it underlines the search, becomes the route, draws the chart's line, rings the
  product.
- It is what the camera follows through every transit, so no transit is empty.
- Its color is the film's one accent; nothing else uses it.
- On the last station it returns to its place in the logo: the logo is assembled by the story,
  not faded in.
- Never the first thing the brand's name suggests (stars for a star name, a rocket for a
  launch): the motif comes from the mark as drawn, or from the product's own shape.

## Camera grammar

- **Meaning of a move:** sideways = "meanwhile, elsewhere"; into depth = "inside, deeper";
  pull back = "the bigger picture, the brand".
- **Spacing** at 1080p: 2,400–3,200 px between stations sideways, 3,000–4,500 px in depth.
- **Speeds** (px per frame): drift 1–2 (60–200 px over a whole station), glide 30–60, whip
  90–160. A transit lasts 1.5–3 beats.
- **Two keys per station**: arrival (after the transit) and departure (before the next). Between
  them the camera drifts; the world never freezes. Speed zero only on the last frame or on a
  stop you planned as a dramatic beat.
- **Roll or yaw of 1–3°** during a fast transit makes it physical; back to 0 on arrival.
- **Focus** sits on the station plane; a rack focus (focus moving to another layer) is a planned
  event with its own cue.
- **No overshoot.** The camera's position along its travel never goes backwards, not even a few
  pixels before a whip. Curving or "auto" key shapes do this; keep the path linear between keys.

## The EffectCraft rig, step by step

1. `file.newProject`, then `file.saveAs {path}` in the session's folder.
2. `comp.new {name: "<campaign>_16x9", width: 1920, height: 1080, frameRate: 30, duration,
   shutterAngle: 180, shutterPhase: -90, motionBlurSamples: 16, adaptiveSampleLimit: 128,
   renderer: "classic3D"}`. A 3D model (`layer.newModel {path}` with a `.glb`) switches the comp to
   Advanced 3D.
3. Markers: `comp.addMarker {time, comment}` for every station start and every cue, time =
   frame ÷ 30. `markers.list` shows them back.
4. Background: `layer.newSolid` or `layer.newShape` at the bottom, `threeD` off, `motionBlur`
   off; a gradient from `effect.list {filter: "gradient"}` and `effect.apply`.
5. World layers: `file.import {paths, addToComp: true}`, `layer.newText {text, font, style,
   size, fill, tracking}`, `layer.newShape`. Then `layer.setSwitch {layers, switch: "threeD",
   value: true}` and `{switch: "motionBlur", value: true}`, and the place with `prop.set {layer,
   path: "transform/position", value: [x, y, z]}`.
6. Camera: `layer.newCamera {name: "CAM", type: "twoNode", preset: "35mm" or "50mm", dof: true}`
   (a wider lens gives stronger parallax), then `camera.linkFocusToPoi {camera: "CAM"}`. Read its
   `transform/position` and `cameraOptions/zoom` with `prop.get` first: they tell you which way z
   points and how far from the camera a layer shows at 100 % (put the copy there). Tune the
   blur with `layer.cameraSettings {aperture, blurLevel}` on a still: far layers soft, the station
   plane crisp; too much reads as a miniature.
7. Keys: at every arrival and departure, `prop.addKey {layer: "CAM", path: "transform/position",
   time, timeBase: "comp", value}` and the same for `transform/poi` at the same time. The point of
   interest sits on the station's plane, so the linked focus follows it.
8. Shape of the move: select the camera's keys (`keys.select {keys: [{layer, prop, time}]}`), then
   `keys.interpolation {spatial: "linear"}`. Set each key's ease with `keys.setEase {layer, path,
   time, side, speed, influence}`: on a departure the out side at the drift speed with a high
   influence (60–80 %) so it accelerates into the whip; on an arrival the in side the same, so it
   decelerates into the drift. Only the last key gets speed 0.
9. Roll on a whip: key the camera's z rotation (its path from `layer.tree`) from 0 to 1–3° and
   back to 0 on arrival.
10. Measure every transit: `prop.get {layer: "CAM", path: "transform/position", time}` on every
    frame from departure to arrival. The distance between two frames is the speed in px per
    frame. Write the fastest frame into the cue sheet; check that the speed is never 0 and that
    the travel never reverses. Fix with `keys.setEase` and measure again.
11. Near layers the camera flies through: key `transform/opacity` from 100 to 0 over the 6–10
    frames before the camera reaches them, so they never burst across the lens.
12. Product: a cut-out PNG on a 3D layer, its contact shadow and glow on their own flat layers
    10–50 px behind it (`layer.setBlendMode` for the glow); a geometric product from shape layers
    stacked a few px apart for thickness; or the GLB from `product-3d` with `layer.newModel` and
    a light (`layer.newLight`).
13. Copy reveals: `layer.addTextAnimator {layer, properties: ["position", "opacity", "blur"]}` with
    its selector keyed word by word, or `layer.applyTextPreset {preset: "blurIn"}` retimed so each
    word starts on its cue.
14. Finish: grain and a vignette on adjustment layers at the top (`layer.newAdjustment`, effects
    from `effect.list`), `threeD` off, `motionBlur` off.
15. Preview: `comp.setSwitch {switch: "draft3d", value: true}` and `{switch: "motionBlur", value:
    false}`, then `renderQueue.add {comp, format: "h264", output, resolution: "half", quality:
    "draft", audio: "on"}` and `renderQueue.render {}` (CraftCrew follows the render: the answer
    comes when the queue is done).
    "draft", audio: "on"}` and `renderQueue.render` (the hub follows the render and answers when
    the file is there).
16. Finals: draft 3D off, motion blur on, `renderQueue.add` with `resolution: "full"`, `quality:
    "best"`. Check a frame at the fastest whip: a stepped trail of copies means too few samples;
    raise `motionBlurSamples` with `comp.settings` and render that frame again.

## Sound sync

- SoundCraft: `session.new`, `event.tempo {bpm}` at the spot's tempo, a marker per station and
  cue (`markers.add {name, at: {"seconds": x}}`) at the same seconds as the comp's markers.
  `file.import_video {path}` puts the preview under the sound.
- Music (skill `music-for-video`): its arrangement changes on station starts; the fullest part on
  the reveal; back to a single part on the logo; the last chord rings out and ends on the last
  frame.
- **Whoosh:** its peak sits on the measured speed peak, within 2 frames (0.067 s). You know the
  peak of a whoosh you shaped (the top of its volume or filter sweep); for a downloaded one, find
  it on the waveform. Mark it with `clip.identify_sync_point {clip, at}`, place the clip with
  `edit.move_clips {clips, to}` and check its position with `clip.inspect`.
- **Riser:** ends exactly on the impact frame (start = impact − its length), no tail.
- **Impact:** on the reveal's beat; the bed drops out for half a beat before it.
- **Ticks and pops** on the start of each word's or element's reveal, low (12–18 dB under the
  impact). Not every element gets a sound.
- Mix: about −14 LUFS integrated, true peak at most −1 dBTP (`file.bounce_mix` reports both);
  stems with `file.bounce_stems`. Under a voice the bed sits 12–18 dB below it.
- Into each comp: `file.import {paths, addToComp: true}`; render with `audio: "on"`.

## With a voice-over: the voice first

- Record the lines before the grid is fixed (`narrate`, skill `voice-over`): its `.srt` gives
  each line's start and length.
- Pick the tempo and the station lengths so that every station starts on the beat nearest to
  its line's start; a station lasts at least its line plus 0.3 s.
- The picture event a line names lands on its word, or up to 3 frames before it.
- When a line does not fit, move the station, or shorten the copy and record again. Never
  stretch or speed up the voice.
- The music is written after the voice (skill `music-for-video`) and leaves room under it.
- A spot that plays in a loop joins its last station to its first: the skill `promo-video`, in
  its hooks file › The loop seam.

## Per-format layout

One world and one camera path; each format is the approved master duplicated
(`project.duplicate {items}`), renamed (`project.rename {item, name}`), and resized with
`comp.settings {comp, width, height, anchor: 4}` (centered). Then move the copy and the product
for that frame; check a still per station.

| Format | Size | Layout |
|---|---|---|
| 16:9 | 1920×1080 | side by side: product on one side, copy on the other |
| 9:16 | 1080×1920 | stacked: product in the upper third, copy in the middle, nothing in the bottom band |
| 1:1 | 1080×1080 | stacked and tighter: a smaller product, facts in a row |
| 4:5 | 1080×1350 | stacked, between 1:1 and 9:16 |

Safe zones per platform: skill `social-formats`. Headlines in 9:16 are often larger in pixels
than in 16:9 (the phone is held close). Freeze the timing before you duplicate: a change after
that is four changes.

## Gotchas

- **Easy Ease on a middle camera key** sets its speed to 0: a dead stop at every station. Use
  `keys.setEase` with the drift speed instead; never `keys.easyEase` there.
- **A hold key** (`keys.toggleHold`) on the camera makes it jump, not rest.
- **Curving or auto path keys** overshoot next to a fast transit: the camera drifts backwards
  before the whip. Linear spatial keys, always.
- **The point of interest behind the camera**: a two-node camera turns to face it; keep it ahead
  on the station plane, or the view swings.
- **Two layers at the same depth** can cut into each other as the camera turns; keep a glow or a
  shadow 10–50 px behind the layer it belongs to, never at the same depth as copy.
- **The background inside the motion blur** smears or bands; keep it 2D with motion blur off.
- **Saved frames are transparent by default** (`comp.saveFrameAs`): pass `transparent: false`.
- **Times:** `prop.get` takes comp seconds, `prop.addKey` layer seconds unless `timeBase:
  "comp"`, `keys.setEase` always layer seconds; a camera layer that starts at 0 keeps them equal.
- **Rounded beats:** at 120 BPM half a beat is 7.5 frames. Picture keys go on the nearest whole
  frame (half rounds up); sound goes on the exact beat time.
