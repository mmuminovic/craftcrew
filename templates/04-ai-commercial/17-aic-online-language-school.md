---
name: Online language school, actor in role, real UI (30 s)
category: AI commercial
description: Education, online courses, schools or learning platforms where you must not show an invented "successful student"; a day-in-the-life of a fictional learner with real lessons and UI.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video
plan_first: false
---
Make a 30 s AI commercial (skill ai-commercial) for {{SCHOOL}} (an online {{LANGUAGE}} course). Angle: aspirational life + a "day in the life" of a character who learns on the go. The character is a fictional actor in a role: they say NOTHING about their own progress ("I was speaking in 3 months": no), there are no ratings, student counts or "success" unless they are my real, documented figures. Everything that is the course (lessons, app, teacher) is real material.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `ui/` rec-lekcija.mp4, rec-vjezba.mp4 (real screens, demo account)
- `nastavnik/` a short real clip of our teacher (with their written consent), or nothing
- `brand/` · `facts.md`: teaching format, lesson length {{MIN}} min, price {{PRICE}}, free trial lesson {{YES_NO}}, CTA "{{CTA}}"

=== CHARACTER AND LOOK BIBLE ===

A fictional adult ({{AGE}}) who does not resemble anyone real, plain clothing with no lettering, one reference. The world: a tram, a kitchen, a park, all in their own city with no signage. Morning→evening across the spot (the light changes only between scenes, on the cut). Palette: the brand color {{COLOR}} as an accent (scarf, mug), otherwise warm neutral tones. A generic phone, screen matte or a composite of the real UI.

=== SHOT LIST 30 s (total = 30.0 s) ===

- 1) 0.0–2.0 close-up: the character on a tram, an earbud in, lips silently repeating a word (hook). Super: "{{HOOK_SUPER}}".
- 2) 2.0–4.5 fullscreen rec-lekcija ({{IN_1}} → {{OUT_1}}).
- 3) 4.5–7.0 wide: the tram passes through the morning city (no signage).
- 4) 7.0–9.5 medium: the kitchen, the character makes breakfast, the phone propped up (UI composite).
- 5) 9.5–12.5 fullscreen rec-vjezba.
- 6) 12.5–15.0 SIGNATURE: a park, the character says one phrase in {{LANGUAGE}} to a passing tourist (fictional, seen from behind), who nods. Only if your tool does lip-sync; otherwise no speech, VO.
- 7) 15.0–17.5 real footage of the teacher ({{IN_N}} → {{OUT_N}}) or rec-lekcija with the teacher.
- 8) 17.5–20.0 macro: a pencil underlines a word in a notebook (the word is NOT readable: shallow focus).
- 9) 20.0–23.0 medium: evening, the character on a balcony, earbuds in, smiling to themselves.
- 10) 23.0–26.0 facts: "{{MIN}} min a day · {{FORMAT}}" as kinetic text over shot 9.
- 11) 26.0–28.0 logo animation.
- 12) 28.0–30.0 end card: "{{CTA}}" + {{URL}}.

=== NARRATION (~60 words) ===

An energetic but warm voice; the text from facts.md. No promises of results within a time frame ("fluent in 30 days": no).

=== SOUND, DELIVERY, CHECK ===

Music: upbeat indie pop at 112 BPM. SFX: tram, mug, birds.
skola_commercial_30s_1080x1920.mp4, _1920x1080.mp4; poster; WAV + .srt; prompts.md.
Check: no line from the character claims personal progress; the UI is real; the teacher is real with consent, or absent; no legible generated text (notebook, signage); the same character in every shot.

### AI generator prompt

*Key frame, shot 1 (hook):*

```text
Image 1 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; same face, hair and plain {{CLOTHING_COLOR}} jacket. Scene: morning tram interior, soft daylight through the window, warm neutral tones, scarf in {{BRAND_COLOR}}.
Close-up: the learner sits by the tram window, one plain wireless earbud in, eyes slightly up and to the side in concentration, lips parted mid-word as if silently repeating a phrase, the city a soft blur outside. Shallow depth of field, natural grain, vertical 9:16. No text, signs, ads or logos anywhere, no reflections in the window.
```

*Motion, shot 1 (2 s):*

```text
The learner silently mouths a short word twice, the second time with a small satisfied nod; the tram sways gently and the light flickers as it passes trees. Camera: handheld-feel close-up, a slight sway with the tram. Natural pace. Audio: tram rumble and a soft bell in the distance, no speech, no music. Face clear and natural. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- A short real clip of the teacher (5–10 s) builds more trust than any generated shot.
- If you have real, verifiable figures (students, ratings from a platform), give the source; without it the agent does not use them.
- Shot 6 without lip-sync works just as well with VO; the agent simply frames it so the mouth is not visible.
