---
name: Storyboard for a 30 s AI commercial (product + actor)
category: Storyboard & motion
description: Plans a TV-style 30 s commercial made from generated shots with a fictional actor: the first message delivers the look bible, the shot table and rough sheets for review; the presenter reference and key-frame prompts follow for the user to generate in their own AI image tool. 16:9 master, notes for 9:16 and 1:1.
skills: ai-commercial, storyboard, video-prompts, product-scenes
plan_first: true
generator: true
---
Storyboard a 30.0 s commercial for `{{PRODUCT}}` by `{{BRAND}}` in the style `{{COMMERCIAL_STYLE}}`, built from generated shots with one fictional actor: a one-page look bible, a shot table, rough sheets in FigCraft, then the reference and key-frame prompts the user generates in their own AI image tool. Use the ai-commercial skill for the commercial's structure, storyboard for the table, sheets and approval gate, product-scenes for the product's shots, and video-prompts for what a later clip can and cannot do.

## Inputs

- `{{PRODUCT}}` — what is advertised, as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{COMMERCIAL_STYLE}}` — story (a character with a problem the product solves), lifestyle (moments with the product) or product only (no person) (optional; default: from the idea).
- `{{STORY_IDEA}}` — two or three sentences: who the character is, where, the problem, how the product enters, the ending (optional; default: written from the key message and marked ASSUMPTION).
- `{{KEY_MESSAGE}}` — the one thing the commercial says (optional; default: the main benefit in the material).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{VOICE_MODE}}` — no speech, narration by CraftCrew's narrator, or the actor speaking on camera (optional; default: narration).
- `{{LANGUAGE}}` — of the speech and on-screen text (default: the language of the user's words).
- `{{CTA}}` and `{{URL}}` — for the end card (`{{URL}}` only from the material).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — the real packshot, front (required), and other sides when the product turns in a shot (without them, it never turns).
  - `presenter/` — an approved reference of the fictional actor (optional; without it, phase 3 starts with the reference prompt).
  - `look/` — two or three images for palette, light and texture (optional; without them, propose the look bible).
  - `script.md` — the script, if there is one; `proof.txt` — the facts the commercial may state, each with its source.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `{{SLUG}}_look-bible_v1.png` — one page: palette, light (hour and direction), lens, texture, wardrobe, setting.
3. `storyboard.md` — the locks block and one row per panel; durations adding up to 30.0 s; for every panel a 9:16 and a 1:1 framing note.
4. `{{SLUG}}_storyboard.figcraft`, `storyboard/{{SLUG}}_sheet-01-v1.png` … and `storyboard/{{SLUG}}_storyboard-v1.pdf`.
5. `prompts.md` — the presenter reference prompt and the key-frame prompts, sheet by sheet, with tool, model and media order.
6. `handoff.md` — what the user generates, in which order, what to check before approving, where to put the files; then the next job, the motion prompts for the approved panels.

## Phases

1. **Look bible and shot table** — `brief.md`, the look bible and `storyboard.md` with the locks and every panel, summing to 30.0 s, with word budgets for every spoken panel; review: the look, the story beats and the sum.
2. **Rough sheets** — sheets of three 16:9 panels in FigCraft with rough frames, PNG per sheet and one PDF; review: order, framing, camera moves and pace.
3. **Presenter and key frames** — the presenter reference prompt (when there is no approved reference), then the key-frame prompts sheet by sheet in `prompts.md` and `handoff.md`; the generated frames checked against the reference and placed; review: the reference first, then each sheet's key frames zoomed in on face, hands and product.
4. **Finals** — the approved sheets as PNG and PDF, every panel `approved`, the 9:16 and 1:1 notes complete, `handoff.md` naming the motion-prompt job; review: the final PDF.

If the packshot is missing, stop before the sheets and list what is needed: never a stock or generated product in place of the user's.

## Structure

- 30.0 s, 16:9 master (1920×1080). One shot per panel, 2.0–3.0 s each: 10 to 15 panels.
- 0.0–3.0 s: the hook (the character's problem or the product's world, already in motion).
- The middle: the story or the moments, the product entering by the halfway point.
- The last 3.0–5.0 s: the end card with the real packshot, the logo, `{{CTA}}` and `{{URL}}`, built in the edit.

## Craft rules

- Every shot follows the look bible; the hour and direction of the light change only on a cut.
- One fictional actor with one approved reference, the same face, hair and build in every shot; never a real customer, never giving a review or a result.
- The product carries only its own printed label from the reference; its label and logo are never generated, and the real packshot is composited in the edit.
- Speech fits its panel: about 2.5 words a second, never more than 3; over budget, rewrite the line, never stretch the shot.
- The 9:16 and 1:1 versions are composed per panel, not cropped blindly: note where the subject and the product sit in each.
- Text, subtitles and the end card are set in the edit, never generated into a frame.
- One tool and one model for every key frame and clip.
- Facts only from `proof.txt` with their source; missing, write MISSING and leave them out.

## Checks

- The durations add up to exactly 30.0 s (the sum written under the table); every panel 2.0–3.0 s.
- Every spoken line counted against its panel's seconds.
- One primary action per panel; no two neighbouring panels from the same camera position; a mix of distances.
- `app_screenshot` of every sheet: numbers in order, shot data readable, three 16:9 panels per sheet at most.
- Every panel has a picture source and its 9:16 and 1:1 notes.
- Key frames (phase 3): the references in the same order on every sheet, the locks word for word, the actor matching the reference, no generated text or logo, hands whole.
