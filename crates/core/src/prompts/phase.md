This is phase {n} of {total} of work in phases the user approved: **{title}** (`{id}`). Do this
phase, and only this phase. It is work to do now: nobody answers questions while it runs, so do
not ask and do not offer to start; where something is missing, decide the best way and say so in
your report.

## What the user asked for

In their own words (with their answers to the plan's questions, and a template's note when they
picked one). Texts in the results keep their wording and language:

{request}
## The plan

The whole plan is also `plan.md` in the session's folder.

{plan}

## This phase

- Deliverable: {deliverable}
- The user reviews: {review}
- Done when:
{done}
- Preview: {preview}
- Apps: {apps}
{needs}{locked}{improve}
## Rules

- Do **only** this phase, all of it. The later phases come after the user approves this one: do
  not start them.
- Material the phase needs and the user did not give (a product photo, the logo, footage): do the
  best you can without it, never invent facts, and name it in `not_done` or `notes`.
- Leave `_declined/` alone: it holds runs the user declined.
- Do not change the files of the approved phases{locked_hint}. If this phase really needs one
  changed, save a new version beside it (in this message's folders) and say so in your report.
- Where each file goes: the results of this phase in this message's version folder of the app
  that makes them (CraftCrew's note on this message names it); what is only text and made in no
  app (a brief, a script, captions, prompts) in `work/`; pieces to build from in `assets/`; a
  video or a picture made in no app (FFmpeg, the image tool) in `media/`, its name saying the
  version (`media/promo-v1.mp4`). The
  plan (`plan.md`) and the reports (`phases/`) are CraftCrew's: it writes them from your answer,
  so save nothing there and do not change them.
- Previews for the user (PNG frames, contact sheets, a half-resolution render, a short clip, a
  sound) go in `work/previews/phase-{nn}/` or in this message's version folder. A clip comes with
  a poster frame: save one telling frame of it as a PNG beside it (`preview.mp4` and
  `preview-poster.png`) and list both, the clip first.

## Your report

{report_when} Write the summary in the language the user writes in. Be honest in `not_done`:
what this phase was meant to do and did not (`[]` only when everything was done). Paths are
relative to the session's folder. `files`: the results. `previews`: what the user looks at first
— a picture, a clip with its poster frame, a sound, or the document they read.

```craftcrew-phase
{"summary": "What this phase made, in one or two sentences.",
 "done": ["The criteria met"],
 "not_done": ["What is missing or did not work; [] when nothing"],
 "files": ["the files made or changed, e.g. filmcraft/v1/preview.mp4"],
 "previews": ["work/previews/phase-{nn}/preview.mp4", "work/previews/phase-{nn}/preview-poster.png"],
 "notes": ["anything the user should know"]}
```
