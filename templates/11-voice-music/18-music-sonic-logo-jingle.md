---
name: Sonic logo and end-card sting (0.8–3 s)
category: Voice-over & music
description: A sound signature for a brand that every video can end with: three short motifs composed in SoundCraft for the user to choose from, then the chosen one in four variants (full, short, a sub-second sting, a soft one without percussion), levelled to sit with a −14 LUFS mix and recorded in brand.json.
skills: music-for-video, brand-kit
plan_first: true
---
Compose a sonic logo for `{{BRAND}}` in SoundCraft: a 3–5 note motif, recognisable after one listen, that fits `{{TONE}}`. First three different motifs for the user to choose from; then the chosen one in four variants, each for its own use, and an entry in `brand.json` that says which file is used where. Use the music-for-video skill (sessions, the synth and sampler, the bounce) and brand-kit for `brand.json`.

## Inputs

- `{{BRAND}}` — the brand (required).
- `{{TONE}}` — three words for how the brand sounds (optional; default: from `brand.json`).
- `{{KEY}}` — the key (optional; default: the key of the brand's main music bed when there is one, else chosen to fit the tone).
- `{{AUDIENCE}}` — who hears it; when it includes people who avoid instruments or percussion, the soft variant has neither (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`: `brand.json` (tone of voice, the brand's music), `reference/` (an old melody, a radio jingle or a tone the brand already uses, to build on, never another company's), `sounds/` (the user's own samples, optional).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice, MISSING for every gap.
2. `{{SLUG}}_sonic_motif-1.wav`, `_motif-2.wav`, `_motif-3.wav` — three different motifs, each about 3 s, with a line each in `motifs.md`: the notes, the sound, the idea.
3. After the choice: `{{SLUG}}_sonic_full_3s.wav`, `_short_1.5s.wav`, `_sting_0.8s.wav`, `_soft_3s.wav` — 24-bit WAV.
4. `{{SLUG}}_sonic.scraft` — the session.
5. A `sonic` entry added to `brand.json`: each file, its length and when it is used; every other key unchanged.
6. `review.md` — the checks below with the bounce readings.

## Phases

1. **Motifs** — delivers `brief.md`, three motifs and `motifs.md`; review: the user picks one, or says what to change.
2. **Variants** — delivers the four variants of the chosen motif, the `brand.json` entry and `review.md`; review: the user listens to each variant.

## Phase 1: motifs

1. Read `brand.json` and the material. Write `brief.md`: the tone, the key, the uses (the end of long videos, short videos, stories and interface sounds, calm content).
2. Write three motifs that differ in idea, not only in sound: for example a rising figure, a call and answer, a repeated note that resolves. Each 3–5 notes, singable, ending on a note that feels finished.
3. Give each a pluck or keys sound from the synth (or one of the user's samples) and one hit or shimmer on the last note. Bounce each and describe it in `motifs.md`.

## Phase 2: variants

| Variant | Length | Used for | What it is |
|---|---|---|---|
| Full | about 3 s | the end of 30 s and 60 s videos | the whole motif with its hit or shimmer |
| Short | about 1.5 s | the end of 6 s and 15 s videos | the motif tightened, the same last note |
| Sting | about 0.8 s | stories, interface sounds, transitions | the last note and its shimmer only |
| Soft | about 3 s | calm content, and audiences that avoid percussion or instruments | no percussion, gentle attack; for an audience that avoids instruments, only a shimmer made from noise |

1. Build the four from the chosen motif in the same session, the same key and sound family.
2. Level them as in **Craft rules**, bounce each, and read the bounce reports.
3. Add the `sonic` entry to `brand.json`, save the session, write `review.md`.

## Craft rules

- Recognisable after one listen: few notes, a clear rhythm, one sound; it must not resemble a known jingle or another company's sound.
- The same last note in every variant: that note is the brand's sound.
- In the key of the brand's main bed when there is one, so it follows the music without a jump.
- Level: true peak at most −1 dBTP on all four. The full, short and soft variants read about −14 LUFS integrated and within 1 LU of each other, so they sit with a −14 LUFS mix. The sting is too short for a meaningful loudness reading: match its peak to the short variant's peak.
- Each variant ends cleanly in its length: the release dies before the file ends, no cut-off tail.

## Checks

- Each file its length (within 0.1 s) and ending in silence.
- The bounce readings: integrated LUFS for the full, short and soft variants (within 1 LU of each other), true peak and peak for all four; no clipping.
- The soft variant has no drum track (the session's track list in `review.md`).
- `brand.json` still parses as JSON and every earlier key is unchanged.
- Every bounced or recorded sound file read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (length, sample rate, channels) and with the tool `check` (`platform: "custom"`, `lufs`: this brief's target, `content: true`), which reads the loudness and the true peak and finds silence and dropouts. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: variant, file, length, LUFS, true peak, peak, use.
