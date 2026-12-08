---
name: B2B software pre-roll, brand before the skip (30 s + 15 s)
category: AI commercial
description: SaaS, team tools or B2B services: a 16:9 pre-roll where brand and problem land in the first 5 s, a chaos-to-order metaphor that match-cuts into the real interface, narration, a 15 s cut and a 1:1 version. Plans first; you generate the stills and clips in your own AI tool from its prompts, it does the UI composites, voice, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, promo-video, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 30 s AI pre-roll and a 15 s cut for `{{PRODUCT}}` by `{{BRAND}}`: the chaos of `{{PROBLEM}}` shown as a physical metaphor, then order in the real interface, with the brand and the problem clear before 5.0 s (when a skippable ad can be skipped). A fictional team lead plays a role; every screen is a real recording of the product. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, composite the real UI in EffectCraft, record the lines with `narrate`, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, voice-over, promo-video, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the product's name (required).
- `{{BRAND}}` — the company (required; default: the product's name).
- `{{PROBLEM}}` — the team's problem the product solves, in a few words (required).
- `{{FEATURE_1}}`, `{{FEATURE_2}}`, `{{FEATURE_3}}` — the three features shown, each with its recording in `ui/` (required).
- `{{METAPHOR}}` — the physical stand-in for the chaos that can match-cut into the interface's layout (optional; default: blank paper notes floating around a desk, which become the board's columns).
- `{{TEAM_BENEFIT}}` — what changes for the team, from the material (optional; default: from the features, no figure).
- `{{CHARACTER}}` — the fictional team lead: age range, look, plain clothing (optional; default: cast from the audience).
- `{{AUDIENCE}}` — the buyer's role and company size (optional; default: from the material).
- `{{CTA}}` — a verb; `{{URL}}` and `{{OFFER}}` (a trial, a demo) only from the material.
- `{{TONE}}` — three words (optional; default: confident, warm, clear); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `ui/` — 1920×1080 screen recordings, one per feature, in a demo workspace with no real client names or data (required).
  - `brand/` — the logo (SVG), `brand.json`, the fonts.
  - `facts.md` — what the product does, the three features, the offer, any figure (customers, time saved) with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, character description, shot lists of both cuts with each recording's in and out points, lines; `storyboard.md` — a panel per shot.
2. `vo-script.md` — every line of both cuts with its window and word count.
3. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
4. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
5. `{{SLUG}}_presenter.png`, `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
6. `{{SLUG}}_commercial_30s_1920x1080.mp4`, `{{SLUG}}_commercial_15s_1920x1080.mp4`, `{{SLUG}}_commercial_30s_1080x1080.mp4`, each with a poster PNG of the same name.
7. The narration WAVs and the `.srt`; the music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
8. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap) with the in and out points of every recording, `storyboard.md` and `vo-script.md`; without the UI recordings the phase stops there and lists them; review: the concept, the board, every line word for word and the first 5 s on paper.
2. **Character and still prompts** — the prompt for one character reference and one key-frame prompt per generated shot naming it by file, the still for shot 6 designed from a frame of the board recording, the takes and their names in `handoff.md` (`assets/takes/stills/shotNN_a.png`, …; 3 takes of shot 6); review: the prompts, then the user generates the reference first and the takes.
3. **Stills** — the reference chosen, the best take per shot judged zoomed in, shot 6 overlaid on the UI frame, the stills and contact sheet, the motion prompts and the clips in `handoff.md`; review: the contact sheet beside the reference and the UI frame, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the UI composited onto the laptop in EffectCraft, the logo animation, the lines recorded with `narrate` and measured, the 30 s assembled in FilmCraft with a rough sound bed, `{{SLUG}}_commercial_30s_preview_960x540.mp4`; review: the preview and a frame at 4.0 s.
5. **Finals** — the score in SoundCraft ducked under the voice, the 15 s cut new, the 1:1 reframed shot by shot, captions from the `.srt`, every version exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, the 4.0 s frame of each cut and `review.md`.

## Look

- One modern office: concrete and light wood, large windows on one side (soft daylight), fill from white walls.
- `{{METAPHOR}}` in `{{ACCENT_COLOR}}`, always blank: no letters, lines or drawings on any of it.
- Colleagues only as soft, out-of-focus silhouettes; laptop screens matte black or the real UI by composite.
- Cool-neutral grade, medium contrast.

## Shot list

30 s cut, 30.0 s.

| # | Seconds | Shot | What happens | Source |
|---|---|---|---|---|
| 1 | 0.0–2.0 | Medium | The team lead in front of `{{METAPHOR}}`, one piece falls. Line 1 from 0.2 s. | generated |
| 2 | 2.0–4.5 | Wide | The busy office; the logo small in a corner from 3.0 s. | generated |
| 3 | 4.5–7.0 | Conceptual | `{{METAPHOR}}` floats around the desk, a slow orbit. | generated |
| 4 | 7.0–9.5 | Medium | A laptop on the desk, the real UI composited on the screen, a push-in. | generated + recording |
| 5 | 9.5–13.0 | Fullscreen | The recording of `{{FEATURE_1}}`. | real recording |
| 6 | 13.0–15.5 | Signature ★ | A match cut: the floating `{{METAPHOR}}` lands in the same layout as the UI. | generated → recording |
| 7 | 15.5–18.5 | Fullscreen | The recording of `{{FEATURE_2}}`. | real recording |
| 8 | 18.5–21.0 | Medium | The team at the table, the lead nods, laptops closed. | generated |
| 9 | 21.0–23.5 | Wide | The office at dusk, the lead leaves on time. | generated |
| 10 | 23.5–26.0 | Fullscreen | The recording of `{{FEATURE_3}}`. | real recording |
| 11 | 26.0–28.0 | Logo | The logo animated on `{{PRIMARY_COLOR}}` in EffectCraft. | real |
| 12 | 28.0–30.0 | End card | `{{CTA}}`, `{{URL}}`, `{{OFFER}}`. | real |

The lengths add up to 30.0 s (2.0 + 2.5 + 2.5 + 2.5 + 3.5 + 2.5 + 3.0 + 2.5 + 2.5 + 2.5 + 2.0 + 2.0).

15 s cut, new from the same takes: 1 (0.0–1.5) · 2 with the logo (1.5–3.5) · 6 (3.5–6.0) · 5 (6.0–9.0) · 7 (9.0–11.0) · 11 and 12 (11.0–15.0); 1.5 + 2.0 + 2.5 + 3.0 + 2.0 + 4.0 = 15.0 s.

## Narration

One confident, warm narrator voice, never a clone of a real person. At most 2.5 words per second of each window; the brand's name spoken before 5.0 s in both cuts.

| Cut | Line | Window | Words at most |
|---|---|---|---|
| 30 s | 1 (the problem and the brand) | 0.2–4.0 | 9 |
| 30 s | 2 (what the product does) | 4.5–9.0 | 11 |
| 30 s | 3 (two features) | 13.0–18.0 | 12 |
| 30 s | 4 (`{{TEAM_BENEFIT}}`) | 21.0–25.5 | 11 |
| 30 s | 5 (`{{CTA}}`) | 26.0–28.0 | 5 |
| 15 s | 1 (the problem and the brand) | 0.2–3.4 | 8 |
| 15 s | 2 (what it does, one feature) | 3.8–8.6 | 12 |
| 15 s | 3 (`{{CTA}}`) | 11.2–14.5 | 8 |

## Sound

- Music with music-for-video: optimistic minimal synth-pop (about 108 BPM), ducked under the voice, the peak on the logo, ending on the last frame; a bounce per cut.
- Effects: the falling piece (1), paper moving in the orbit (3), a soft whoosh on the match cut (6).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 6, part 1 (fill the angle brackets from `commercial.md`):

```text
Image 1 = a frame of the real interface: copy the positions of its columns or blocks exactly, without any of its text. Image 2 = approved character reference, if the character is in frame. Scene: <look bible, verbatim>.
<The metaphor's pieces>, blank, in {{ACCENT_COLOR}}, hovering in front of a desk and arranged in exactly the layout of Image 1, soft daylight from <side>, the office soft behind. Cool-neutral grade, medium contrast, 16:9. No text, letters, lines or drawings on any piece, no logos, no screens with content.
```

## Craft rules

- The brand (logo or spoken name) and the problem are both clear by 4.5 s; checked on a frame at 4.0 s and in the line timings.
- The interface only from the real recordings; the metaphor always blank.
- The team lead is an actor in a role, never a named client or a testimonial; no client logos.
- No figure (customers, hours saved, percentages) unless `facts.md` states it with a source.
- The 1:1 is reframed shot by shot: the UI and the face whole, never cropped through; text inside each format's safe band (skill social-formats).
- Fullscreen recordings readable: never sped up beyond what a viewer can follow; in and out points in `commercial.md`.

## Checks

- A frame at 4.0 s of each cut shows the logo; line 1 names the brand before 5.0 s.
- No piece of the metaphor carries a letter or a line, zoomed in.
- Every frame of every screen is the real recording; the laptop composite holds frame by frame.
- Every figure found in `facts.md` with its source.
- The 1:1 opened at three frames per shot: nothing important cut off.
- Every narration clip's measured length inside its window.
- Exported lengths measured: 30.0 s and 15.0 s; loudness and true peak measured.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, format, file, poster, generated and real shots, AI-content labels.
