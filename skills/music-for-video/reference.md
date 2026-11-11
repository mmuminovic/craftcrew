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