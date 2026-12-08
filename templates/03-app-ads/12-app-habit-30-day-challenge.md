---
name: Habit app challenge ad, 2 hooks (15 s, 9:16)
category: App ads
description: A 15 s vertical ad for an app for habits, language learning, fitness, reading or saving, where a challenge and a streak are the motivation: two hook variants (the challenge and a growing number) on one shared body, with variants.csv for the test. Built in EffectCraft with SoundCraft sound.
skills: promo-video, ad-variants, music-for-video, social-formats
plan_first: false
---
Build a 15 s vertical ad for `{{PRODUCT}}` in EffectCraft around the challenge `{{CHALLENGE}}`: hook A invites the viewer into the challenge, hook B shows a streak counter climbing on a demo account; both feed into one body that shows the daily task, the streak growing and the outro. Use the promo-video skill for the hooks and the edit, ad-variants for the test, music-for-video for the sound and social-formats for the safe zones.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{CHALLENGE}}` — the challenge, as the app runs it: how many days and how much each day (required).
- `{{CHALLENGE_DAYS}}` — the challenge's length in days (required; from the challenge).
- `{{TASK}}` — the daily task, as the app names it (optional; default: from the recording).
- `{{DAY_COUNT}}` — the streak the demo account reaches in hook B (optional; default: `{{CHALLENGE_DAYS}}`).
- `{{CTA}}` — the outro's line (optional; default: an invitation to start day one).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{MUSIC_STYLE}}` — the sound (optional; default: upbeat, 120 BPM).
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — screen recordings of the daily task, of the streak or calendar on a demo account with days filled in, and of the app's congratulation when the streak grows; a clean status bar (required).
  - `brand/` — the app icon and the fonts.
  - `proof.txt` — real user numbers or quotes, each with its source and the person's consent (optional).

## Deliverables

1. `brief.md` — the filled brief; five hook candidates with their scores, hooks A and B as chosen; the body's shot list with in and out points.
2. `{{SLUG}}_reel_15s_hookA_1080x1920.mp4` and `{{SLUG}}_reel_15s_hookB_1080x1920.mp4`.
3. A poster PNG per variant; the EffectCraft project; the sound WAV and the SoundCraft session.
4. `variants.csv` — variant, file, hook type, hook line, hypothesis.
5. `review.md` — the checks below with their results; `handoff.md` — how to run the two variants against each other and what to measure.

## Work plan

1. Watch the recordings. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the recordings of the task or the streak are missing, stop here and list what is needed.
2. Write five hooks of different types (promo-video skill), score them, and keep the challenge hook and the growing-number hook unless another scores clearly higher (say so in `brief.md`).
3. Build the body once, then one composition per hook that starts with it and continues into the same body.
4. Sound on the 120 BPM grid (skill music-for-video): a pop on each filled day, speeding up; the impact on the congratulation.
5. Render, review against **Checks**, fix; write `variants.csv`, `review.md` and `handoff.md`.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0–3 s | f0–89 | Hook A or B | A: a calendar of `{{CHALLENGE_DAYS}}` empty days, the first filling on f1, the challenge as a question to the viewer. B: the demo streak counter running fast from 1 to `{{DAY_COUNT}}`, asking what that day looks like. |
| 3–8 s | f90–239 | The daily task | The task for its daily length, sped up, a timer in the corner. |
| 8–12 s | f240–359 | The streak grows | The streak extends and the app's congratulation plays; a re-hook about tomorrow. |
| 12–15 s | f360–449 | Outro | The app icon, `{{CTA}}`. |

The parts add up to 15 s (3 + 5 + 4 + 3) and 450 frames; every cut falls on a beat of 120 BPM (15 frames).

## Layout

- The calendar for up to 35 days: seven columns (a week per row), circles of 80 px with 16 px gaps, 656 px wide, centered inside the safe band x 180–900. Longer challenges: a progress bar instead of a calendar.
- Headlines in `{{HEADLINE_FONT}}` inside y 250–520; the key UI above y 1420 (skill social-formats).

## Craft rules

- The streak and every number are demo data and never presented as a real user's result; no first-person success line unless `proof.txt` has a real user saying it, with consent.
- The challenge exactly as the app runs it; no promise of results.
- Only the app's real UI.
- The two variants differ only in 0–3 s: the body starts on f90 in both.
- Each hypothesis in `variants.csv` names a metric, the comparison and the direction.

## Checks

- Exactly 450 frames per variant; the body starts on f90 in both (compare f90 of the two renders).
- The calendar fits its 656 px inside the safe band; every text inside the safe band and legible at phone size (a frame rendered 360 px wide).
- No number presented as a real user's result; every fact found in `proof.txt`.
- No fallback font; `variants.csv` has a hypothesis per variant.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
