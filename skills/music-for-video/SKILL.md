---
name: music-for-video
description: Compose and mix background music for a promo, ad, reel or product video in SoundCraft with its built-in synth, drum synth and sampler - tempo and structure fitted to the cuts, a peak on the key shot or CTA, an ending on the end card - then bounce at about -14 LUFS with stems and 15/30/60 s versions for FilmCraft or EffectCraft. Use it when a video needs music, a soundtrack, a beat or a jingle and none is given, or the user asks to score a video.
---

# Music for video

SoundCraft has **no loops or sample packs**: you compose with its synthesised instruments
(`subtractive_synth`, `drum_synth`) by writing MIDI notes, and use the user's own sounds through
the `sampler`. Aim for a clean, simple bed that supports the picture — not a song. Say plainly
that the sound is synthesised; if the user has better sounds (samples, installed CLAP/VST3/AU
instruments), use them.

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
4. **Structure** on the markers: intro (sparse, 1–2 bars) → build (add parts) → peak on the key
   shot/CTA (everything, fullest) → ending that **stops on the end card** (a hit or a held chord
   with release, never a fade that runs past the video).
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
   with `dir` (drums, bass, music).
9. **Versions:** make 15 / 30 / 60 s from the same session (shorten the build, keep the intro
   hit and the ending), each with its own markers and bounce.
10. **Save** the session (`session.save_as` with `path`, `.scraft`) in the session's folder.

## Names

`<campaign>_music_<length>s_<bpm>bpm.wav`, stems in `<campaign>_stems_<length>s/`, the session
`<campaign>_music.scraft`; new versions `-v2`, never over an older file.

## Hand-off

The WAV goes under the video in FilmCraft (`file.import`, `timeline.place` on an audio track) or
EffectCraft (`file.import` into the composition), or with `transfer`. The skill `promo-video`
finishes the edit.

## Checklist

- [ ] Each version exactly its length; the ending lands on the end card.
- [ ] The peak sits on the key moment/CTA; the first 2 s already have energy (the hook).
- [ ] About −14 LUFS integrated, true peak ≤ −1 dBTP; no clipping.
- [ ] Under a voice, the music stays clearly below it.
- [ ] A reference voice-over from `narrate` is muted (not in the bounce).
- [ ] No microphone used: never arm a track, turn on input monitoring or record.

## At the end

The files (mixes, stems, session), the style, bpm and key, the loudness of each bounce, and what
better sounds would improve.
