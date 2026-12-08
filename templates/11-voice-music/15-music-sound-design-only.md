---
name: Sound design only (impacts, whooshes, risers, no music)
category: Voice-over & music
description: Sound design without music for a spec ad, a tech reveal or any video whose motion needs sound: impacts, whooshes, risers, swells, pops and a room tone made in SoundCraft, each placed on its cut or move and bounced on its own stem, with a frame list. The length of the video.
skills: music-for-video, spec-ad, promo-video
plan_first: false
---
Make the sound design, and no music, for `{{VIDEO}}` in SoundCraft: every cut, move and reveal gets its sound, placed to the frame, each kind on its own track and stem, with a list of every sound and its frame. Use the music-for-video skill (its steps and its reference › Sound effects for the recipes), spec-ad when the picture is a one-take camera move and promo-video for the edit.

## Inputs

- `{{VIDEO}}` — the cut, a FilmCraft or EffectCraft project or a rendered video in the session folder (required).
- `{{TONE}}` — three words for the sound (optional; default: clean, precise, cinematic).
- `{{FPS}}` — the video's frame rate (default: read from the video, else 30).
- `{{SLUG}}` — the short name every file starts with (default: from the video's name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `cuts.md`, `storyboard.md` or a spec ad's station table — the first frame, the reveal, the end card, every cut, whip, zoom, fast text and velocity peak with its time, when the project does not show them.
  - `vo/` — narration clips with their times (a reference only).
  - `sounds/` — the user's own sounds (optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `sfx-list.md` — every sound: kind, track, time, frame, what it sits on.
3. `{{SLUG}}_sfx_<length>s.wav` — 24-bit WAV, all the effects and the room tone.
4. `{{SLUG}}_stems_<length>s/` — one stem per kind: impact, whoosh, riser, swell, ui, ambience.
5. With a voice: `{{SLUG}}_check-with-voice_<length>s.wav`.
6. `{{SLUG}}_sfx.scraft`; any downloaded sound with its source and license in `sounds.md`.
7. `review.md` — the checks below with the bounce readings.

## Work plan

1. Read the material and the video. Write `brief.md`. Take the times from the project (FilmCraft's timeline, EffectCraft's camera keyframes) or from `cuts.md`; without either, stop here and ask for the cut list.
2. Write `sfx-list.md`: every moment, the kind of sound it gets, its frame. Choose the few moments that carry the video first; not every cut needs a sound.
3. New session at the video's tempo if it has a grid (else any tempo; positions in seconds), markers on every moment, the video imported.
4. A track per kind, named SFX_impact, SFX_whoosh, SFX_riser, SFX_swell, SFX_ui, ambience; make each sound as below.
5. With `vo/`: the clips as a reference; nothing masks a word; the check bounce, then the voice muted.
6. Bounce, stems per kind, save the session.
7. Review against **Checks**, write `review.md`.

## Sounds

Make each kind with the recipe in the music-for-video skill's reference › Sound effects; this table says where each goes.

| Kind | Length | Where |
|---|---|---|
| Impact | 0.5–1.5 s tail | the first frame, the reveal, the end card |
| Whoosh | 0.2–0.5 s, peaking on the cut | every whip pan, zoom and fast sliding text |
| Riser | 1–2 bars, stopped dead on the downbeat | into the reveal and into the CTA |
| Reverse swell | about 1 bar, ending on the hit | before the punchline |
| Pop / click | under 0.1 s | words that pop up, sparingly |
| Room tone | the whole video, quiet and steady | under everything, so the silence is never a hole |

A sound the synthesiser does not make convincingly (a real whoosh, a camera shutter, a mechanical click) may be a CC0 sound downloaded with `fetch_file`, with its source and license, or one of the user's own from `sounds/`.

## Craft rules

- Less is more: three real hits carry a video; a hit on every cut tires the ear.
- A whoosh peaks on its cut; one that is two frames late feels cheap.
- A riser stops dead on the downbeat it leads into; silence before a hit makes it land.
- Under a voice, no effect masks a word; the hits sit between lines.
- Loudness: with a voice, the check bounce reads about −14 LUFS integrated, true peak at most −1 dBTP. Without one, aim for the same, but never flatten the hits with the maximizer to get there: when the effects keep their punch only at a lower reading, keep it and state it.

## Checks

- Every sound in `sfx-list.md` placed at its frame; every whoosh peak and every impact within 2 frames of its cut (markers against the video in an Edit window screenshot).
- Each stem holds one kind only; the bounce exactly the video's length.
- With a voice: no effect over a spoken word (the clips' times against `sfx-list.md`), the voice muted in the bounce.
- The bounce readings: integrated LUFS, true peak, peak; no clipping.
- Every bounced or recorded sound file read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (length, sample rate, channels) and with the tool `check` (`platform: "custom"`, `lufs`: this brief's target, `content: true`), which reads the loudness and the true peak and finds silence and dropouts. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: kind, count, stem file; and the bounce readings.
