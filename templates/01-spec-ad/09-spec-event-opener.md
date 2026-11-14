---
name: Conference or event opener (24 s, big screen)
category: Spec ad
description: A stage opener before the first speaker, an event announcement on social, or a countdown; the same one-take world serves the LED screen and the social teaser.
skills: spec-ad, music-for-video, social-formats
plan_first: false
---
Use the spec-ad and music-for-video skills. Build a 24 s one-take opener for the event {{EVENT}} ({{DATE}}, {{CITY}}). It plays on the stage screen before the first speaker, and the same scene goes to social as the announcement.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `brand/` event logo (SVG), fonts, colors {{COLORS}}
- `speakers/` speaker photos cut out (PNG), with permission, and speakers.txt (name and title spelled exactly)
- `venue.txt` the LED screen resolution ({{SCREEN_RESOLUTION}}), if it is not 1920x1080

=== FORMAT ===

Master 1920x1080 (if the screen differs, also build a {{SCREEN_RESOLUTION}} version from the same world), 30 fps, 720 frames. Tempo 100 BPM = 18 f/beat, 40 beats.

=== STATIONS ===

1) DATE 6 beats, f0–107 (0–3.6 s): the digits of the date {{DATE}} as large 3D layers, the camera passes between the digits.
2) THEME 6 beats, f108–215 (3.6–7.2 s): "{{EVENT_THEME}}", surrounded by abstract shapes from the visual identity.
3) SPEAKERS 8 beats, f216–359 (7.2–12.0 s): 4 speakers as panels in depth, the camera glides past them, 2 beats each (f216, f252, f288, f324), name + title below.
4) COUNTDOWN 12 beats, f360–575 (12.0–19.2 s): "3" on f360, "2" on f432, "1" on f504; the camera flies through each digit (push into depth, peak in the middle of each digit). The digits fade out 8 frames before the lens.
5) LOGO ★ 8 beats, f576–719 (19.2–24.0 s): the event logo lands on f576, impact; "{{SLOGAN}}" f612; the camera stops on f719 and holds (the last frame is also the stage holding slide).

=== SOUND ===

music-for-video, cinematic build 100 BPM: toms on every hit of the countdown, a riser f504–575 that stops on f576, half a beat of silence f567–575, impact and the loudest part on f576. The last chord rings out to f719.
Mix for social around −14 LUFS; for the hall, also prepare stems so the technician can set the level.

=== DELIVERY ===

spot.md → stop. Preview → stop. Finals: {{EVENT}}_opener_24s_1920x1080.mp4 (+ the LED screen version), 9:16, 1:1, 4:5 for the announcement (in these, instead of "3-2-1" at the end: "{{DATE}} · {{CITY}} · {{TICKETS_URL}}"), a full-resolution PNG of the last frame (the holding slide), mix, stems, projects.

Check: speaker names and titles letter for letter as in speakers.txt; on the big screen no text closer than 5% to the edge.

## Going further

- Send short video portraits of the speakers (3 s, looking into the camera): in station 3 the panels can be alive.
- Knob: for a large hall, 90 BPM and a longer logo station (12 beats) feel more "epic".
- After the event, ask for a recap (see the event recap template in the Promo video category).
