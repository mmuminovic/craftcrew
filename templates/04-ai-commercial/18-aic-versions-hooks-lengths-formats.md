---
name: Versions of an approved AI spot (hooks, lengths, formats)
category: AI commercial
description: For a finished, approved AI commercial in the session folder: three hook versions, a new 6 s bumper, reframes in 9:16, 4:5, 1:1 and 16:9 and an occasion end card, all from the existing takes in one message; where a version needs a new shot, it writes the prompt for you to generate in your own AI image and video tool and lists it in the handoff.
skills: ai-commercial, promo-video, social-formats, video-prompts, music-for-video, creative-review
plan_first: false
generator: true
---
Make new versions of the approved AI commercial `{{TITLE}}` in `{{PROJECT_FOLDER}}` without changing its body: three hook versions of the 15 s, a new 6 s bumper, every version composed for 9:16, 4:5, 1:1 and 16:9, and an end card for `{{OCCASION}}` when asked. You open the existing FilmCraft and EffectCraft projects, cut the versions from the chosen takes, and write a prompt into `prompts.md` only where a version cannot be made from them. Use the ai-commercial skill (its finals phase) with promo-video for the hooks, social-formats, video-prompts, music-for-video and creative-review.

## Inputs

- `{{PROJECT_FOLDER}}` — the folder of the approved spot: `commercial.md`, `prompts.md`, the chosen takes, the FilmCraft and EffectCraft projects, the music session (required).
- `{{TITLE}}` — the spot's name as in `commercial.md` (required).
- `{{VERSIONS}}` — which versions are needed: hooks, bumper, formats, occasion end card (optional; default: all except the occasion end card).
- `{{OCCASION}}`, `{{OFFER}}` and `{{DEADLINE}}` — the occasion end card's occasion, offer and end date, only from the user's material (optional; needed only for that version).
- `{{CTA}}` — the end card's verb (default: the approved spot's).
- `{{LANGUAGE}}` — of any new text (default: the approved spot's).
- `{{SLUG}}` — the short name every file starts with (default: the approved spot's).

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for each choice, MISSING for each gap; the hook candidates with their type and score.
2. `{{SLUG}}_commercial_15s_hookA_1080x1920.mp4`, `_hookB_`, `_hookC_`, each also in `_1080x1350`, `_1080x1080` and `_1920x1080`.
3. `{{SLUG}}_commercial_6s_1920x1080.mp4` and `_1080x1920.mp4`.
4. With an occasion end card: `{{SLUG}}_commercial_15s_hookA_<occasion>_1080x1920.mp4` and the other sizes, `<occasion>` a short lowercase name from `{{OCCASION}}`.
5. A poster PNG with the same name per video; no file written over an older one (a new version takes `-v2`).
6. `prompts.md` updated with any new still or motion prompt; `handoff.md` — the shots to generate for versions that need one, where to put the takes, and the AI-content labels for upload.
7. `versions.md` — a table: version, hook (type, text, score), length, format, file, built or waiting for a take.
8. `review.md` — the checks below with their results.

## Work plan

1. Read `{{PROJECT_FOLDER}}`. Write `brief.md`. If the approved projects or the chosen takes are missing, stop here and list what is needed; nothing is rebuilt from scratch.
2. Hooks (promo-video): write at least five candidates of different types (the result first, a counter-claim, a curiosity gap, a pattern interrupt, a question), score them in `brief.md`, keep three. Each is a new first 2–3 s from the existing shots, then the same body; a hook uses only facts already in `commercial.md`.
3. A hook that needs one new shot: write its still and motion prompt into `prompts.md` with the look bible, product lock and presenter reference word for word, add it to `handoff.md`, and mark that version "waiting for a take" in `versions.md` instead of building it.
4. The 6 s bumper: a new cut of the signature shot, the packshot and the end card; never the 15 s trimmed.
5. Formats: in FilmCraft a sequence per size (`file.newSequence`), every shot repositioned and scaled by hand so the product and faces stay whole and the text sits in each format's safe band (skill social-formats). A shot that cannot be reframed without cutting the product: its new still prompt (the old still as the reference, the new ratio) goes into `prompts.md` and `handoff.md`, and that format waits.
6. The occasion end card: only the end card and its super change, the same music; the occasion's name and the dates as the user's material states them.
7. Voice: only when the approved spot has one, a new line for the new hook only, with `narrate` in the same voice, inside the hook's window at 2.5 words per second at most.
8. Music: the approved score cut to the exact lengths (music-for-video versions of 6 and 15 s), ending on the last frame.
9. Export every built version, the posters, `versions.md`; run the creative-review skill on hook A in 9:16; review against **Checks**, fix, and write `review.md`.

## Craft rules

- The body of the approved spot does not change: the same takes, grade, product lock, look bible and presenter reference.
- Not one new claim: hooks and end cards use only facts already in `commercial.md`.
- Hooks differ in their first two seconds, by type, not by wording only.
- Each format is composed, never stretched or blindly cropped.
- A version that needs a generated shot waits for the take; no stand-in, no reuse of a mismatched shot.
- The AI-content labels of the approved spot carry over to every version.

## Checks

- Frames at 0.0, 0.5, 1.0, 2.0 and 3.0 s of each hook side by side: they differ in the first two seconds.
- Every format opened at three frames per shot: no product, face or text cut off.
- Every hook's facts found in `commercial.md`.
- Exported lengths measured: 15.0 s and 6.0 s; loudness and true peak measured against the approved spot.
- The creative-review result on hook A in 9:16, with what was fixed.
- `versions.md` matches the files on disk: every built version exists, every waiting one is in `handoff.md`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
