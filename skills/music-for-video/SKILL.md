---
name: music-for-video
description: For a video that needs music, a soundtrack, a beat, a jingle or a score and has none - composed and mixed in SoundCraft with its synths, tempo and structure fitted to the cuts, sound design hits on their own stem, bounced at about -14 LUFS with stems and 15/30/60 s versions.
---

# Music for video

SoundCraft has **no loops or sample packs**: you compose with its synthesised instruments
(`subtractive_synth`, `drum_synth`) by writing MIDI notes, and use the user's own sounds through
the `sampler`. Aim for a clean, simple bed that supports the picture — not a song. Say plainly
that the sound is synthesised; if the user has better sounds (samples, installed CLAP/VST3/AU
instruments), use them.

**Material that makes it far better** (shared rules: skill `craftcrew-basics` › Material,
references and quick questions): a track or a **reference track the user likes** (its tempo,
energy and instruments to match, never copied), the brand's sonic logo or jingle, their own
samples. When this message may ask, put the reference in the quiz (`files`, or `choice` between
2–3 styles from the reference when the mood is open). Without them: pick the style yourself, and
for sound effects or one-shots the synth cannot make well (a real whoosh, a camera shutter, a pop)
download a CC0 or free-to-use sound (Freesound, Pixabay; `fetch_file` with source and license) and
load it into the `sampler`.

Check every command and its parameters with `app_commands` for SoundCraft first (or the official
`soundcraft__…` tools: `execute`, `batch`, `inspect_session`, `bounce_mix`). Positions are samples,
`{"seconds": x}` or `"bars_beats:5|1|000"`; MIDI ticks are 480 per quarter note.

## Steps

1. **Brief.** Length of each version (15 / 30 / 60 s), the mood (pick a style from
   [reference.md](reference.md)), the moments that matter (hook, product reveal, CTA, end card)
   with their times, whether there is a voice-over. From the video: import it
   (`file.import_video` with `path`) so the picture runs with the music, and read the cut times.
2. **Session:** `session.new` with `name`; set the tempo (`event.tempo` with `bpm`) so the main
   moments fall on bar lines where you can (choose the bpm from the reference, nudge it so the CTA
   lands on a downbeat); a marker per moment (`markers.add` with `name` and `at`).
3. **Tracks:** one instrument track per part (`track.new` with `kind: "instrument"`, `name`,
   `instrument`): Drums (`drum_synth`), Bass, Pad, Keys/Pluck, Lead (`subtractive_synth`); set
   each sound with `mix.instrument` (`params`) from the reference.
4. **Structure** on the markers: **energy from the first frame** — the hook gets a hit or the
   groove already playing at 0.0 s, never a slow intro the video has to wait for (a quiet start
   only when the hook itself is a silence that breaks) → build (add parts, a re-hook marker gets
   a fill or a drop-out) → peak on the key shot/CTA (everything, fullest) → ending that **stops
   on the end card** (a hit or a held chord with release, never a fade that runs past the video).

   **Sound design**, on its own tracks: an **impact** (low drum hit + crash, or a synth hit) on
   the first frame and on the reveal, a **whoosh** (filtered noise sweeping up or down, 0.2–0.5 s)
   on every whip, zoom or fast move, a **riser** (noise or a pitch sweep, 1–2 bars) into the
   reveal or the CTA, a short **pop or click** on kinetic words if the edit is busy with text.
   Place each on its cut time from the video (markers). They stay under the voice; the music
   ducks for half a second around a big hit so the hit lands. Recipes, which sound fits which
   moment and the licences of downloaded sounds: [reference.md](reference.md)
   › Sound effects, › Cue map, › Downloaded sounds and their licences.
5. **Notes:** `midi.new_clip` per part and section (`track`, `start`, `end`), then `midi.note_add`
   (`clip`, `pitch`, `start_ticks`, `length_ticks`, `velocity`) — chords, bass line and drum
   pattern from the reference. Use `batch` for many notes. Check with `midi.notes`.
6. **Mix:** levels with `mix.volume` (drums and bass carry, pad under, lead only where it helps);
   `mix.insert` for `eq_7band` (cut lows on everything but kick and bass), `compressor` on drums,
   `plate_reverb` or `room_reverb` on pad/keys, `maximizer` last on the master. With a
   voice-over: keep the music about 12–18 dB under the voice and leave 1–4 kHz space.
   **When the voice-over comes from `narrate`** (skill `voice-over`, recorded before the music):
   import its WAVs with `file.import_audio` (`paths`, `at` = each line's time) **only as a
   reference**, to hear where the music must make room — lower the music there (automation or
   quieter parts) — then mute the voice track (find the command with `app_commands` filter
   `"mute"`) before bouncing. **The bounce is the music alone**: the voice stays its own clip on
   the editor's voice track, so it can still be moved or re-recorded.
7. **Listen with your eyes:** `inspect_session` (clips, levels), `app_screenshot` of the Edit and
   Mix windows; check that the parts line up with the markers.
8. **Bounce:** `file.bounce_mix` with `path`, `format: "wav"`, `bit_depth: 24` — the reply gives
   peak, true peak and integrated loudness. Target about −14 LUFS and true peak ≤ −1 dBTP; adjust
   the maximizer and bounce again (a new file name). Stems for the editor: `file.bounce_stems`
   with `dir` (drums, bass, music, sfx), so the editor can move a hit if a cut moves.
9. **Versions:** make 15 / 30 / 60 s from the same session (shorten the build, keep the intro
   hit and the ending), each with its own markers and bounce.
10. **Save** the session (`session.save_as` with `path`, `.scraft`) in the session's folder.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the style, bpm, key and the moments with their times for each version, from the imported video; no notes yet | the style and the list of moments | every moment of the cut has a time; the bpm puts the CTA on a downbeat |
| `sketch` | the main version's parts and structure on the markers, bounced as a quick mix (`…_sketch.wav`) | the sketch played under the video | energy from the first frame, the peak on the CTA, the ending on the end card |
| `sound-design` | impacts, whooshes and risers on their own tracks at the cut times; the voice-over as a muted reference | the sketch with the hits, against the video | every hit on its cut; the music makes room for the hits and the voice |
| `finals` | every version (15 / 30 / 60 s) mixed and bounced, the stems, the session saved | the bounce reports (loudness, true peak) and one listen per version | the checklist passes; each version exactly its length |

## Names

`<campaign>_music_<length>s_<bpm>bpm.wav`, stems in `<campaign>_stems_<length>s/`, the session
`<campaign>_music.scraft`; new versions `-v2`, never over an older file.

## Hand-off

The WAV goes under the video in FilmCraft (`file.import`, `timeline.place` on an audio track) or
EffectCraft (`file.import` into the composition), or with `transfer`. The skill `promo-video`
finishes the edit.

## Checklist

- [ ] Each version exactly its length; the ending lands on the end card.
- [ ] The peak sits on the key moment/CTA; the first frame already has energy (a hit on the hook).
- [ ] Impacts, whooshes and risers sit on the video's cuts and moves, on their own stem.
- [ ] About −14 LUFS integrated, true peak ≤ −1 dBTP; no clipping.
- [ ] Under a voice, the music stays clearly below it.
- [ ] A reference voice-over from `narrate` is muted (not in the bounce).
- [ ] No microphone used: never arm a track, turn on input monitoring or record.
- [ ] Every downloaded sound is in `SOURCES.md` with its source and licence, checked for where
      this video will run.
- [ ] Every bounced file was measured, not assumed: `media_run` with the media tool `probe`
      (length, sample rate, channels) and with `check` (`platform: "custom"`, `lufs`: the
      target; `content: true` for silence and dropouts). The readings are in the summary; a
      FAIL was fixed and the file checked again.

## At the end

The files (mixes, stems, session), the style, bpm and key, the loudness of each bounce, the sound
effects and where they sit, any downloaded sound with its source and license, and what better
sounds (a reference track, real samples) would improve.
