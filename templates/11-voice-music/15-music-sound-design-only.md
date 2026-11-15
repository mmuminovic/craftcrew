---
name: Sound design only (impacts, risers, whooshes)
category: Voice-over & music
description: Pick for a spec ad, a tech reveal or any video where music is unwanted but the motion needs sound: impacts, whooshes, risers, swells and pops on separate tracks, with a frame list. Video length.
skills: music-for-video, spec-ad, promo-video
plan_first: false
generator: true
---
Make sound design only (no music) in SoundCraft for {{VIDEO_PATH}}.

## What and where

Watch the video and place a marker for every movement. Then:

- IMPACT (kick + crash or a low saw hit through plate reverb, tail 0.5–1.5 s): the first frame, the product reveal ({{TIME}}), the end card ({{TIME}}).
- WHOOSH (white noise, cutoff 300 → 8000 Hz or the reverse, 0.2–0.5 s, peak exactly on the cut): every whip pan, zoom and fast sliding text.
- RISER (noise or a saw with rising pitch and cutoff, 1–2 bars, stops dead on the downbeat): into the reveal and into the CTA.
- REVERSE SWELL (a pad with a 1500 ms attack, ending on the hit): before the punchline.
- POP / CLICK (a short C6 pluck or closed hat, < 0.1 s): on words that pop up, sparingly.
- AMBIENCE: a quiet room tone under everything so the silence is not a "hole".

{{If a sound is not convincing from a synthesizer (a real whoosh, a camera shutter): a CC0 sound; tell me its source and license.}}

## Mix

Every type on its own track (SFX_impact, SFX_whoosh, SFX_riser, SFX_ui). Under the voice if there is one, without masking words.

Bounce −14 LUFS / −1 dBTP + a stem per type. A list: sound, time, frame.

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

- Sound design without music is perfect for versions that also go to an audience that does not listen to music. The same stems, without the music stem.
- A whoosh that is two frames late feels cheap. Ask for the list with frames and check it on the fastest cuts.
- Less is more. A hit on every cut is tiring; three real hits carry the whole video.
