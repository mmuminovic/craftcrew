---
name: Occasion campaign for an app (3 × 12 s, 9:16 + 4:5)
category: App ads
description: Three calm 12 s videos for an app that is especially useful around a holiday, a religious or cultural season or a national day: one before it, one during it and one for its closing day, built in EffectCraft from the app's real features, with no sales pressure, in 9:16 and 4:5.
skills: promo-video, music-for-video, social-formats
plan_first: false
---
Build three 12 s videos for `{{PRODUCT}}` around `{{OCCASION}}` in EffectCraft: video 1 before the occasion, video 2 for its days, video 3 for its closing day or the day itself. Each shows features that really exist in the app, in a phone over an atmosphere drawn from the occasion's light and its own elements. The tone is calm, warm and useful. Use the promo-video skill for the edit, music-for-video for the sound and social-formats for the formats.

## Inputs

- `{{OCCASION}}` — the occasion, in the community's own name for it (required).
- `{{MARKET}}` — where and to whom the videos are shown (required).
- `{{OCCASION_SOURCE}}` — the official or community source the user gives for the dates, terms and customs (required).
- `{{PRODUCT}}` — the app (required).
- `{{FEATURE_1}}`, `{{FEATURE_2}}`, `{{FEATURE_3}}` — the app's features that are useful for the occasion (required; they must exist in the app).
- `{{GREETING}}` — the exact, approved greeting for video 3 (required; from `text.txt`).
- `{{CTA}}` — the outro's line (optional; default: a quiet download or open line, no pressure).
- `{{SOUND}}` — atmosphere and soft effects only, or an ambient pad too (optional; default: atmosphere and soft effects).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/`, with the occasion's own colors when the source names them.
- `{{LANGUAGE}}` — of the text (default: the language of the greeting).
- `{{SLUG}}` — the short name every file starts with (default: from the app and the occasion).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — screen recordings of each feature, a clean status bar, demo data (required).
  - `text.txt` — the approved hooks and the greeting, word for word, with who approved them (required for the greeting).
  - `atmo/` — the user's own photos or verified files of the occasion's light, places and elements; any sacred text, script, calligraphy or symbol only as a file from a source the user names (optional; without them the atmosphere is built from light, gradients and abstract shapes).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief: the occasion, its dates and terms with their source, what to show and what to avoid, the shot list for the three videos.
2. `{{SLUG}}_occasion-1_12s_1080x1920.mp4`, `_occasion-2_` and `_occasion-3_`, and each at `_1080x1350`.
3. A poster PNG per video and format; one EffectCraft project with the three videos as compositions; the sound WAV and the SoundCraft session.
4. `review.md` — the checks below with their results, and the source and license of every downloaded sound; `handoff.md` — when to post each video, with dates only from the source, and a review of all three by someone from the community before they are published.

## Work plan

1. Read the material and the source. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap; the occasion's dates, proper terms, customs around greetings and images, and what would offend, each with its source. If `text.txt`, the source or the recordings are missing, stop here and list what is needed.
2. Check that each feature exists in the recordings and fits the occasion; leave out what does not.
3. Build the atmosphere from `atmo/` or from light and abstract shapes; never draw, generate or imitate a sacred text, script or symbol.
4. Build video 1 on the structure below, then videos 2 and 3 as compositions with the same look and motion.
5. Sound on a 100 BPM grid (18 frames per beat): `{{SOUND}}`, no drums; effects from a free-to-use sound library when the synth cannot make them.
6. Lay out 4:5 for each video on its own; render; review against **Checks**; fix; write `review.md` and `handoff.md`.

## Structure

Each video:

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0–3 s | f0–89 | Hook | Video 1: the atmosphere and a line about the occasion coming. Video 2: a punch-in on the most useful feature in the app. Video 3: the atmosphere and `{{GREETING}}`. |
| 3–9 s | f90–269 | Features | Video 1: `{{FEATURE_1}}`. Video 2: `{{FEATURE_2}}` and `{{FEATURE_3}}`, 3 s each. Video 3: one feature that stays useful after the occasion. The phone over the blurred atmosphere, with parallax. |
| 9–12 s | f270–359 | Outro | The app icon and `{{CTA}}`; in video 3, thanks to the users. |

The parts add up to 12 s (3 + 6 + 3) and 360 frames; every cut falls on a beat of 100 BPM (f90 and f270 are beats 5 and 15).

## Craft rules

- Dates, names and terms only as `{{OCCASION_SOURCE}}` gives them, in the community's own words; nothing assumed from another market.
- No sacred text, script, calligraphy or symbol is generated, drawn or traced; such elements only from verified files the user gives, placed whole and upright. Worship is never a prop; no people unless the user gives photos with consent.
- No imitation of the occasion's sacred, liturgical or devotional music and no recorded recitation.
- Times, dates or places shown in the app's screens are demo data for one place; when they are readable, label them as an example.
- Calm, not pushy: no countdown to an offer, no urgency, no price unless the material has it and the occasion's customs allow it.
- The same look in all three: the phone on the brand's dark color, the atmosphere blurred behind it, the same motion and type in `{{HEADLINE_FONT}}`; text inside the safe band x 180–900, y 250–1420 in 9:16 (skill social-formats).

## Checks

- Exactly 360 frames per video and format; the cuts on f90 and f270.
- Every date, name and term in `brief.md` has its source; the greeting matches `text.txt` letter for letter.
- Every feature shown is in a recording; any readable time or date is labelled as an example.
- No generated or imitated script, calligraphy or sacred symbol in any frame (frames every 10 frames, zoomed in); no fallback font or missing letter.
- Text legible at phone size (a frame rendered 360 px wide); the mix around −14 LUFS.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
