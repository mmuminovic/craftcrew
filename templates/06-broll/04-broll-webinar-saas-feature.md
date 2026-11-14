---
name: Webinar clip – SaaS feature explained (60 s, 16:9 + 9:16)
category: B-roll
description: A webinar or presentation excerpt where the speaker talks over a shared screen or from a webcam; sharp, enlarged screen recordings of each named feature, plus a 9:16 version.
skills: broll-cutaways, typography
plan_first: false
---
Add cutaways over my webinar excerpt (skill broll-cutaways): enlarged, sharp screen recordings of exactly the feature the speaker names. The base stays.

=== BASE VIDEO ===

base/webinar_60s.mp4, 1920x1080, 30 fps: speaker {{NAME}} in a webcam bubble (circle, bottom right) + a shared screen that is blurry and small. Transcript from FilmCraft; check technical terms ({{TERM_1}}, {{TERM_2}}) by hand.

For 9:16: a second sequence at 1080x1920, the base framed on the webcam (face), the cutaways are full-frame screens.

=== WHERE THE CUTAWAYS GO ===

- Every time they say the name of a feature or a button ("{{FEATURE}}", "you click {{BUTTON}}") → a screen recording of that part, enlarged 150–200 %, 1.5–2.5 s (demo may run longer).
- "Why" explanations and results/numbers → on the speaker.
- The first 3 s and the last sentence → the speaker.
- 40–50 % coverage (the screen is the subject here).

=== B-ROLL SOURCES ===

screens/ new, sharp screen recordings of the same steps (recorded on a demo account at 1920x1080 or 2x, slowly, with no notifications). If there is no recording for a window: a frame from the base enlarged with a push-in, or no cutaway. No stock, nothing generated (a screen is never generated).

=== PLACEMENT ===

Screen cutaway: fillFrame, then enlarge to the relevant part (effects motion), a gentle push-in across the window; in 9:16 the screen is not squeezed, a section of it is chosen instead. Color: no grade on screens (the UI keeps its exact colors). Captions last.

=== DELIVERY, CHECK ===

webinar_broll_60s_1920x1080.mp4, webinar_broll_60s_1080x1920.mp4, preview, cutaways.md.

Check: every screen matches the spoken feature and the current version of the app; UI text legible on a phone (frame at 100 %); no real client data; duration 60 s in both.

### AI generator prompt

*(not used: screens are never generated; only a neutral transition if needed)*

*Key frame, neutral transition:*
```text
Look matched to the base: cool neutral office light, clean minimal tones. A plain closed laptop with no logo on a light wooden desk beside a notebook with a blank cover and a pen. Horizontal 16:9. No people, no text, screens or logos anywhere, no reflections.
```
*Motion, neutral transition (2.5 s, silent):*
```text
Camera: one slow lateral slide from left to right past the laptop. Nothing else moves. Calm pace. Audio: none, silent clip. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Re-record the key steps in high resolution after the webinar: the blurry shared screen is the main problem with webinar clips.
- In the 9:16 version the face fills the frame and the screens are cutaways: that is the format people watch on a phone.
- Give the agent a list of the exact feature names; the transcript often gets them wrong.
