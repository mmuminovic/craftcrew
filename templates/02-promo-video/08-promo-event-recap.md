---
name: Event recap from real footage (30 s + 60 s, 16:9 + 9:16)
category: Promo video
description: A recap of a conference, concert, fair or meetup cut in FilmCraft from the event's real footage ("this is what you missed, come next time"), with real numbers, stage quotes and a thank-you to partners; 30 s and 60 s in 16:9 and a 30 s in 9:16, music from SoundCraft.
skills: promo-video, music-for-video, social-formats, typography
plan_first: false
---
Cut a recap of `{{EVENT}}`, organized by `{{BRAND}}`, from the event's own footage in FilmCraft: a 30 s and a 60 s cut in 16:9 and the 30 s composed again in 9:16, cut on the beat of music made in SoundCraft first, with real numbers and stage quotes. It says "this is what you missed" and invites to the next one. Use the promo-video skill with music-for-video, social-formats and typography.

## Inputs

- `{{EVENT}}` — the event's name as it is written (required).
- `{{BRAND}}` — the organizer (required).
- `{{NEXT_EVENT}}` — the next edition's date or place (optional; only from the material).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address.
- `{{HOOK}}` — the first line on screen (optional; default: the best of the candidates, often a number from `facts.txt`).
- `{{TONE}}` — three words (optional; default: from the event's brand).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`.
- `{{LANGUAGE}}` — of the text and captions (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the event).
- Material in `{{MATERIAL_FOLDER}}`:
  - `footage/` — the event's footage, any orientation and frame rate (required).
  - `audio/` — 1–2 clean stage quotes (optional; needed for the 60 s quotes).
  - `facts.txt` — attendees, speakers, hours of program, each with its source.
  - `consents.txt` — whose faces may be shown in close-up, or the organizer's statement on filming.
  - `brand/` — the event's logo and fonts; `partners/` — partner logos with permission to use them.

## Deliverables

1. `brief.md` — the filled brief, the hook candidates with scores, the shot list (beat, frames, source file, in and out point) for both cuts.
2. `{{SLUG}}_youtube_recap_30s_1920x1080.mp4`, `{{SLUG}}_youtube_recap_60s_1920x1080.mp4`, `{{SLUG}}_instagram-reel_recap_30s_1080x1920.mp4`.
3. A half-size preview of the 30 s cut, a poster PNG per file, captions as `.srt`, the music as WAV, the saved FilmCraft project and SoundCraft session.
4. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there is no event footage, stop here and list what is needed: stock never stands in for the event.
2. Log the footage: the strongest moment (applause, a packed room, a peak on stage), the speakers, the details. Write at least five hooks, score them as the promo-video skill does, keep the best.
3. Make the music in SoundCraft first and lock it; cut both 16:9 cuts on its beats (below).
4. Transcribe and caption the stage quotes; add the partners' logos only from `partners/`.
5. Render the 30 s preview, review against **Checks**, fix. Compose the 9:16 sequence for itself, render all, write `review.md`.

## Format

- 30 fps output; 30 s = 900 frames, 60 s = 1800 frames. Clips shot at 60 fps or more give the slow motion; slower clips play at real speed.
- 120 BPM = 15 frames per beat; every cut on a beat.

## Beats

30 s:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–89 | 0.0–3.0 | The strongest moment on f0, `{{HOOK}}` on screen. |
| 2 | Pace | f90–179 | 3.0–6.0 | Six cuts of one beat each. |
| 3 | Speaker | f180–269 | 6.0–9.0 | One longer shot on a speaker, a number from `facts.txt` counting up. |
| 4 | Montage | f270–689 | 9.0–23.0 | Cuts of 1–2 beats; a re-hook every 4–5 s (a number, a stage line, a change of angle); a speed ramp on the strongest moment. |
| 5 | Peak | f690–809 | 23.0–27.0 | The room at its loudest. |
| 6 | End card | f810–899 | 27.0–30.0 | `{{NEXT_EVENT}}` when known, else `{{CTA}}`; logo, `{{URL}}`. |

The frames add up to 900 (90 + 90 + 90 + 420 + 120 + 90).

60 s:

| # | Beat | Frames | Seconds | What happens |
|---|---|---|---|---|
| 1 | Hook | f0–89 | 0.0–3.0 | As in the 30 s cut. |
| 2 | Pace | f90–179 | 3.0–6.0 | Six cuts of one beat. |
| 3 | Quote 1 | f180–419 | 6.0–14.0 | A stage quote from `audio/`, captioned; a shorter quote gives its rest to the montage. |
| 4 | Montage | f420–899 | 14.0–30.0 | Cuts of 1–2 beats, a re-hook every 4–5 s. |
| 5 | Quote 2 | f900–1139 | 30.0–38.0 | The second quote, captioned. |
| 6 | Montage | f1140–1499 | 38.0–50.0 | The program's range: sessions, people, details. |
| 7 | Partners | f1500–1619 | 50.0–54.0 | The partners' logos from `partners/`. |
| 8 | Peak | f1620–1709 | 54.0–57.0 | The room at its loudest. |
| 9 | End card | f1710–1799 | 57.0–60.0 | As in the 30 s cut. |

The frames add up to 1800 (90 + 90 + 240 + 480 + 240 + 360 + 120 + 90 + 90).

## Sound

- The music leads the cut; the event's own sound (applause, a laugh, a line from stage) comes up through it at the peaks.
- A stage performance's music only when the user has the rights to it; otherwise the bed made in SoundCraft.
- Stage quotes clearly above the music; mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Fast cuts in the first 6 s, one longer shot to breathe, a re-hook every 4–5 s, one speed ramp, not five.
- Recognizable faces in close-up only as `consents.txt` allows; otherwise wide shots or from behind.
- Numbers exactly as in `facts.txt`; partner names and logos only from `partners/`, spelled as they spell them.
- The 9:16 is reframed shot by shot (the face or the action centered); a horizontal shot with no room goes over a blurred, enlarged copy of itself.

## Checks

- Exact frame counts (900, 1800, 900).
- Every cut on a beat (frame numbers divisible by 15).
- Every number compared with `facts.txt`; every partner logo traced to `partners/`; every close-up face covered by `consents.txt`.
- Captions match the quotes word for word; no fallback font; text readable at phone size.
- Measured loudness and true peak.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, format, file, frames, poster, loudness.
