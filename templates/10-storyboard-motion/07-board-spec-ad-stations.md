---
name: Station sheet for a spec ad (one continuous camera move)
category: Storyboard & motion
description: Pick when you want a premium "one-shot" spot through a 2.5D world, like a big TV commercial, and need the stations, beat grid and layer list planned before building. 20–30 s.
skills: spec-ad, storyboard, music-for-video
plan_first: false
generator: true
---
Plan a spec ad for {{PRODUCT}} as one continuous camera move through a 2.5D world in EffectCraft. For now only the plan and the station sheet, no building.

## Idea

World: {{e.g. a morning kitchen that turns into a coffee field / a city made of paper / a night sky over Sarajevo in brand colors}}

Stations (4–7), each one place with one idea and at most one line of text:

1. {{HOOK — the problem}}
2. {{...}}
3. {{PRODUCT REVEAL}}
4. {{PROOF — a true claim only: {{CLAIM}}}}
5. {{END CARD + CTA}}

## Grid

A tempo whose beat is a whole number of frames (e.g. 120 BPM at 30 fps = 15 frames, or 100 BPM = 18 frames). Every station, camera key, word, hit and music change sits on a beat, written down before building.

## What I need

1. stations.md: for every station the arrival and departure beat, the text, what is near / middle / far (depth in every shot), how the camera arrives (glide, whip) and where the speed peaks (that is where the whoosh goes).
2. A sheet in FigCraft: one column per station (the station frame + a small top-down sketch of the camera path), with the beats and text below.
3. A list of the layers I need to generate (backgrounds, midground, foreground) with prompts for my image tool, each layer separately and with empty space where the other layer goes.
4. The camera never stands dead between stations and never flies through empty space; it stops only on the last frame.

Stop after stations.md and the sheet.

## Going further

- Give the agent one reference (a frame from a commercial you like) for the look of the world, not for content.
- Generate the layers with the same light and the same palette. The agent will write the light direction into the prompts so the layers match.
- Ask for a half-resolution preview first, and only then the final in four formats (16:9 master + 9:16, 1:1, 4:5).
