---
name: Storyboard for an app demo (screen recordings)
category: Storyboard & motion
description: Turns the user's own screen recordings into a panel-by-panel plan for a 20–30 s app demo: exact in/out points, speed, titles and motion per panel, and sheets in FigCraft showing the real frames. 9:16 master plus 16:9 for the web; the edit itself is a later job.
skills: promo-video, storyboard, app-store-assets, social-formats
plan_first: false
---
Storyboard a `{{LENGTH}}` demo of the app `{{PRODUCT}}` from the user's own screen recordings: review every recording, log the best moments with exact in/out points, order them by value to the user, and lay the panels out on FigCraft sheets with the real frame from each in-point. Use the storyboard skill for the table and sheets, promo-video for the hook and the beats, social-formats for the safe band, and app-store-assets for what a store preview may show.

## Inputs

- `{{PRODUCT}}` — the app's name and what it does in one sentence (required).
- `{{KEY_MESSAGE}}` — the one thing someone would install it for (optional; default: from the recordings and the material).
- `{{LENGTH}}` — 20 to 30 s (default 25 s).
- `{{PLATFORM}}` — where the demo runs (default: Reels/TikTok 9:16 and a 16:9 web version).
- `{{LANGUAGE}}` — of the scene titles (default: the language of the user's words).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}` — from `brand/` (never guessed when the brand has them).
- `{{CTA}}` — the end card's call to action (optional; default: install).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `recordings/` — screen recordings from a phone or simulator (required).
  - `screenshots/` — PNG screens (optional).
  - `brand/` — the app icon, fonts and colors; `proof.txt` — facts the demo may state (user counts, ratings), each with its source.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `recordings.md` — per recording: resolution, fps, length, the usable moments (in/out in seconds, what happens) and the parts not to use (system dialogs, errors, empty screens, notifications), with times.
3. `storyboard.md` — one row per panel: recording, in, out, speed, resulting duration, scene title, motion, sound, device frame or not, 16:9 note, store-preview candidate, status; the durations add up to `{{LENGTH}}`.
4. `{{SLUG}}_app-demo-board.figcraft`, `storyboard/{{SLUG}}_sheet-01-v1.png` … and `storyboard/{{SLUG}}_storyboard-v1.pdf`.
5. `handoff.md` — the recordings that need redoing and why (a system dialog and its time, a notification, a cluttered status bar, real personal data), and the next job: the edit.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. Without recordings, stop and list what is needed.
2. Import every recording into FilmCraft (`file.import` with `paths`, then `timeline.place`) and watch it with frames exported every 0.5 s (`file.exportFrame`); check the commands with `app_commands` first. Write `recordings.md`.
3. Order the moments by value to the user, not by the app's menu: the action someone installs it for comes first.
4. Write `storyboard.md`; for every panel, duration = (out − in) ÷ speed.
5. Export the frame at each in-point (`file.exportFrame` with `time`) and place it in its panel on the FigCraft sheets (five 9:16 panels per sheet).
6. Review against **Checks**, fix, export the sheets, write `handoff.md`.

## Structure

- 0.0–1.5 s: the hook shows the main action happening, not the logo or a splash screen.
- The middle: one feature per panel, 2–4 s each, the strongest first.
- The last 2–3 s: the end card with the icon, the app's name and `{{CTA}}`.
- Speeds of 1×, 1.5× or 2× only, so taps and animations stay readable.

## Craft rules

- The phone appears as a device frame with a soft shadow; one or two panels go without it, a close-up punch-in on a single UI element.
- Scene titles at most six words, inside the safe band of the social-formats skill, never over the element being tapped.
- Motion per panel: a punch-in on the tapped detail or a sliding transition; sound cues (a tap, a whoosh) written in the sound column.
- Show only features the app has, in the recordings as they are; no user counts, ratings or awards unless `proof.txt` gives them with their source.
- No personal data in any frame: notifications, real names, phone numbers or messages are left out or marked for redoing.
- Mark as store-preview candidates only panels that are pure screen capture with no marketing text over the UI; the platform's preview rules are in the app-store-assets skill.
- The 16:9 version is composed per panel (the phone beside the title, not a blown-up crop).

## Checks

- The panels' durations, each (out − in) ÷ speed, add up to exactly `{{LENGTH}}` (the sum written under the table).
- Every in and out point falls inside its recording's length; no panel uses a part listed as not to use.
- The hook's panel shows the main action within its first 1.5 s.
- `app_screenshot` of every sheet: the real frame in each panel, numbers in order, titles readable at 16 px or more.
- Every fact on screen found in `proof.txt`.
