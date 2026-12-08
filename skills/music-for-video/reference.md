# Styles

Ticks: 480 per quarter, 120 per 16th, 1920 per 4/4 bar. MIDI notes: C2 = 36, C3 = 48, C4 = 60.

| Style | BPM | Key and chords (one per bar) | Feel |
|---|---|---|---|
| **Upbeat / corporate** | 110–124 | C major: C – G – Am – F (`C3 E3 G3` / `G2 B2 D3` / `A2 C3 E3` / `F2 A2 C3`) | bright plucks, four-on-the-floor or light groove, clap on 2 and 4 |
| **Calm / ambient** | 70–90 | D major: D – Bm – G – A, long pads, few drums | slow attack pads, soft kick on 1, airy reverb |
| **Lo-fi** | 75–90 | A minor 7ths: Am7 – Dm7 – G7 – Cmaj7 | swung hats, lazy snare, `lofi` + `saturator` on keys |
| **Energetic / electronic** | 124–128 | F minor: Fm – D♭ – A♭ – E♭ | driving 8th-note bass, open hats on off-beats, riser into the drop |
| **Cinematic build** | 90–100 | D minor: Dm – B♭ – F – C, then a held D | toms and big hits on the downbeats, pad swelling, a final hit on the end card |

## Drum patterns (`drum_synth`, 16 steps per bar, step = 120 ticks)

GM map: 36 kick, 38 snare, 39 clap, 42 closed hat, 46 open hat, 41/45/48 toms, 49 crash, 51 ride.

| Style | Kick (36) | Snare/clap (38/39) | Hats |
|---|---|---|---|
| Four on the floor | steps 1, 5, 9, 13 | clap 5, 13 | closed 3, 7, 11, 15 (or every 2nd step) |
| Pop groove | 1, 8, 11 | snare 5, 13 | closed on every 2nd step |
| Lo-fi (swing the even 16ths +40 ticks) | 1, 10, 11 | snare 5, 13 (velocity 80) | closed on every 2nd step, velocity 50–70 |
| Half-time cinematic | 1, 11 | snare 9 | ride on 1, 5, 9, 13; toms in the last bar |

A crash (49) on the first beat of each new section and on the peak. Velocity 90–110 for accents,
60–80 for ghost notes.

## Sounds (`subtractive_synth` params)

| Part | osc1/osc2 | Filter | Amp ADSR (ms / %) | Other |
|---|---|---|---|---|
| **Pad** | saw / saw, `osc2_detune` 12 | `cutoff` 1200, `resonance` 10 | attack 600, decay 800, sustain 80, release 1800 | `plate_reverb` after it; chords held a bar |
| **Bass** | square / saw, `osc2_semitones` −12 | `cutoff` 500, `filter_env_amount` 40 | attack 2, decay 250, sustain 60, release 120 | notes on the chord roots, octave 1–2 (C1 = 24 … C2 = 36) |
| **Pluck / keys** | saw / square | `cutoff` 1800, `filter_env_amount` 60, filter decay 180, sustain 0 | attack 1, decay 220, sustain 0, release 200 | 8th-note arpeggio of the chord |
| **Lead** | square / saw, `osc2_detune` 7 | `cutoff` 3000 | attack 5, decay 200, sustain 70, release 250 | `glide` 40, `mod_delay`; a short motif, not a melody all the time |
| **Riser** | white noise | `cutoff` 400 → automate up | attack 2000 | before the peak |

## Mix starting points

- Drums −6 dB, bass −8 dB, pad −14 dB, pluck −12 dB, lead −10 dB; then by ear (by meter).
- `eq_7band`: high-pass at 120 Hz on pad, pluck and lead; a dip around 300 Hz on the pad.
- `compressor` on drums: ratio 4, fast attack, medium release, 3–5 dB of gain reduction.
- Master: `maximizer` last, ceiling −1 dB; raise its threshold/gain until the bounce reads about −14 LUFS.
- Under a voice-over: music bus 12–18 dB below the voice, or duck it on the voice's sections with volume automation.

## Sound effects (`drum_synth`, `subtractive_synth` or a sample in the `sampler`)

| Effect | How | Length | Where |
|---|---|---|---|
| **Impact** | kick (36) + crash (49) at velocity 120, or a low saw note (C1) with fast attack and a 600 ms release through `plate_reverb` | 0.5–1.5 s tail | the first frame, the reveal, the end card |
| **Whoosh** | white noise, `cutoff` automated 300 → 8000 Hz (up) or down, attack 150 ms, release 200 ms | 0.2–0.5 s, peaking on the cut | whip pans, zooms, fast slides of text |
| **Riser** | white noise or a saw with pitch and `cutoff` rising over 1–2 bars, volume rising | 1–2 bars | into the reveal or the CTA; stop it dead on the downbeat |
| **Reverse swell** | a pad chord with a long attack (1500 ms) and no release, ending on the hit | 1 bar | before the hook line or the payoff |
| **Pop / click** | a short pluck (attack 1, decay 60, sustain 0) high (C6), or a closed hat | < 0.1 s | kinetic words appearing (sparingly) |
| **Drop-out** | mute everything for a half beat to a beat | 0.25–0.5 s | right before the reveal: the silence is the re-hook |

Put them on a track named `SFX`, levels −10 to −6 dB under the music bus at the peak, and bounce
them as their own stem.

## Cue map: which sound for which moment

A recorded sound (› Downloaded sounds and their licences, placed with `file.import_audio` on
the `SFX` track) or one made with the recipes above; either way the map is the same.

| Moment in the picture | Sound | Where it sits |
|---|---|---|
| a move: a slide, a camera move, a whip, a zoom | whoosh, as long as the move | starts 2 frames before the move; its peak on the fastest frame |
| a cut between two scenes | a short whoosh, or nothing | 2 frames before the cut |
| something appears: a card, an icon, a word | pop | on the frame |
| a press, a tap, a click in an interface | click | on the frame of the press |
| typing | keys, trimmed to the length of the typing, quiet | for as long as letters appear |
| a build-up before a reveal | riser | it **ends** on the hit: start = hit − its length |
| the reveal, the first frame, the end card | impact, the loudest effect in the film | on the beat's frame |
| success, a tick, a state completed | a pop or a soft bell | on the frame |
| an error, a glitch, a machine moment | a short digital glitch | on the frame |
| a hover, a small change of state | tick, very quiet | on the frame |
| a place: a street, a room, outdoors | a quiet ambience bed | under the whole scene |

- **One sound per cue.** When a kind repeats, change the take: the same pop five times in a row
  sounds like a machine.
- Not every element gets a sound: the busier the picture, the fewer. A short silence before the
  biggest hit makes it bigger.
- **Mix order: voice > effects > music.** The music sits about 12 dB under the effects at their
  hits and 12–18 dB under a voice (› Mix starting points); an effect never covers a word.
- Measure the finished video, not the bounce alone: the loudness the editor's export reports
  with the music, the voice and the effects together.
- **You cannot hear.** Never write that it sounds good. Give the user the five moments most at
  risk as times to listen to with headphones: the reveal, the long sounds (typing, risers) and
  the cues that sit furthest from a beat.

## Downloaded sounds and their licences

No sound files come with CraftCrew. A recorded sound is fetched for the job with `fetch_file`
(with `source` and `license`) into the session's folder and listed in `SOURCES.md`: source,
author, licence, address.

| Source | Licence | Allowed | Not allowed |
|---|---|---|---|
| Freesound, sounds marked CC0 | CC0 | everything, no credit needed | nothing; but take only CC0 there: CC BY needs a credit line, CC BY-NC may not be used in commercial work |
| Kenney audio packs | CC0 | everything, no credit needed | nothing |
| Pixabay sound effects and music | Pixabay Content License | free use and adapting into new works such as a video, no credit needed | selling or passing on the file by itself; read the full licence before a paid ad |
| Mixkit sound effects | Mixkit Sound Effects Free License | the web, social media, podcasts, films, games, TV and radio | passing the file on by itself or inside a tool or a template |
| Mixkit music | Mixkit Stock Music Free License | YouTube, social media, online ads, podcasts, teaching | TV and radio, CDs and DVDs, games, remixes, registering it with a content-recognition service |

- The table is a starting point, not a check. **Licences change:** before the final, open the
  licence page of every source this video uses and check that the place it will run (a social
  post, a paid ad, TV, a game, a template for others) is allowed. Write "checked <date>" beside
  it in `SOURCES.md`; a page that could not be read is written down as not checked.
- A downloaded sound is never handed on as a file, put into a template or a kit, or registered
  with a content-recognition service; it goes out only inside the finished video.
- A track the user brings: ask where it came from and write that down. Unknown: write "licence
  not confirmed" in the summary, never "free to use".
