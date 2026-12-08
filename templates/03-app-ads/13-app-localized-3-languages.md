---
name: Same app ad in 3 languages, localization (15 s, 9:16)
category: App ads
description: One 15 s vertical app ad in three languages from one EffectCraft project, nothing built three times: the layout fits the longest translation, the recordings match each language, and the first store screenshots are made per language in FigCraft.
skills: promo-video, app-store-assets, voice-over, social-formats
plan_first: false
---
Build a 15 s vertical ad for `{{PRODUCT}}` in EffectCraft in three languages, `{{LANGUAGES}}`, from one master layout: each language swaps only its recordings and its text; then make the first three store screenshots per language in FigCraft. Use the promo-video skill for the edit, app-store-assets for the screenshots, voice-over only when there is a voice, and social-formats for the safe zones.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{LANGUAGES}}` — the three languages, the first being the master, each with its language code for the file names (required).
- `{{MARKET}}` — where each language version runs (optional; default: from the material).
- `{{CTA}}` — the outro's line per language (from `copy.txt`).
- `{{VOICE_OVER}}` — yes or no (optional; default: no); with a voice, one voice per language with native pronunciation and the same tone.
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; fonts that cover every letter of all three languages.
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/<code>/` — the same flows recorded with the app set to each language, the same in and out points (required for each language).
  - `copy.txt` — all ad copy in all three languages, approved translations, with who approved them (required for the master language; a missing translation is proposed and marked).
  - `screenshots/<code>/` — the app's screens in each language, for the store screenshots (optional).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief and a table of every line in every language with its length in characters and its measured width in the layout.
2. `{{SLUG}}_reel_15s_<code>_1080x1920.mp4` — one per language.
3. A poster PNG per language; the EffectCraft project with one composition per language.
4. `{{SLUG}}_appstore_iphone-6.9_<code>_01.png` to `_03.png` per language (1320×2868), when the screens are in the material; the FigCraft file.
5. `vo-script.md` and the clips per language, when there is a voice.
6. `review.md` — the checks below with their results; `handoff.md` — every line marked PROPOSAL, for a native speaker to approve before publishing.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the master language's copy or any language's recordings are missing, stop here and list what is needed.
2. A missing translation: write a proposal in the spirit of the master line (a hook often needs a new line, not a literal one), mark it PROPOSAL, and list it in `handoff.md`.
3. Measure every line in every language in the headline font: the layout must fit the longest one without going below about 64 px; where it does not fit, break it into two lines in every language.
4. Build the master language on the structure below; then a composition per language that swaps only the recordings and the text layers.
5. With a voice: record each language with the voice-over skill, one voice per language.
6. Make the store screenshots per language in FigCraft (app-store-assets skill).
7. Render; review every language against **Checks**; fix; write `review.md` and `handoff.md`.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0–3 s | f0–89 | Hook | The app's main benefit in action, the hook line. |
| 3–12 s | f90–359 | Three features | Three features of 3 s each (f90, f180, f270), one line each. |
| 12–15 s | f360–449 | Outro | The app icon, `{{CTA}}` in that language. |

The parts add up to 15 s (3 + 9 + 3) and 450 frames.

## Craft rules

- One master layout: positions, sizes, timings and motion are the same in every language; only recordings and text change.
- The recordings always match the language of the text: no screen in one language under a line in another.
- Every letter of every language in the planned font: a font without a letter is a font change for all three, never a fallback for one.
- A right-to-left language or another script: check in the app that the text shapes and runs correctly (a zoomed frame); if it does not, say so in `handoff.md` instead of shipping it.
- Translations approved by a native speaker; a PROPOSAL never ships unmarked.
- Text inside the safe band x 180–900, y 250–1420 (skill social-formats).

## Checks

- Exactly 450 frames per language; the cuts on the same frames in every language.
- No headline cropped or shrunk below the planned size in any language (a frame of every line per language).
- No fallback font and no missing letter (the missing-fonts check, and every language's longest line zoomed in).
- Every recording's UI language matches its version's text.
- Every line matches `copy.txt` or is marked PROPOSAL in `handoff.md`.
- The screenshots at 1320×2868, PNG, no transparency.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
