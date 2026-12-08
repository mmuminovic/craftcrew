---
name: Retargeting come-back bumpers (6 s, 3 variants)
category: App ads
description: Three exact 6 s bumpers for people who installed the app or visited its page but don't use it: a warm audience that knows the app and needs one reason to come back, each bumper a different reason, with variants.csv for the test. Built in EffectCraft, in 9:16 and 1:1.
skills: promo-video, ad-variants, social-formats
plan_first: false
---
Build three bumpers of exactly 6 s for the warm audience of `{{PRODUCT}}` in EffectCraft, each with a different reason to come back: A a new feature, B the most useful feature, C an offer when there is one. Each opens with a notification-style card in the brand's own design, shows the reason in the app and ends on the icon. Use the promo-video skill for the edit, ad-variants for the test and social-formats for the formats.

## Inputs

- `{{PRODUCT}}` — the app (required).
- `{{AUDIENCE}}` — who is retargeted: installed and inactive, or visited and did not install (optional; default: installed and inactive).
- `{{REASON_1}}`, `{{REASON_2}}`, `{{REASON_3}}` — the reasons for A, B and C: a new feature, the most useful feature, the offer (optional; default: chosen from the material; C only with `offer.txt`).
- `{{OFFER}}` — the offer for C, exactly as in `offer.txt`, with its terms (optional).
- `{{CTA}}` — the end line (optional; default: a plain line to open the app).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the text (default: the language of the user's words).
- `{{SLUG}}` — the short name every file starts with (default: from the app).
- Material in `{{MATERIAL_FOLDER}}`:
  - `video/` — a screen recording for each reason, a clean status bar, demo data (required for A and B).
  - `offer.txt` — the offer and its terms and dates (optional; no C without it).
  - `brand/` — the app icon and the fonts.

## Deliverables

1. `brief.md` — the filled brief, the reasons and the shot list for each bumper.
2. `{{SLUG}}_retarget_6s_A_1080x1920.mp4`, `_B_` and, with an offer, `_C_`, and each at `_1080x1080`.
3. A poster PNG per bumper; the EffectCraft project.
4. `variants.csv` — variant, file, reason, hypothesis.
5. `review.md` — the checks below with their results; `handoff.md` — which audience each bumper is for and what to measure.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the recordings for A and B are missing, stop here and list what is needed.
2. Build bumper A on the structure below; B and C are copies that change only the reason line and the recording.
3. Lay out 1:1 for each on its own; render; review against **Checks**; fix; write `variants.csv`, `review.md` and `handoff.md`.

## Structure

| Time | Frames | Part | What happens |
|---|---|---|---|
| 0.0–2.0 s | f0–59 | The reason | A card slides down from the top with the app icon and the reason in a short line, in the brand's own design. |
| 2.0–4.0 s | f60–119 | Proof | The reason's recording with a punch-in on the key thing. |
| 4.0–6.0 s | f120–179 | End | The app icon and `{{CTA}}`; the logo on screen for the full 2 s. |

The parts add up to 6.0 s (2.0 + 2.0 + 2.0) and 180 frames.

The variants: A `{{REASON_1}}`, B `{{REASON_2}}`, C `{{REASON_3}}` with `{{OFFER}}` and its terms.

## Craft rules

- The card is the brand's own design, never an imitation of the operating system's notification, a fake button or another app's name.
- One reason per bumper, said in a few words; the audience knows the app, so no introduction.
- The offer only as `offer.txt` states it, with its terms readable for at least 2 s or left out.
- Only the app's real UI and demo data.
- The variants differ only in the reason: same layout, fonts, motion and end.
- Each hypothesis in `variants.csv` names a metric (such as reopens or click-through), the comparison and the direction.
- Text inside the safe band x 180–900, y 250–1420 in 9:16 (skill social-formats).

## Checks

- Exactly 180 frames per bumper and format.
- The three bumpers side by side: only the reason line and the recording differ.
- No frame that could pass for a system notification; every offer detail found in `offer.txt`.
- Text legible at phone size (a frame rendered 360 px wide); no fallback font.
- `variants.csv` has a hypothesis per bumper.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
