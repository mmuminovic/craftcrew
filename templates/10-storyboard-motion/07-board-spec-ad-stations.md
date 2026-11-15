---
name: Station sheet for a spec ad (one continuous camera move)
category: Storyboard & motion
description: Plans a premium one-take spot of 20–30 s through a layered 2.5D world before anything is built: the first message delivers the stations on a beat grid with frame numbers for review, then a station sheet in FigCraft, then the layer prompts the user generates in their own AI image tool. The build in EffectCraft is a later job.
skills: spec-ad, storyboard, music-for-video
plan_first: true
generator: true
---
Plan a `{{LENGTH}}` spec ad for `{{PRODUCT}}` by `{{BRAND}}` as one continuous camera move through the 2.5D world `{{WORLD}}`, to be built later in EffectCraft: four to seven stations on a beat grid, a station sheet in FigCraft, and prompts for every layer the user generates in their own AI image tool. Use the spec-ad skill for stations, depth and camera, storyboard for the sheet and approval gate, and music-for-video for the beat grid.

## Inputs

- `{{PRODUCT}}` — what is advertised, as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{WORLD}}` — the place the camera travels through and how it changes on the way (optional; default: proposed from the brand and marked ASSUMPTION).
- `{{HOOK}}` — the opening problem or question, two to four words (optional; default: written from the key message).
- `{{KEY_MESSAGE}}` — the one idea of the spot (optional; default: the main benefit in the material).
- `{{CTA}}` and `{{URL}}` — the end card (`{{URL}}` only from the material).
- `{{LENGTH}}` — 20, 25 or 30 s (default 20 s).
- `{{BPM}}` — the tempo (optional; default 120 BPM; at 30 fps it must give a whole number of frames per beat: 90, 100, 120 or 150 BPM give 20, 18, 15 or 12 frames).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` (never guessed when the brand has them).
- `{{LANGUAGE}}` — of the on-screen text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the product cut out, PNG with transparency (required for the reveal station).
  - `brand/` — logo and fonts; `reference/` — one frame whose look the user likes (for the look only, never the content).
  - `proof.txt` — the facts a proof station may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `stations.md` — the beat grid and, per station: arrival and departure beat and frame, the line of text, near / mid / far layers, how the camera arrives (glide, push, whip), the transition's velocity peak (where the whoosh goes); the cue sheet for the score.
3. `{{SLUG}}_stations.figcraft` and `storyboard/{{SLUG}}_stations-v1.png` / `.pdf` — one column per station: the station frame, a small top-down sketch of the camera path, beats and text underneath.
4. `prompts.md` — one prompt per layer (backgrounds, mid layers, foreground elements), each generated separately with empty space where the other layers go, all with the same light direction and palette.
5. `handoff.md` — which layers to generate, with which prompt, at what size, where to put them (`{{MATERIAL_FOLDER}}/layers/`); then the later job: the build in EffectCraft, a half-resolution preview first, the final in 16:9, 9:16, 1:1 and 4:5.

## Phases

1. **Stations and grid** — `brief.md` and `stations.md`: the stations on the beat grid with every frame number derived from the beats, the depth of each, the camera path and the cue sheet; review: the idea per station, the grid and the sums.
2. **Station sheet** — the sheet in FigCraft, exported as PNG and PDF; review: the flow from station to station, the text, the camera path.
3. **Layer prompts** — `prompts.md` with every layer and `handoff.md`; review: the layer list and the prompts before anything is generated.

If the product cut-out is missing, stop after phase 1 and list it: the product is never generated.

## Beat grid

- 30 fps; frames per beat = 1,800 ÷ `{{BPM}}`; total beats = `{{LENGTH}}` × `{{BPM}}` ÷ 60 (20 s at 120 BPM: 40 beats, 600 frames). The total must be a whole number of beats too: 20 s works with 90, 120 or 150 BPM, 25 s with 120 BPM, 30 s with any of the four.
- Every station, camera key, word, hit and music change sits on a beat, written in `stations.md` before any building.
- Default stations (four to seven in all): hook, tension, the reveal of the product, proof (only with facts from `proof.txt`), end card with `{{CTA}}`. The reveal gets the most beats; the end card at least four.

## Craft rules

- One idea per station and at most one line of text; the whole spot says `{{KEY_MESSAGE}}`.
- Depth in every frame: a near, a mid and a far layer; the background a 2D gradient from `{{PRIMARY_COLOR}}` or a dark brand color.
- The camera never stands still between stations and never flies through empty space; it comes to rest only on the last frame.
- Transitions have one velocity peak each, written as a frame; the whoosh lands there in the score.
- Text, logo and the product are real assets placed in the app, never generated; layer prompts ask for no text, no logo, no product.
- Every layer prompt names the same light direction and palette, so the layers match.
- Facts only from `proof.txt`; no fact, no proof station.

## Checks

- The stations' beats add up to the total beats and their frames to `{{LENGTH}}` × 30 (both sums written in `stations.md`); frames per beat is a whole number.
- Every frame number in `stations.md` is a multiple of the frames per beat, or a stated half beat.
- Every station has near, mid and far named; every transition has a velocity peak frame.
- `app_screenshot` of the sheet: one column per station, beats and text readable.
- Every layer in `prompts.md` has its size, its empty area and the shared light direction.
