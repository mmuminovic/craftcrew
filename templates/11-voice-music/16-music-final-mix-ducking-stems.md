---
name: Final mix (ducking, −14 LUFS, stems, versions)
category: Voice-over & music
description: Pick when the music and narration exist and need to be joined and exported for every length: ducking under the voice, −14 LUFS / −1 dBTP bounces, stems per version, assembled in FilmCraft. 15/30/60 s.
skills: music-for-video, voice-over, promo-video
plan_first: false
generator: true
---
I have the approved music ({{SCRAFT_SESSION_PATH}}) and narration ({{VO_FOLDER}}). Make the final.

1. In SoundCraft, import the narration WAVs at their times, as a reference only. Automate the music 12–18 dB lower while the voice speaks, with a gentle transition (~150 ms), and bring it back up between sentences and on the end card. Mind the 1–4 kHz range.
2. Also pull the music down for half a second around every big hit, so the hit "sits".
3. Mute the voice track before the bounce: the bounce is the music ONLY (the voice stays a separate clip in FilmCraft).
4. Bounce each version: 15, 30, 60 s, exactly those lengths, ending on the end card. 24-bit WAV, ~−14 LUFS integrated, true peak ≤ −1 dBTP. Report the readings for each.
5. Stems for each version: drums, bass, music, sfx, in `<campaign>_stems_<length>s/`.
6. In FilmCraft: music on A3, narration on A2, subtitles from the .srt. A half-resolution export for my review + a screenshot of the timeline.
7. Check: the voice is clearly above the music everywhere, the music comes back between sentences, no voice clip runs into the end card.

## SoundCraft ground rules

SoundCraft composes with its own synthesizers and drum synth. No loops, no ready-made songs. If you have a reference track, your own samples or a sonic logo, attach them: the agent takes tempo, energy and instrumentation from a reference (it never copies). For sounds a synthesizer does not make well (a real whoosh, a camera shutter, a click), the agent may use a CC0 sound and record its source and license.

Every music prompt here asks for:

- **energy from the first frame** (a hit on the hook, never a slow intro);
- **a peak on the key shot or the CTA**, and an ending that **stops on the end card** (a hit or a held chord, never a fade past the end);
- **sound design on separate tracks**: impact, whoosh (peak on the cut), riser (1–2 bars into the reveal), pop/click for kinetic text, drop-out (half a beat of silence before the reveal);
- **ducking**: music 12–18 dB under the voice while it speaks, back up between sentences;
- **bounce**: 24-bit WAV, ~−14 LUFS integrated, true peak ≤ −1 dBTP, plus stems (drums, bass, music, sfx);
- **versions** of 15/30/60 s from the same session, each exactly its own length.

Grid and frames: at 30 fps, 120 BPM gives a beat every 15 frames, 100 BPM every 18, 90 BPM every 20, 75 BPM every 24 and 72 BPM every 25. At 25 fps: 100 BPM = 15 frames, 75 BPM = 20.

## Going further

- −14 LUFS is a good target for social media. Platforms normalise loudness themselves, so louder than that gains nothing.
- Listen to the final on headphones and on a phone speaker. The voice must be intelligible on both.
- Every new version gets `-v2`, never written over the old file. It is easy to go back to the previous mix.
