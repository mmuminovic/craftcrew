---
name: Online course or school, actor in a role, real lessons (30 s)
category: AI commercial
description: Online courses, schools, tutoring or learning apps, never showing an invented successful student: a day of a fictional learner with the real lessons, app screens and teacher from the material; narration, 30 s in two formats. Plans first; you generate the stills and clips in your own AI tool from its prompts, it does the composites, voice, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 30 s AI commercial for `{{PRODUCT}}` by `{{BRAND}}`, a course in `{{SUBJECT}}`: a day in the life of a fictional learner who fits the lessons into an ordinary day, from morning to evening. The learner is an actor in a role who says nothing about their own progress; everything that is the course (lessons, app, teacher) is real material. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, composite the real screens in EffectCraft, record the narration with `narrate`, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, voice-over, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the course, school or app, as it is called (required).
- `{{BRAND}}` — the organization behind it (required; default: the product's name).
- `{{SUBJECT}}` — what is learned (required).
- `{{FORMAT}}` — how it is taught (lesson length, live or recorded, group or one to one), from the material (optional; default: from `facts.md`).
- `{{DAILY_MOMENT}}` — the moment where the subject meets the learner's life, showing why they learn, not how far they got (optional; default: written from the subject).
- `{{LEARNER}}` — the fictional adult learner: age range, look, plain clothing (optional; default: cast from the audience).
- `{{AUDIENCE}}` — who the course is for (optional; default: from the material).
- `{{HOOK}}` — the opening super, at most four words (optional; default: written from the key message).
- `{{CTA}}` — a verb; `{{OFFER}}` (a trial lesson), prices and `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: energetic, warm, honest); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, whether it renders lip sync, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, no lip sync, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the course).
- Material in `{{MATERIAL_FOLDER}}`:
  - `ui/` — real screen recordings of a lesson and an exercise, on a demo account (required).
  - `teacher/` — a short real clip of a teacher, with their written consent (optional).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — the format, lesson length, prices, the trial, any figure (learners, ratings) with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, learner description, shot list with G (generated) or R (real) and each recording's in and out points, the lines; `storyboard.md` — a panel per shot.
2. `vo-script.md` — every line with its window and word count.
3. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
4. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
5. `{{SLUG}}_presenter.png`, `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
6. `{{SLUG}}_commercial_30s_1080x1920.mp4` and `_1920x1080.mp4`, each with a poster PNG of the same name.
7. The narration WAVs and the `.srt`; the music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
8. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with the in and out points of every recording, `storyboard.md` and `vo-script.md`; without the lesson recordings the phase stops there and lists them; review: the concept, the board and every line word for word.
2. **Learner and still prompts** — the prompt for one learner reference and one key-frame prompt per generated shot naming it by file (phones generic, screens matte black), and `handoff.md` with the takes and their names (`assets/takes/stills/shotNN_a.png`, …); review: the prompts, then the user generates the reference first and the takes.
3. **Stills** — the reference chosen, the best take per shot judged zoomed in, the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside the reference, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the UI composited onto the phone in EffectCraft, the lines recorded with `narrate` and measured, the 30 s assembled in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_30s_preview_540x960.mp4`; review: the preview and a frame per shot.
5. **Finals** — the score in SoundCraft ducked under the voice, captions from the `.srt`, both formats composed and exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, one frame per format and `review.md`.

## Look

- One day of the learner's own town, from morning to evening: a commute, a kitchen, a park, a balcony; the light changes only between scenes, on the cut.
- No signs, posters, book pages or notes that can be read.
- Palette: warm neutrals, `{{ACCENT_COLOR}}` on one prop (a scarf, a mug).
- A generic phone with its screen matte black or the real UI by composite.

## Shot list

30.0 s.

| # | Seconds | G/R | Shot | What happens |
|---|---|---|---|---|
| 1 | 0.0–2.0 | G | Close-up | The learner on a commute, an earbud in, absorbed in a lesson. `{{HOOK}}` on screen; line 1 from 0.3 s. |
| 2 | 2.0–4.5 | R | Fullscreen | The lesson recording. |
| 3 | 4.5–7.0 | G | Wide | The commute through the morning town, no signs. |
| 4 | 7.0–9.5 | G | Medium | The kitchen, breakfast, the phone propped up with the real UI composited. |
| 5 | 9.5–12.5 | R | Fullscreen | The exercise recording. |
| 6 | 12.5–15.0 | G | Signature ★ | `{{DAILY_MOMENT}}`; any speech on camera only with lip sync, otherwise framed so the mouth is not seen and carried by the voice. |
| 7 | 15.0–17.5 | R | Clip | The real teacher; without the clip, the lesson recording where the teacher appears. |
| 8 | 17.5–20.0 | G | Macro | A pencil on a notebook, the writing out of focus and unreadable. |
| 9 | 20.0–23.0 | G | Medium | Evening on a balcony, earbuds in, a private smile. |
| 10 | 23.0–26.0 | G | Medium | The same scene continued (a later part of the take); `{{FORMAT}}` as kinetic text. |
| 11 | 26.0–28.0 | — | Logo | The logo animated on `{{PRIMARY_COLOR}}` in EffectCraft. |
| 12 | 28.0–30.0 | — | End card | `{{CTA}}`, `{{OFFER}}`, `{{URL}}`. |

The lengths add up to 30.0 s (2.0 + 2.5 + 2.5 + 2.5 + 3.0 + 2.5 + 2.5 + 2.5 + 3.0 + 3.0 + 2.0 + 2.0).

## Narration

One energetic but warm narrator voice, never a clone of a real person. At most 2.5 words per second of each window; only what `facts.md` states, no promise of a result within a time.

| Line | Window | Words at most |
|---|---|---|
| 1 | 0.3–4.0 | 9 |
| 2 | 7.0–12.0 | 12 |
| 3 | 15.0–20.0 | 12 |
| 4 | 23.0–27.5 | 11 |

## Sound

- Music with music-for-video: upbeat indie pop (about 112 BPM), ducked under the voice, ending on the last frame.
- Effects and ambience: the commute (1, 3), a mug (4), birds or the street (6, 9).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 6 (fill the angle brackets from `commercial.md`):

```text
Image 1 = approved learner reference: a fictional, non-identifiable person, not resembling any real individual; identical face, hair and plain clothing with no text. Scene: <look bible, verbatim>.
<The daily moment>, outdoors in daylight from <side>, the learner seen <in profile or from behind when no lip sync>, other people only as soft figures from behind. Natural saturation, shallow depth of field, <aspect ratio>. No legible text, signs, menus or screens anywhere, two well-formed hands.
```

## Craft rules

- The learner is an actor in a role: no line, super or moment that claims their progress, fluency, grade or a result after a time.
- No learner count, rating, pass rate or success figure unless `facts.md` states it with a source.
- The lessons, the app and the teacher only from real material; the teacher only with written consent, otherwise not in the spot.
- No legible generated text (notebooks, signs, screens).
- One action and one camera move per shot; the scale changes on every cut.
- Each format composed for itself; text inside the safe band (skill social-formats).

## Checks

- Every line and super read against the rule above: none claims personal progress or a result.
- Every frame of every screen is the real recording; the phone composite holds frame by frame.
- The teacher's consent recorded in `commercial.md`, or no teacher on screen.
- No legible generated text, zoomed in; the same learner as the reference in every G shot.
- Every narration clip's measured length inside its window.
- Exported length measured: 30.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: format, length, file, poster, G/R per shot, AI-content labels.
