# Video editing: reference

## Cuts

| Cut | What it is | Use it when | In FilmCraft |
|---|---|---|---|
| Straight cut | picture and sound change on the same frame | the default; a new thought, a new place | `timeline.razor`, `edit.rippleDelete` |
| J-cut | the next sound starts before its picture | going into an answer, a new scene, a cutaway: the ear pulls the eye | `timeline.roll` with `followLinks: false`, `deltaFrames` negative on the picture's side (8–15 frames) |
| L-cut | the last sound runs over the next picture | showing who listens, or what is talked about, while the speaker goes on | `timeline.roll` with `followLinks: false`, `deltaFrames` positive |
| Jump cut | time is removed inside one shot | a fast, informal video; never in an interview meant to look untouched | `transcript.extract` or a ripple delete |
| Cut on action | the cut falls inside a movement that continues in the next shot | two angles of the same moment | cut on the frame where the movement is widest |
| Match cut | the next shot repeats the shape, place or motion of the last | a jump in time or place that should feel planned | line the two frames up with `playhead.set` and `file.exportFrame` |
| Cutaway | another shot over a voice that goes on | covering a jump, showing what is said | skill `broll-cutaways` |
| Cross dissolve | two shots blend | time passes, a soft ending; **never** to hide a jump cut | `sequence.applyVideoTransition` with `effect: "cross_dissolve"`, `frames` 8–15 |
| Dip to black | the picture goes dark and returns | the end of a part, the end of the video | a video transition from `effects.list` with `kind: "VideoTransition"` |

Rules that hold for all of them:

- A cut needs a reason: a new thought, a reaction, a movement, a beat. No reason, no cut.
- Cut on movement and on the blink at the end of a thought, not in the middle of a still look.
- Sound hides cuts: a cut with unbroken room sound under it is not noticed; a cut where the room
  sound drops out is. Keep a bed of the room's own sound under every speech cut.
- Two shots of the same person need a clear change of size (about 20 % or more) or of angle;
  a small change reads as a mistake.
- Transitions are punctuation. One kind in a video, used a few times, not on every cut.

## Rhythm

### Pacing by kind of video

Average shot length is the length of the video divided by the number of cuts. These are starting
points, not laws; the first seconds of anything short are faster than the rest.

| Kind | Average shot | Note |
|---|---|---|
| Short vertical post (under 60 s) | 1.5–3 s | something changes on screen at least every 3 s (a cut, a size change, a caption, a cutaway) |
| Talking head for YouTube | 4–8 s | cuts on the ends of thoughts; a visual change every 15–30 s |
| Tutorial, screen recording | 5–15 s | cut the waiting (loading, typing), never the step |
| Interview, podcast | 6–20 s | cut to the listener on a reaction; let a good answer run |
| Event recap, montage on music | 0.5–2.5 s | cuts on the beat, longer shots on the quiet bars |
| Documentary, portrait | 5–12 s | shots end after the action does, not before |

### The arc

A cut that keeps one pace reads as flat. Shape it:

1. **Opening** (the first 5–10 %): the strongest moment or the promise first; the fastest part.
2. **Body**: slower, with a small lift (a new shot size, a cutaway, a sound change) every time
   attention would drop; alternate a dense stretch with a breath.
3. **Peak** (around two thirds in): the best material, the shortest shots or the longest held
   shot, whichever the piece has not done yet.
4. **Ending**: slow down, land the last sentence, hold the last shot a little longer than feels
   needed, and end on the sound, not in the middle of it.

When the user wants it shorter: remove whole thoughts before you trim words. A video with one
thought fewer is better than the same video with every pause shaved off.

### The beat grid

Frames per beat = 60 ÷ BPM × fps.

| BPM | at 24 fps | at 25 fps | at 30 fps | at 60 fps |
|---|---|---|---|---|
| 90 | 16 | 16.67 | 20 | 40 |
| 100 | 14.4 | 15 | 18 | 36 |
| 120 | 12 | 12.5 | 15 | 30 |
| 128 | 11.25 | 11.72 | 14.06 | 28.13 |
| 140 | 10.29 | 10.71 | 12.86 | 25.71 |

- When the number is not whole, compute each beat's frame from the start (beat n is at the
  rounded n × frames per beat); never add a rounded step again and again, or the cuts drift.
- Put a marker on every bar (`markers.add` with `time` and `name`), cut on the markers, and put
  the big changes (a new scene, the title) on the first beat of a 4- or 8-bar phrase.
- Do not cut on every beat: on the beat in fast stretches, every second or fourth beat
  otherwise, and now and then just before the beat so the cut lands with the hit.
- The picture's cut is 1–2 frames **before** the beat: the eye needs that long to see the new
  shot, and then the hit and the shot arrive together.
- Speech wins over the grid: never cut a word to hit a beat; move the music instead.

### Speed changes

- A whole clip faster or slower: `clip.speedDuration` with `clips`, `speed` (percent), `ripple:
  true` so the timeline follows, `maintainPitch: true` for sound that stays, and
  `interpolation`: `"frameSampling"` for speeding up, `"opticalFlow"` for slowing down.
- Slow motion needs frames: footage at 60 fps on a 30 fps timeline goes down to 50 % cleanly,
  120 fps down to 25 %. Below that the app invents frames (`"opticalFlow"`): fine on a smooth
  move, wrong on hands, hair, water and text. Look at the result frame by frame.
- **A speed ramp** (normal, fast through the dull part, normal again, or into slow motion on the
  moment): cut the clip at the two points (`timeline.razor`), give the middle piece its speed
  (300–800 % to travel, 25–50 % for the moment) and soften the steps with one more short piece
  on each side at a speed between the two (about 6–10 frames each). Put the point where the
  speed lands on a beat or on the action itself (the jump, the pour, the turn). Check with
  `app_commands` (filter `"time remap speed"`) whether the installed version has a keyframed
  speed; when it does, one clip with eased keyframes is smoother than pieces.
- Sound under a ramp: mute the clip's own sound and carry the moment with music and one effect
  (a whoosh into the fast part, a low hit where it lands).
- Time-lapse of a long take: 800–2000 %, `"frameBlending"`; a screen recording of waiting:
  400–800 % with a small "×8" label, so the viewer knows time was skipped.

## Grade

The order is always correct, match, look. Each step starts only when the one before is done.

1. **Correct** each shot on its own, reading `scopes.read`:
   - exposure on the waveform: black just above 0, white under 100, skin of a lit face around
     50–70;
   - white balance on the RGB parade: something that is white or grey in the scene has its
     three channels level;
   - saturation on the vectorscope: skin lies along the line between red and yellow, whatever
     the person's skin tone; nothing reaches the edge.
2. **Match** the shots of a scene to the one that looks best (`lumetri.applyMatch`), then
   compare frames side by side (`file.exportFrame` of each): the same skin, the same white, the
   same black.
3. **Look** last and over everything: a preset or LUT (`lumetri.applyPreset`,
   `lumetri.setLook`), mild. A look on uncorrected footage magnifies its faults.

What goes wrong:

- Log footage graded without its input transform: flat, grey, low contrast. Give it the camera's
  LUT first (`lumetri.setInputLut`).
- HDR footage (a recent phone) on a normal sequence: blown highlights, neon colors. `media.colorInfo`
  says what the file is; `sequence.settings` with `autoToneMap: true` brings it down.
- **The export looks washed out or darker than the app.** Usually the file's color tags, not
  the grade: players read them differently. Export a frame from the app and the same frame from
  the finished file and compare. If they differ, do not grade against it; say so, and check the
  file's color tags with the media tool `probe` (they should read bt709 for a normal delivery).
- Screen recordings and graphics need no grade: leave them, or the brand's colors move.

## Sound levels

| What | Level |
|---|---|
| Speech | peaks around −6 dBFS, the loudest thing in the mix |
| Music under speech | 12–18 dB below the speech; back up within half a second between sentences |
| Music alone (intro, montage) | peaks around −8 to −6 dBFS |
| Sound effects | under the speech, around −12 to −10 dBFS; a hit may reach −6 |
| Room sound under cuts | −40 to −30 dBFS, unbroken |
| The whole program | the platform's loudness (below), true peak at most −1 dBTP |

A fade of 2–4 frames on every speech cut; a fade of 0.5–1 s on music in and 1–2 s out. Stereo
music under a mono voice is fine; a voice in one ear only is a fault (`clip.audioChannels`).

## Platforms

Limits change; when the delivery matters, check the platform's current help page and write the
date into `edit-plan.md`. The rate is the source's: do not turn 25 fps into 30.

| Delivery | Size | Rate | Video bit rate | Loudness | Length |
|---|---|---|---|---|---|
| YouTube, 1080p | 1920 × 1080 | source (24–60) | 8 Mbit/s (12 at 50/60 fps) | −14 LUFS | any; chapters from 10 s each |
| YouTube, 4K | 3840 × 2160 | source | 35–45 Mbit/s (53–68 at 50/60 fps) | −14 LUFS | any |
| YouTube Shorts | 1080 × 1920 | 30 (or source) | 8–12 Mbit/s | −14 LUFS | up to 3 min; under 60 s is the safe case |
| Instagram Reels | 1080 × 1920 | 30 | 8–10 Mbit/s | −14 LUFS | up to 3 min; 15–60 s works best |
| TikTok | 1080 × 1920 | 30 | 8–10 Mbit/s | −14 LUFS | 15–60 s works best; longer is allowed |
| Instagram feed | 1080 × 1350 (4:5) | 30 | 8 Mbit/s | −14 LUFS | up to 60 s |
| Square feed post | 1080 × 1080 | 30 | 8 Mbit/s | −14 LUFS | under 60 s |
| LinkedIn | 1920 × 1080, 1080 × 1080 or 1080 × 1350 | 30 | 8–10 Mbit/s | −14 LUFS | under 2 min works best |
| X | 1920 × 1080 or 1080 × 1080 | 30 | 8 Mbit/s | −14 LUFS | up to 2 min 20 s on a standard account |
| Video podcast | 1920 × 1080 | source | 8 Mbit/s | −16 LUFS | any |
| Audio podcast | sound only: MP3 or WAV, 44.1 or 48 kHz | — | — | −16 LUFS stereo, −19 mono | any |
| Broadcast, Europe | 1920 × 1080 | 25 | as the station asks | −23 LUFS (EBU R 128) | as booked, to the frame |
| Master for the archive | the sequence's | source | ProRes (`format: "prores"`, `proresProfile: "hq"`) | as mixed | the full cut |

The media tool `check` (run with `media_run`) knows these deliveries by its `platform`:
`youtube`, `shorts`, `reels`, `tiktok`, `x`, `linkedin`, `facebook`, `podcast` (the sound,
−16 LUFS) and `broadcast` (−23 LUFS, EBU R 128). Each checks the shape, the frame rate, the
codec, the loudness of its row (within 2 LU; 3 LU for `x`, `linkedin` and `facebook`; 1 LU for
`podcast` and `broadcast`) and the true peak. A delivery without a name there (an archive
master, a stage screen, a client's specification) is checked with `platform: "custom"` and its
own targets: `lufs`, `tp`, `aspect`, `max_duration` (seconds) and `max_mb`. Add `content: true`
for black, frozen and silent stretches and a flat first frame. A length or a file size over the
platform's own limit comes back as a WARN, since those limits change: the row above and the
platform's help page decide.

For every row: MP4 with H.264 (`format: "h264"`), sound AAC at 48 kHz stereo, true peak at most
−1 dBTP, square pixels, progressive. Vertical deliveries keep text and faces out of the top 14 %
and the bottom 20–25 % (the platform's own buttons; exact bands in the skill `social-formats`).

The export's parameters for a row: `width`, `height`, `fps`, `bitrateKbps` (Mbit/s × 1000),
`loudnessLufs`, `burnCaptions`, and for a part of the sequence `range: "custom"` with
`startSeconds` and `endSeconds`.

## What to measure on a finished file

| Reading | Right when |
|---|---|
| Frame size and shape | exactly the row's; not rotated, not letterboxed by accident |
| Frame rate | the row's, constant |
| Length | the cut's length, within one frame; the sound as long as the picture |
| Codecs | H.264 and AAC unless the row says otherwise |
| Loudness | within 1 LU of the target |
| True peak | at most −1 dBTP |
| Black or silent stretches | none that the cut does not have on purpose; none at the start |
| First frame, last frame | a picture, not black; the last one held, not cut mid-word |
| Captions | present when burned in; the side file opens and its last cue ends before the video does |
