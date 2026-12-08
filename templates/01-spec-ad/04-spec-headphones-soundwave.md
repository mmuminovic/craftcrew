---
name: Audio product on a sound wave (16 s, one-take)
category: Spec ad
description: A 16 s one-take spot for an audio product (headphones, earbuds, a speaker): the camera rides one long sound wave and every station brings in a new instrument exactly as the camera arrives. Built in EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 16 s one-take spec ad for `{{PRODUCT}}` by `{{BRAND}}` in EffectCraft, with its music in SoundCraft: the world is one long sound wave built from shapes, the camera travels along it, and every station is one part of the arrangement that enters on the exact frame the camera arrives. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the audio product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand and the product).
- `{{KEY_MESSAGE}}` — the one thing the spot says (optional; default: the product's main benefit from the material).
- `{{HOOK}}` — two to four words that open the spot (optional; default: written from the key message).
- `{{TENSION_LINE}}` — the line on the bass station, at most five words (optional; default: written from the key message).
- `{{DETAIL}}` — the physical detail the rack focus lands on (optional; default: chosen from the product photos).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{TONE}}` — three words (optional; default: from the brand); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the genre of the arrangement (optional; default: clean electronic that suits the tone).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the product cut out, PNG with transparency, two angles, or a GLB model (required).
  - `brand/` — the logo and the fonts; `brand/sound/` the brand's own sound or sonic logo, if it has one.
  - `proof.txt` — the facts the spot may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet (camera arrival and instrument entry per station).
2. `{{SLUG}}_spec-ad_16s_1920x1080.mp4` and the same spot composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
3. `{{SLUG}}_spec-ad_16s_preview_960x540.mp4` — the half-size preview you reviewed.
4. A poster PNG per format, from the hero frame.
5. The mix as WAV and its stems (drums, bass, music, effects); the saved EffectCraft project and SoundCraft session.
6. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the product cut-out or model is missing, stop here and list what is needed: never use stock or generated imagery in place of the product.
2. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
3. Write the arrangement first, as a cue sheet: which instrument enters on which station frame.
4. Build the 16:9 master in EffectCraft: the wave from shape layers, the depth layers, the camera path, the text.
5. Compose the music in SoundCraft on the same grid, a marker on every station, each part entering on its frame.
6. Render the preview, review it against **Checks**, fix what fails.
7. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 480 frames (16.0 s), 180° shutter, a 3D camera with depth of field.
- 112.5 BPM = 16 frames per beat, 30 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | One line | 5 | f0–79 | 0.0–2.67 | A thin `{{ACCENT_COLOR}}` line on a dark background, the camera gliding alongside it from f0. `{{HOOK}}`. Sound: the kick alone. |
| 2 | Bass | 7 | f80–191 | 2.67–6.4 | The wave swells, large slow shapes far away (2,000–3,000 px behind). `{{TENSION_LINE}}`. Sound: the bass enters on f80. On f176–191 the wave flattens into a straight line and the music drops out; only the camera keeps moving. |
| 3 | Reveal ★ | 8 | f192–319 | 6.4–10.67 | The product rises out of the line on f192, a glow behind it; the product name on f208. A planned rack focus to `{{DETAIL}}` on f256, back on f288. Sound: the impact, the pad and the lead on f192. The hero frame. |
| 4 | Details | 5 | f320–399 | 10.67–13.33 | Small sparks close to the lens (the high frequencies); two facts from `proof.txt` on f320 and f352. Sound: hats and a pluck enter on f320. |
| 5 | End card | 5 | f400–479 | 13.33–16.0 | The line closes into a circle around the logo (f416), `{{CTA}}` and `{{URL}}` on f432; the last chord ends exactly on f479, where the camera comes to rest. |

The beats add up to 30 (5 + 7 + 8 + 5 + 5) and the frames to 480.

Camera: mostly lateral (time flows), one push into depth from station 2 to 3 (f170–200, velocity peak near f186); a 1° roll follows the crest of the wave.

## Sound

- The same 112.5 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`; the arrangement builds station by station as in the table, each part entering on its station's first frame (seconds = frame ÷ 30).
- A whoosh on the push, its peak within 2 frames of the measured velocity peak; it is the only sound in the drop-out.
- With a brand sound in `brand/sound/`, load it into the sampler and close the end card on it.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP; the stems as listed in **Deliverables**.

## Craft rules

- The picture is the music: nothing enters the arrangement without a visible change in the wave, and nothing changes in the wave without a sound.
- Every frame has a near, a mid and a far layer; the background is a 2D gradient from `{{PRIMARY_COLOR}}` or a dark brand color, never blurred.
- Headlines in `{{HEADLINE_FONT}}`, body in `{{BODY_FONT}}`, one accent word per station.
- The product, its name and the logo are real assets placed in the app, never generated; no third-party marks (codec, assistant or platform logos) unless they are in the material with permission.
- Audio claims (noise cancelling, battery life, drivers) only as `proof.txt` states them.
- Each format is composed, not cropped: in 9:16 the wave runs vertically or the product sits in the upper third, nothing in the bottom 20 %.

## Checks

- For every station, the cue sheet's camera arrival frame and instrument entry frame are the same (difference 0), checked against the SoundCraft markers and the measured camera keys.
- The camera's velocity, measured frame by frame: never 0 before f479.
- The whoosh within 2 frames of the measured peak; the music silent on f176–191 apart from it.
- Frames saved at every arrival, departure and the velocity peak, and on f256 (rack focus), looked at side by side.
- Text legible at phone size (a frame rendered 360 px wide).
- Measured loudness and true peak of the mix; every fact found in `proof.txt`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peak, whoosh offset, loudness.
