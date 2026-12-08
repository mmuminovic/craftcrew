---
name: Real estate, from map to living room (20 s)
category: Spec ad
description: A 20 s one-take spot for a home for sale or rent, a new building or an agency: the camera descends from the neighbourhood map, pushes through the facade into the home and out to the view, built from real photos split into parallax layers. Built in PhotoCraft, EffectCraft and SoundCraft, in four aspect ratios.
skills: spec-ad, music-for-video, typography, social-formats
plan_first: false
---
Build a 20 s one-take spec ad for `{{PRODUCT}}`, offered by `{{BRAND}}`, in EffectCraft from real photos layered in PhotoCraft, with its music in SoundCraft: the camera descends from a stylised map of the neighbourhood, pushes through the facade into the main room and moves out to the view. Use the spec-ad skill, with music-for-video, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — the property or the development, as the listing names it (required).
- `{{BRAND}}` — the agency or developer (required).
- `{{LOCATION}}` — the neighbourhood or street, as the listing states it (required; from the material).
- `{{AUDIENCE}}` — who the spot is for, described by what they need from a home (optional; default: from the listing).
- `{{HOOK}}` — a short line about the location (optional; default: written from `facts.txt`, such as a distance it states).
- `{{BENEFIT}}` — the line on the view station (optional; default: written from the photos).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address or phone number (only from the material).
- `{{MARKET}}` — where it is offered: sets the units and the way figures are written (default: from the listing).
- `{{TONE}}` — three words (optional; default: calm, bright, welcoming); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the score (optional; default: calm ambient with a bright piano).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the property).
- Material in `{{MATERIAL_FOLDER}}`:
  - `photos/` — real photos of the facade, the main room, the kitchen and the terrace or view, landscape, high resolution, ideally from the same height and in the same light (required).
  - `plan/` — the floor plan as PNG or SVG (optional).
  - `facts.txt` — floor area, rooms, floor, price, availability, distances, each as the listing states it (required for any figure).
  - `brand/` — the logo, the fonts and the colors.

## Deliverables

1. `brief.md` — the filled brief, the station table with frame numbers and the cue sheet.
2. A contact sheet of each photo's layers (foreground, room, background) as PNG, and the layered PhotoCraft files.
3. `{{SLUG}}_spec-ad_20s_1920x1080.mp4` and the same spot composed for `_1080x1920`, `_1080x1080` and `_1080x1350`.
4. `{{SLUG}}_spec-ad_20s_preview_960x540.mp4` — the half-size preview you reviewed.
5. A poster PNG per format, from the hero frame (station 3).
6. The mix as WAV and its stems; the saved EffectCraft project and SoundCraft session.
7. `review.md` — the checks below with their results, and the source and license of every downloaded sound.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the photos of the facade and the main room are missing, stop here and list what is needed: never use stock or generated imagery for the property.
2. In PhotoCraft, split each photo into three depth layers: mask the foreground (furniture, railing) onto its own layer and repaint the area behind it; never stretch or warp a photo. Save the contact sheet.
3. Lay out the stations on the beat grid (below) and derive every frame number from the beats.
4. Build the 16:9 master in EffectCraft: the map from shapes, the photo layers at their depths, the camera path, the text.
5. Score it in SoundCraft on the same grid, with a marker on every station; the terrace atmosphere from a free-to-use sound library (source and license in `review.md`).
6. Render the preview, review it against **Checks**, fix what fails.
7. Compose the other three formats each on its own, render all four and the posters, write `review.md`.

## Format

- 1920×1080 master, 30 fps, exactly 600 frames (20.0 s), 180° shutter, a 3D camera with depth of field.
- 90 BPM = 20 frames per beat, 30 beats.

## Stations

| # | Station | Beats | Frames | Seconds | What happens |
|---|---|---|---|---|---|
| 1 | Neighbourhood | 5 | f0–99 | 0.0–3.33 | A stylised line map of the neighbourhood drawn from shapes; the camera descends toward a pin. `{{HOOK}}`. |
| 2 | Facade | 6 | f100–219 | 3.33–7.33 | The facade photo in three depth layers; `{{PRODUCT}}`. A push through a window or the door, 3,500 px, f200–240, velocity peak near f220. |
| 3 | Main room ★ | 7 | f220–359 | 7.33–12.0 | The furniture near, the room in the middle, the window far. Two figures from `facts.txt` on f240 and f280 (such as the floor area and the rooms). The hero frame. |
| 4 | View | 6 | f360–479 | 12.0–16.0 | Lateral to the terrace or window, the view far away; `{{BENEFIT}}`. |
| 5 | End card | 6 | f480–599 | 16.0–20.0 | A pull back; the floor plan as a small layer when there is one, the logo, `{{CTA}}` and `{{URL}}`; the camera comes to rest on f599 only. |

The beats add up to 30 (5 + 6 + 7 + 6 + 6) and the frames to 600.

## Sound

- The same 90 BPM grid with a marker at every station; `{{MUSIC_STYLE}}`.
- A soft impact on entering the home (f220); a whoosh on the measured velocity peak of the push (at most 2 frames off); a quiet outdoor atmosphere on the view station; the last chord rings out to f599.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## Craft rules

- Every figure (area, rooms, floor, price, distance, availability) exactly as in `facts.txt`, with the units of `{{MARKET}}`; no figure, no line; no price unless it is there.
- No superlatives or promises ("best", "unique", "a sure investment"); describe the home, never the kind of person who should live there.
- The map is drawn from simple shapes, not copied from a map service; street and place names only from the material.
- Photos are never stretched or distorted; the parallax comes from layers, not from warping.
- Headlines in `{{HEADLINE_FONT}}`, figures in tabular figures, body in `{{BODY_FONT}}`.
- Each format is composed, not cropped: in 9:16 the room fills the frame and the figures sit above the bottom 20 %.

## Checks

- Each photo's layers on the contact sheet: no stretched edge, no visible hole behind a moved foreground.
- The camera's velocity, measured frame by frame: never 0 before f599.
- Frames saved at every arrival, departure and the push's peak, looked at side by side.
- Every figure compared with `facts.txt`; no superlative anywhere.
- Text legible at phone size (a frame rendered 360 px wide).
- Measured loudness and true peak of the mix; every downloaded sound with its source and license.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, measured peak, whoosh offset, loudness.
