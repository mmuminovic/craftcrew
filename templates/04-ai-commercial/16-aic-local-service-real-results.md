---
name: Local service with real before and after results (20 s)
category: AI commercial
description: Local services whose result is the proof (cleaning, repairs, renovation, gardening, salons): AI only stages the opening mishap, every before and after is the business's own photo or clip with the client's consent; narration, 20 s in two formats. Plans first; you generate the two opening shots in your own AI tool, it does the edit, voice and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 20 s AI commercial for `{{BRAND}}`, a `{{PRODUCT}}` service in `{{SERVICE_AREA}}`: a generated opening shows the everyday mishap the service fixes, then every before, after and moment of work is the business's own real photo or clip, used with the client's consent and never generated or retouched. Narration in `{{LANGUAGE}}`. You plan the spot, write the two prompts into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, move the real photos in EffectCraft, build the before-and-after wipe, record the lines with `narrate`, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, voice-over, music-for-video and social-formats.

## Inputs

- `{{BRAND}}` — the business (required).
- `{{PRODUCT}}` — the service, in a few words (required).
- `{{SERVICE_AREA}}` — where the service is offered, as the material names it (required).
- `{{MISHAP}}` — the everyday situation that calls for the service, staged as a moment, not as damage to a person's body (optional; default: from the service, such as a spill, a stain, a breakdown).
- `{{AUDIENCE}}` — who the spot is for (optional; default: households in the area).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the mishap).
- `{{CTA}}` — a verb (call, book); the phone number, prices and `{{URL}}` only from the material.
- `{{RESULT_LABEL}}` — the label on the real before and after, in `{{LANGUAGE}}`, naming that it is a real job with its place and month from the material (optional; default: written from those facts).
- `{{TONE}}` — three words (optional; default: friendly, local, honest); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2 s).
- `{{SLUG}}` — the short name every file starts with (default: from the business).
- Material in `{{MATERIAL_FOLDER}}`:
  - `jobs/` — real before and after photos of the same job, each pair from the same angle, height and light, named so the pairs match (`before-01`, `after-01`, …), and a clip of the team at work (required: at least one pair or, without pairs, after photos and a work clip).
  - `consent.md` — per photo and clip, whether the client agreed in writing to its publication (required).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — services, prices, the area, the phone number, each job's place and month, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, the shot list with G (generated) or R (real) per shot and each real file's name, the consent per file, the lines; `storyboard.md` — a panel per shot.
2. `vo-script.md` — every line with its window and word count, numbers written as spoken.
3. `prompts.md` — the two prompts with tool, model, settings, takes and the chosen take with the reason.
4. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content label for shots 1 and 2.
5. `{{SLUG}}_shot01.png` and `{{SLUG}}_shot02.png` with `.psd`.
6. `{{SLUG}}_commercial_20s_1080x1920.mp4` and `_1080x1350.mp4`, each with a poster PNG of the same name.
7. The narration WAVs and the `.srt`; the music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
8. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with every real file chosen and its consent, `storyboard.md` and `vo-script.md`; without a consented before and after pair from the same angle the signature becomes after photos with the work clip; without any consented real result the phase stops there and lists what is needed; review: the concept, the board, every line and the result label.
2. **Opening prompts** — the key-frame prompts for shots 1 and 2 (a situation, never a result), the motion prompts for both, and `handoff.md` with the takes and their names (`assets/takes/stills/shot0N_a.png`, `assets/takes/clips/shot0N_a.mp4`, …); review: the prompts, then the user generates the stills and the clips.
3. **Edit preview** — the chosen takes with the rejected ones and why, the generated shots graded to the real after photo, the real photos moved in EffectCraft, the before-and-after wipe, the lines recorded with `narrate` and measured, the 20 s assembled in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_20s_preview_540x960.mp4`; review: the preview and the wipe frame by frame.
4. **Finals** — the score in SoundCraft ducked under the voice, captions from the `.srt`, both formats composed and exported, posters, projects, `review.md`, `handoff.md` with the AI-content label; review: the posters, the end card at phone size and `review.md`.

## Look

- Generated shots: an ordinary home or place where the mishap happens, daylight from one side, honest colors, a slightly phone-like realistic look so they sit with the real photos.
- Every shot graded to the real after photo; the real photos themselves are never retouched beyond that shared grade.
- Never: text, logos, a perfect catalog interior, a person's body or face as the problem.

## Shot list

20.0 s.

| # | Seconds | G/R | Shot | What happens |
|---|---|---|---|---|
| 1 | 0.0–2.0 | G | Close-up | `{{MISHAP}}` already happening. `{{HOOK}}` on screen; line 1 from 0.2 s. |
| 2 | 2.0–4.0 | G | Medium | A fictional person's hands react to it (one action). |
| 3 | 4.0–7.0 | R | Photo | The real before photo, a push-in 100→106 %. |
| 4 | 7.0–10.0 | R | Clip | The team at work, never sped up beyond 1.5×. |
| 5 | 10.0–13.0 | R | Signature ★ | Before → after from the same angle, a left-to-right wipe over 0.8 s; `{{RESULT_LABEL}}` on screen. |
| 6 | 13.0–15.0 | R | Photo | A second real after photo, a slow push-in. |
| 7 | 15.0–17.5 | — | Facts | The price and the area from `facts.md` as kinetic text. |
| 8 | 17.5–20.0 | — | End card | Logo, `{{CTA}}`, the phone number for the full 2.5 s. |

The lengths add up to 20.0 s (2.0 + 2.0 + 3.0 + 3.0 + 3.0 + 2.0 + 2.5 + 2.5).

## Narration

One friendly, local narrator voice, never a clone of a real person. At most 2.5 words per second of each window; a phone number counts as the words it takes to say it.

| Line | Window | Words at most |
|---|---|---|
| 1 (the mishap) | 0.2–3.8 | 9 |
| 2 (what the business does) | 4.0–9.5 | 13 |
| 3 (that this is a real job) | 10.0–14.5 | 11 |
| 4 (price and call) | 15.0–19.5 | 11 |

## Sound

- Music with music-for-video: upbeat acoustic (about 104 BPM), ducked under the voice, ending on the last frame.
- Effects: the mishap (1), the work (4), a swish on the wipe (5).
- Both motion prompts ask for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 1 (fill the angle brackets from `commercial.md`):

```text
Image 1 = the real after photo: match its light, color and realism only, not its place or object. Scene: <look bible, verbatim>.
Close-up: <the mishap> just happening in an ordinary home, daylight from <side>, honest colors, a realistic phone-camera look. It is a situation, not a result: nothing in the frame looks like the business's own job. <aspect ratio>. No text, letters or logos anywhere, no faces.
```

## Craft rules

- Every before, after and moment of work is real, consented and untouched apart from the shared grade; nothing generated or retouched ever stands for a result.
- The generated mishap is a situation: it never shows the same object as the real before photo and is never presented as a client's.
- Before and after only as a pair from the same angle, height and light; without one there is no comparison.
- `{{RESULT_LABEL}}` on every real before and after while it is on screen.
- Prices, the area, the phone number and each job's place and month only from `facts.md`.
- Each format composed for itself; text inside the safe band (skill social-formats).

## Checks

- Every real file on screen listed in `consent.md` with a yes.
- The before and after overlaid at 50 %: the same angle and framing.
- Shots 3–6 compared with their source files: no change beyond the grade.
- The phone number on screen for 2.5 s and legible in a frame rendered 360 px wide; it matches `facts.md`.
- Every narration clip's measured length inside its window.
- Exported length measured: 20.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, G/R per shot, consent per real file, the AI-content label for shots 1 and 2.
