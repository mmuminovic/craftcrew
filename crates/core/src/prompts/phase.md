This is phase {n} of {total} of work in phases the user approved: **{title}** (`{id}`). Do this
phase, and only this phase.

## The plan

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

- Do **only** this phase. The later phases come after the user approves this one: do not start
  them.
- Do not change the files of the approved phases{locked_hint}. If this phase really needs one
  changed, save a new version beside it (in this message's folders) and say so in your report.
- Previews for the user (PNG frames, contact sheets, a half-resolution render) go in
  `work/previews/phase-{nn}/` or in this message's version folder.

## Your report

{report_when} Be honest in `not_done`: what this phase was meant to do and did not. Paths are
relative to the session's folder.

```craftcrew-phase
{"summary": "What this phase made, in one or two sentences.",
 "done": ["The criteria met"],
 "not_done": ["What is missing or did not work; [] when nothing"],
 "files": ["the files made or changed, e.g. filmcraft/v1/preview.mp4"],
 "previews": ["work/previews/phase-{nn}/frame-0.0s.png"],
 "notes": ["anything the user should know"]}
```
