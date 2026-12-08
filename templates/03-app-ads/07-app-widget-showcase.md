---
name: Widget showcase, home and lock screen (12 s, 9:16)
category: App ads
description: A 12 s vertical video for an app with home-screen or lock-screen widgets or a Live Activity: it shows the information is there without opening the app, plus two extra store screenshots of the widgets. Built in EffectCraft and FigCraft from the real widgets.
skills: promo-video, app-store-assets, social-formats, music-for-video
plan_first: false
---
Build a 12 s vertical video in EffectCraft for the widgets of `{{PRODUCT}}`: a macro on the widget's information, a pull back to the whole home screen, the lock screen, a quick look at adding the widget, and the outro; then two store screenshots of the widgets in FigCraft. Use the promo-video skill for the edit, app-store-assets for the screenshots and social-formats for the safe zones.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{HOOK}}` — the opening line, about getting the information without opening the app (optional; default: written from the widget).
- `{{CTA}}` — the outro's line (optional; default: a plain download line).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the sound (optional; default: light, 120 BPM, a soft tick on each change).
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `widgets/` — screenshots of the real widgets on the home screen in each size the app has, and on the lock screen when the app has a lock-screen widget, clean status bar, demo data (required).
  - `video/` — a screen recording of adding the widget (optional; without it that part is left out and the home screen holds longer).
  - `store/` — the app's existing store screenshots, to match their style (optional).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief and the shot list.
2. `{{SLUG}}_widget_12s_1080x1920.mp4` and its poster PNG.
3. `{{SLUG}}_appstore_iphone-6.9_widget-home.png` and, with a lock-screen widget, `{{SLUG}}_appstore_iphone-6.9_widget-lock.png` (1320×2868, no transparency).
4. The wallpaper PNG, the EffectCraft project and the FigCraft file; the sound WAV when there is one.
5. `review.md` — the checks below with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If there are no real widget screenshots, stop here and list what is needed: never draw a widget.
2. Build a calm wallpaper in FigCraft: a soft gradient from two brand colors, low contrast, no text or icons, so the widgets stay readable.
3. Compose the home screen and the lock screen: the real widgets on the wallpaper; other apps' icons as neutral rounded shapes, never real icons.
4. Build the video in EffectCraft on the structure below; the sound in SoundCraft (skill music-for-video) on a 120 BPM grid.
5. Make the two store screenshots in FigCraft in the style of `store/` when it exists, else a headline above the device.
6. Render and export; review against **Checks**; fix; write `review.md`.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0.0–2.0 s | f0–59 | Hook | A macro on the widget (a 200 % punch-in on its key information), `{{HOOK}}`. |
| 2.0–6.0 s | f60–179 | Home screen | A pull back to the whole home screen; the widget switches on (scale 90 % → 100 % and a glow); a second widget size appears. |
| 6.0–9.0 s | f180–269 | Lock screen | The phone locks (a dim and a transition) and the lock-screen widget shows; without one, a Live Activity or the home screen in another size. |
| 9.0–10.5 s | f270–314 | Adding it | The recording of adding the widget, sped up 3×; a line about how quick it is only if the recording shows it. |
| 10.5–12.0 s | f315–359 | Outro | The app icon, `{{CTA}}`. |

The parts add up to 12.0 s (2.0 + 4.0 + 3.0 + 1.5 + 1.5) and 360 frames.

## Craft rules

- Only the app's real widgets, at their real sizes and proportions; demo data only.
- No other app's icon, name or widget on the home screen: neutral shapes instead.
- Only the platforms and widget types the app really has.
- Text in `{{HEADLINE_FONT}}` inside the safe band x 180–900, y 250–1420 (skill social-formats).
- The store screenshots follow the app-store-assets skill: exact size, solid background, real UI.

## Checks

- Exactly 360 frames; the parts start on f60, f180, f270 and f315.
- Every widget in the video matches a screenshot in `widgets/`; no third-party icon anywhere.
- The widgets' information readable in a frame rendered 360 px wide.
- The screenshots at 1320×2868, PNG, no transparency; no fallback font in either app.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
