---
name: App launch through a metaphor world (20 s, one-take)
category: Spec ad
description: A new app that should sell a feeling (order, calm, focus) rather than a feature list; the world is built from a metaphor of the problem and real screens appear only once it is set up.
skills: spec-ad, music-for-video, voice-over
plan_first: false
---
Use the spec-ad and music-for-video skills. Build a 20 s one-take spec ad in EffectCraft for the app {{APP}}. The idea: the world is made from a metaphor of the problem ({{METAPHOR}}, e.g. scattered slips of paper, tangled threads, empty calendars), and the app puts it in order as the camera passes through.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `screenshots/` real app screens, PNG ({{WIDTH}}x{{HEIGHT}}), at least the 3 key ones: {{SCREEN_1}}, {{SCREEN_2}}, {{SCREEN_3}}
- `brand/` app-icon.png (transparent), logo, fonts

Colors: {{COLORS}}. Font: {{FONT}}. UI is never invented: if a screen is missing, tell me.

=== FORMAT ===

1920x1080 master, 30 fps, 600 frames (20.0 s). Tempo 90 BPM = 20 frames per beat, 30 beats.

=== STATIONS ===

1) HOOK 4 beats, f0–79 (0–2.67 s): the camera is already gliding through a cloud of {{METAPHOR}} (near, mid, far). Text: "{{HOOK_LINE}}" (3–6 words), first word on f0.
   Transition: lateral 2,800 px, f60–100 (2 beats).
2) PROBLEM 5 beats, f80–179 (2.67–6.0 s): the metaphor is at its densest, "{{PROBLEM}}". On f160 the elements begin to line up into order (the first sign of the turn).
   Transition: push into depth, 4,000 px, through the aligned elements, f150–200 (2.5 beats), peak ~f175.
3) REVEAL 8 beats, f180–339 (6.0–11.33 s): the app icon in the center (lands on f200), the metaphor's elements arranged into a grid around it. Text "{{APP}}" on f220, subtitle "{{PROMISE}}" on f240.
4) SCREENS 9 beats, f340–519 (11.33–17.33 s): three screens as floating panels with rounded corners, staggered in depth; the camera glides from one to the next (3 beats per screen: f340, f400, f460). Under each, one benefit of up to 5 words: {{BENEFIT_1}} / {{BENEFIT_2}} / {{BENEFIT_3}}.
5) END CARD 4 beats, f520–599 (17.33–20.0 s): pull back, icon + "{{CTA}}" (e.g. "Download free"), store badges only if I have them in brand/. The camera comes to rest only on f599.

=== CAMERA ===

Lateral means "meanwhile", into depth means "inside", back means "the bigger picture". Drift 1–2 px per frame on stations, glide 30–60, whip 90–160. Linear path, no overshoot. Focus on the station plane; rack focus only as a planned event.

=== SOUND ===

music-for-video, 90 BPM, style {{MUSIC_STYLE}} (e.g. lo-fi that turns into a clean, bright groove at the reveal: chaos in the sound, then order). A pop for each element that snaps into line (sparse, 12–18 dB below the impact), a whoosh on the peak of every transition, impact on f200.
Voice-over: {{YES_NO}}. If yes, the voice-over skill, one line per station, recorded before the music, never over the impact.

=== DELIVERY ===

spot.md (stations, cue sheet, fonts), then stop. Then a 960x540 preview with a rough mix. After approval, 4 formats: {{CAMPAIGN}}_spec-ad_20s_<w>x<h>.mp4, a poster per format (the frame with the icon and the grid), mix WAV, projects.

Check: a contact sheet of every arrival and every transition peak; screens sharp and legible in 9:16 at phone size; no layer flies across the lens.

### AI generator prompt

*Metaphor elements:*

```text
Key frame (reference: none, element sheet): A set of 12 isolated paper notes and sticky notes in soft pastel tones matching {{COLORS}}, each slightly curled, floating, photographed straight-on on a plain neutral background for easy cut-out, soft diffused studio light, gentle contact shadows, realistic paper texture. No text, no writing, no numbers, no logos on any note. High resolution, sharp edges.
```

## Going further

- Supply a screen recording of the main flow instead of PNGs: in station 4 the screen can "live".
- Ask for two metaphors (e.g. "threads" and "paper slips") as spot.md only, and choose before the build.
- Add the app's own sound logo to brand/ so the end card closes on it.
