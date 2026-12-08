---
name: Conference or event opener (24 s, big screen)
category: Spec ad
description: A 24 s one-take opener for a conference or event: the date, the theme, the speakers and a countdown to the logo, for the stage screen before the first speaker, with social versions that end on the date and the ticket link. Built in EffectCraft and SoundCraft.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 24 s one-take opener for `{{EVENT}}` in EffectCraft, with its music in SoundCraft: the camera passes between the digits of the date, through the theme and past the speakers, flies through a countdown and lands on the event's logo. It plays on the stage screen before the first speaker; the same world gives the social announcement. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{EVENT}}` — the event's name, as on its material (required).
- `{{EVENT_DATE}}` — the date, written as the event writes it (required; from the material).
- `{{EVENT_PLACE}}` — the city or venue (required; from the material).
- `{{EVENT_THEME}}` — the theme or tagline (optional; default: from the material, or left out).
- `{{BRAND}}` — the organiser (optional).
- `{{CTA}}` and `{{URL}}` — the ticket or registration line and address for the social versions (`{{URL}}` only from the material).
- `{{SCREEN_RESOLUTION}}` — the stage screen's pixel size (optional; default: 1920×1080).
- `{{TONE}}` — three words (optional; default: from the identity); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from the event's identity in `brand/`.
- `{{MUSIC_STYLE}}` — the score (optional; default: a cinematic build).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the event).
- Material in `{{MATERIAL_FOLDER}}`:
  - `brand/` — the event logo (SVG), the fonts and the colors (required).
  - `speakers/` — up to four speaker photos cut out (PNG), with their consent, and `speakers.txt` with each name and title spelled exactly (optional; without them station 3 shows the programme's topics from the material).
  - `venue.txt` — the stage screen's resolution and frame rate, if known.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. `{{SLUG}}_opener_24s_1920x1080.mp4` and, when the screen is another size, `{{SLUG}}_opener_24s_<w>x<h>.mp4` at `{{SCREEN_RESOLUTION}}`, composed for it.
3. The announcement composed for `_1080x1920`, `_1080x1080` and `_1080x1350`, ending on `{{EVENT_DATE}}`, `{{EVENT_PLACE}}` and `{{URL}}` instead of the countdown.
4. `{{SLUG}}_opener_24s_preview_960x540.mp4` — the half-size preview you reviewed.
5. A full-resolution PNG of the last frame (the stage holding slide) and a poster PNG per social format.
6. The mix as WAV and its stems (for the venue's sound technician); the saved EffectCraft project and SoundCraft session.
7. `review.md` — the checks below with their results; `handoff.md` — a test on the real stage screen and its sound system before the event.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the date, the place or the logo is missing, stop here and list what is needed.
2. Set station 3 for the number of speakers (below); lay out the stations on the beat grid and derive every frame number from the beats.
3. Build the 16:9 master in EffectCraft: the date digits as 3D layers, the theme, the speaker panels, the countdown digits, the logo.
4. Score it in SoundCraft on the same grid, with a marker on every station.
5. Render the preview, review it against **Checks**, fix what fails.
6. Compose the stage-screen version (when it differs) and the three social versions each on its own; render them, the holding slide and the posters; write `review.md` and `handoff.md`.

## Format

- 1920×1080 master, 30 fps, exactly 720 frames (24.0 s), 180° shutter, a 3D camera with depth of field.
- 100 BPM = 18 frames per beat, 40 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Date | 6 | f0–107 | 0.0–3.6 | The digits of `{{EVENT_DATE}}` as large 3D layers; the camera passes between them from f0. |
| 2 | Theme | 6 | f108–215 | 3.6–7.2 | `{{EVENT_THEME}}`, surrounded by shapes from the visual identity. |
| 3 | Speakers | 8 | f216–359 | 7.2–12.0 | The speakers as panels in depth, the camera gliding past them, name and title under each. Four speakers: 2 beats each (f216, f252, f288, f324); three: 3, 3 and 2 beats (f216, f270, f324); two: 4 beats each (f216, f288). |
| 4 | Countdown | 12 | f360–575 | 12.0–19.2 | "3" on f360, "2" on f432, "1" on f504, 4 beats each; the camera flies through each digit (a push into depth, the peak in the middle of each digit); each digit fades out 8 frames before the lens. |
| 5 | Logo ★ | 8 | f576–719 | 19.2–24.0 | The logo lands on f576 with the impact; `{{EVENT_THEME}}` or `{{EVENT_PLACE}}` under it on f612; the camera comes to rest on f719 and holds: the last frame is the holding slide. |

The beats add up to 40 (6 + 6 + 8 + 12 + 8) and the frames to 720.

## Sound

- The same 100 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A tom on each countdown digit; a riser f504–575 with half a beat of silence at its end (f567–575); the impact and the loudest part on f576; the last chord rings out to f719.
- Mix the social versions to −14 LUFS integrated, true peak at most −1 dBTP; give the stage version the same mix and the stems, so the technician can set the level in the hall.

## Craft rules

- Names and titles letter for letter as in `speakers.txt`; a speaker appears only with their consent.
- On the big screen no text closer than 5 % to the edge; type large enough to read from the back of the hall (headlines at least 6 % of the screen height).
- The countdown digits and the date in `{{HEADLINE_FONT}}` with tabular figures; body in `{{BODY_FONT}}`.
- The last frame is a clean holding slide: the logo and one line, nothing moving that would look frozen.
- Each format is composed, not cropped: the social versions replace the countdown with the date, the place and `{{URL}}`; in 9:16 nothing in the bottom 20 %.

## Checks

- The camera's velocity, measured frame by frame: never 0 before f719.
- Frames saved at every arrival, departure and every pass through a countdown digit, looked at side by side.
- Names and titles compared with `speakers.txt` letter by letter; the date and the place compared with the material.
- No text inside 5 % of the edge on the stage version; text legible at phone size in the social versions (a frame rendered 360 px wide).
- The riser and the silence end on f575; the impact on f576.
- Measured loudness and true peak of the mix; the stems sum to the mix.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: version, size, length, file, loudness.
