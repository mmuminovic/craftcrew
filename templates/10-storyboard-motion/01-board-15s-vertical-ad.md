---
name: Storyboard for a 15 s vertical ad (Reels/TikTok)
category: Storyboard & motion
description: Plans a 15 s 9:16 ad shot by shot before anything is generated: the first message delivers the shot table and rough sheets in FigCraft for review; key-frame prompts follow for the user to generate in their own AI image tool. Includes the 4:5 feed framing.
skills: ad-creative, promo-video, storyboard, social-formats
plan_first: true
generator: true
---
Storyboard a 15.0 s vertical ad for `{{PRODUCT}}` by `{{BRAND}}` for `{{PLATFORM}}`: one shot per panel, every panel approved on paper before any clip is made, with key-frame prompts the user generates in their own AI image tool. Use the storyboard skill for the table, the sheets and the approval gate, ad-creative and promo-video for the hook and the beats, and social-formats for the safe band; build the sheets in FigCraft.

## Inputs

- `{{PRODUCT}}` — what is advertised, as it is called on the pack, and what it is in one sentence (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the ad is for (optional; default: from the brand and the product).
- `{{KEY_MESSAGE}}` — the one thing the viewer must remember (optional; default: the main benefit in the material).
- `{{GOAL}}` — what the viewer should do: buy, install, sign up (optional; default: from `{{CTA}}`).
- `{{CTA}}` and `{{URL}}` — the end card's call to action and address (`{{URL}}` only from the material).
- `{{PLATFORM}}` — where it runs (default: Instagram Reels and TikTok, 9:16, plus a 4:5 feed version).
- `{{LANGUAGE}}` — of the on-screen text and any speech (default: the language of the user's words).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product, the front with the label readable, flat light (required).
  - `person/` — one clear front photo of the person who appears, in the clothes they will wear (optional; without it, no person in any key frame).
  - `reference/` — a video whose pace or framing the user likes (optional; you take shot lengths and framing from it, never its content).
  - `script.md` — the script, if there is one; `proof.txt` — the facts the ad may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap; the five scored hooks when there was no script.
2. `storyboard.md` — the locks block and one row per panel (#, time, duration, framing, camera move, action, on-screen text, sound, picture source, 4:5 note, status); the durations add up to 15.0 s.
3. `{{SLUG}}_storyboard.figcraft` and `storyboard/{{SLUG}}_sheet-01-v1.png` … with `storyboard/{{SLUG}}_storyboard-v1.pdf`; new versions as `-v2`, never over an older file.
4. `prompts.md` — the key-frame prompts, sheet by sheet, with the tool, the model and the media order.
5. `handoff.md` — what the user generates (which prompt, which references in which order), what to check before approving a key frame, and where to put the files; then the next job, the motion prompts for the approved panels.

## Phases

1. **Shot table** — `brief.md`, the hook (five scored, the strongest chosen, when there is no script) and `storyboard.md` with the locks and every panel, summing to 15.0 s; review: the hook, the order of the shots and the sum.
2. **Rough sheets** — the sheets in FigCraft with rough frames, exported as PNG per sheet and one PDF; review: order, framing, camera moves, pace and where the text sits.
3. **Key frames** — the key-frame prompts in `prompts.md` sheet by sheet and `handoff.md`; the user's generated frames checked and placed in their panels; review: each sheet's key frames, zoomed in on faces, hands and the product.
4. **Finals** — the approved sheets as PNG and PDF, every panel `approved` in `storyboard.md`, the 4:5 framing noted per panel, `handoff.md` naming the motion-prompt job; review: the final PDF.

If the product photos are missing, stop before the sheets and list what is needed: never a stock or generated product in place of the user's.

## Structure

- 15.0 s in 9:16, 1080×1920. Generated shots are 2.0 s, at most 3.0 s: about six to seven panels, one primary action each.
- 0.0–3.0 s: the hook, worked out shot by shot; the product or the problem is in frame from the first panel, the logo is not the hook.
- The middle: the key message shown, one beat per panel.
- The last 2.0–3.0 s: the end card with the real packshot, the logo, `{{CTA}}` and `{{URL}}`, built in the edit.
- Sheets of at most five 9:16 panels; the panel number large in its corner, the shot data under each panel at 16 px or more.

## Craft rules

- One idea: the hook, the middle and the end card all serve `{{KEY_MESSAGE}}`.
- On-screen text: at most six words per shot, inside the safe band of the social-formats skill; text is set in the edit, never generated into a key frame or clip.
- The 4:5 feed version (1080×1350) is composed, not cropped blindly: for every panel note whether the subject, the product and the text sit inside the central 4:5 area or need their own framing.
- First round in rough frames: grey shapes for subject, product and text area, an arrow for the camera move. Key frames only once the rough sheets are approved.
- One tool and one model for every key frame and clip, so the light and look match.
- The product's label and logo are never generated: the real packshot is composited in the edit.
- People in generated shots are fictional, never shown as customers, never given a review or a result to speak; AI content is labelled as the platform requires.
- Facts, figures, ratings and quotes only from `proof.txt` with their source; missing, write MISSING and leave them out.

## Checks

- The durations in `storyboard.md` add up to exactly 15.0 s (write the sum under the table); no generated shot over 3.0 s.
- One primary action per panel; no two neighbouring panels from the same camera position.
- `app_screenshot` of every sheet: panel numbers in order, shot data readable, text placeholders inside the safe band.
- Every panel has a picture source and a 4:5 note; no person in a key frame without a photo in `person/`.
- Every on-screen fact found in `proof.txt`.
- Key frames (phase 3): the same references in the same order on every sheet, the locks word for word, no generated text, logo or broken hands left.
