---
name: Brand manifesto in typography (30 s, one-take)
category: Spec ad
description: An anniversary, rebrand or values campaign; the world is pure typography and one manifesto is read phrase by phrase as the camera dollies forward.
skills: spec-ad, voice-over, typography, music-for-video
plan_first: false
---
Use the spec-ad, voice-over, typography and music-for-video skills. Build a 30 s brand manifesto for {{BRAND}}. The world is made only of the letters and words of the manifesto, placed in depth; the camera moves forward the whole time (one long dolly), and every station is one phrase.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `manifesto.txt` the manifesto text (at most 6 short phrases, up to 40 words in total), approved by the brand
- `brand/` logo, display font {{DISPLAY_FONT}}, body font {{BODY_FONT}}, colors {{COLORS}}

No photos: everything is words, lines and light.

=== FORMAT ===

1920x1080, 30 fps, 900 frames. Tempo 90 BPM = 20 f/beat, 45 beats.

=== STATIONS (each = one phrase; near: large letters passing by, mid: the phrase, far: faded large words) ===

1) "{{PHRASE_1}}" 7 beats, f0–139 (0–4.67 s)
2) "{{PHRASE_2}}" 8 beats, f140–299 (4.67–10.0 s)
3) "{{PHRASE_3}}" 8 beats, f300–459 (10.0–15.33 s)
4) "{{PHRASE_4}}" 8 beats, f460–619 (15.33–20.67 s)
5) TURN "{{PHRASE_5}}" 7 beats, f620–759 (20.67–25.33 s): the color flips (dark background into {{ACCENT_COLOR}}), and for the first time the camera changes direction (3° yaw).
6) END CARD "{{PHRASE_6}}" + logo 7 beats, f760–899 (25.33–30.0 s): logo f780, the camera stops on f899.

Transitions: each 2 beats, through the letters of the next phrase; letters close to the lens fade out before the camera passes.

=== TYPOGRAPHY ===

Display font with tight tracking, one accent word per phrase ({{ACCENT_COLOR}} or a heavier weight), two font families at most. Words enter word by word on the beat (6-frame blur-in). Check that no font has been swapped for a fallback.

=== VOICE-OVER ===

The voice-over skill: voice {{VOICE}} (e.g. warm, mature), {{LANGUAGE}}. Each phrase is one clip, recorded before the music, placed at the start of its station + 0.3 s. The on-screen text does not repeat the voice word for word if the phrase has more than 7 words (a shorter form on screen).

=== SOUND ===

music-for-video, cinematic build 90 BPM, piano in stations 1–2, strings from 3, full power on station 5 (f620), the last chord to f899. A quiet whoosh on every transition.

=== DELIVERY ===

spot.md + vo-script.md → stop. The first voice line → stop. Preview → stop. Finals in 4 formats (in 9:16 break the phrases into 2–3 lines, larger font), posters from station 5, mix, subtitles, projects.

Check: every phrase stays on screen for at least 0.3 s per word + 0.5 s; no word cut off in 9:16.

## Going further

- Give a short manifesto (up to 40 words): a longer text kills the rhythm.
- Knob: no voice, only music and text. The stations may then be shorter (6 beats) and the spot 24 s.
- Ask for static posters of each phrase for a carousel as well (carousel skill).
