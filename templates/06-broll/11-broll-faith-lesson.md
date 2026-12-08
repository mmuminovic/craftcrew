---
name: Lesson on a faith or tradition – dignified cutaways (9:16 + 16:9)
category: B-roll
description: A teacher of a faith or tradition gives a short lesson to camera: lays few, calm, respectful cutaways from the user's own footage in FilmCraft, every quotation of scripture or teaching kept on the face with its exact text and source in the captions, nothing generated, no music unless the user wants it; 9:16 and 16:9, the length unchanged.
skills: broll-cutaways, typography, social-formats
plan_first: false
---
Lay calm, respectful cutaways over the finished lesson `{{BASE_VIDEO}}`, in which `{{SPEAKER}}` teaches about `{{TOPIC}}` in the `{{TRADITION}}` tradition, in FilmCraft: few cutaways, only on everyday things the lesson names, from the user's own footage, while the voice runs on; every quotation stays on the teacher's face, and the captions show it exactly as the user's verified text gives it, with its source. The words, the base and the length stay as they are. Use the broll-cutaways skill for the method, typography for the captions and social-formats for the formats.

## Inputs

- `{{BASE_VIDEO}}` — the finished, approved lesson in 9:16 without burned-in captions (required). Its size, frame rate and length are read from the file.
- `{{SECOND_BASE_VIDEO}}` — the same cut in 16:9 (optional; default: the 16:9 is MISSING).
- `{{TRANSCRIPT}}` — an `.srt` of the base (optional; default: FilmCraft's transcript, corrected against `lesson.txt`).
- `{{SPEAKER}}` — the teacher, named and titled as they wish (required).
- `{{TRADITION}}` — the faith or tradition, in the community's own name for it (required).
- `{{TOPIC}}` — the lesson's subject (required).
- `{{OCCASION}}` — the season or day the lesson is for (optional; its dates only from a source the user gives).
- `{{LANGUAGE}}` — of the speech and captions (default: detected from the base).
- `{{BODY_FONT}}` — the captions font (default: from `brand/`); a script other than the captions' own only from a font or file the user gives.
- `{{SLUG}}` — the short name every file starts with (default: from the topic).
- Material in `{{MATERIAL_FOLDER}}`:
  - `lesson.txt` — the lesson's text, with every quotation exactly as it must read and its source (required when the lesson quotes).
  - `terms.txt` — the community's own spelling of its terms (optional).
  - `broll/` — the user's own footage of the everyday things the lesson speaks of; places of worship only from the outside and with `permissions.txt`.
  - `brand/` — the fonts and the logo of the teacher or organization.

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION and MISSING lines, and what you chose not to show and why.
2. `cutaways.md` — the base's measured size, frame rate and length; one row per cutaway (start, end, length, quoted words, shot, file); every quotation's window with its source; the coverage sum.
3. `{{SLUG}}_broll_<length>s_1080x1920.mp4` and, with `{{SECOND_BASE_VIDEO}}`, `{{SLUG}}_broll_<length>s_1920x1080.mp4`, captions burned in; `<length>` the base's length in whole seconds.
4. A half-resolution preview of each; the saved FilmCraft project.
5. `review.md` — the checks below with their results.
6. `handoff.md` — the shots worth filming for future lessons, and any quotation or term to confirm with the teacher.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for every choice, MISSING for every gap. If the base is missing, or the lesson quotes and `lesson.txt` is missing, stop here and list what is needed.
2. Open and measure the base in FilmCraft as the broll-cutaways skill does; write its size, frame rate and length into `cutaways.md`; lock V1 and A1 (and the 16:9 base in its own sequence).
3. Get the words with their times; correct every term against `terms.txt` and every quotation against `lesson.txt`; check three words against the picture.
4. Mark every quotation's window; plan the cutaways in `cutaways.md` (below), each quoting its words.
5. Pick a clip from `broll/` for every window; a window without a fitting, respectful shot gets no cutaway.
6. Place the cutaways on V2 as the skill does, color matched to the base, straight cuts, no effects.
7. Captions last: quotations exactly as in `lesson.txt`, with the source after them.
8. Render the previews and a frame from the middle of every cutaway; review against **Checks**, fix, render the finals, write `review.md` and `handoff.md`.

## Where the cutaways go

- The hook and every quotation of scripture or teaching on the face, never over b-roll.
- Everyday things the lesson names (a table being set, a lamp, a walk, a gathering seen from afar): the user's footage of exactly that.
- An app or a resource the lesson recommends: a real screen recording, briefly, only if the material provides it.
- The last sentence on the face.
- Coverage 25–35 %, cutaways of 1.5–2.5 s; the count follows from the measured length: coverage × length ÷ average cutaway length (30 % of 60 s with 2 s cutaways is 9).

## Craft rules

- Nothing generated: no people, places, script, symbol or sacred text.
- Sacred texts and objects only from the user's own footage, shown as the community would show them; no legible page in close-up unless the user's material is exactly that.
- Worship is never a prop: no shots of people praying or of rites as decoration.
- A place of worship only from the outside, with permission, and only when the lesson speaks of it.
- No music by default; at most quiet room tone, and music only if the user asks and the tradition allows it.
- The teacher's words are not cut or reordered; the final is the base's length to the frame.
- Captions inside the safe area of each format, unchanged across the cutaways.

## Checks

- Each final's length equals the base's to the frame; V1 and A1 unchanged.
- Every quotation on the face (a frame from each) and in the captions character for character as in `lesson.txt`, with its source.
- Every term spelled as in `terms.txt`; every cutaway traced to `broll/`; places of worship covered by `permissions.txt`.
- No generated element, symbol or script in any frame.
- Every cut between words; the coverage sum inside 25–35 %, or the reason stated; no fallback font.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with the table: window, quoted words, shot, file, and the coverage in %.
