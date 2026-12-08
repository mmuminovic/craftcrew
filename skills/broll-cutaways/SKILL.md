---
name: broll-cutaways
description: For adding b-roll, cutaways, product shots or overlay clips to a video that is already cut (talking head, UGC ad, testimonial) in FilmCraft - silent cutaways timed to the words from the transcript or SRT while the sound runs on. It never extends, re-cuts or re-voices the base.
---

# B-roll cutaways

The picture cuts away and comes back; the voice never stops. Cutaways lie **over** the base on a
track above it: the base's picture and sound stay where they are, and the finished video is
**exactly as long as the base**, to the frame. Placing a clip after the base, or inserting it
and pushing the rest along, is the failure this skill exists to prevent: the video gets longer and
the voice goes silent under the b-roll.

## Before you start

- **A finished, approved base.** The user has watched it and the cut is locked: b-roll is a polish
  pass. No base yet: say so and stop (skills `promo-video`, `voice-over` make one; a raw
  recording of someone talking is cut with `talking-head-edit` first); never shoot, generate or
  re-cut the base here.
- **Its words with timings:** FilmCraft's transcript of the base (step 2), or an `.srt` the user
  gives (or the voice-over's `.srt` from `narrate`). Every cutaway is placed from these timings,
  never by ear or by guess.
- **Captions go on last.** A cutaway covers whatever is burned into the base: if the base already
  has burned-in captions, ask for the version without them; captions are added after the
  cutaways, on a caption track above everything (step 6).

## Material: the b-roll

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

1. **The user's footage first**: the product in hand, in use, details, the place, screen
   recordings. Ask for it in the quiz when missing and this message may ask (`files`, `why`:
   "real shots of your product make the cutaways proof, not decoration").
2. **Free stock for settings and moods** (Pexels, Pixabay video): `fetch_file` with `source` and
   `license`; no editorial-only clips in an ad; never stock standing in for the product.
3. **Generated clips** from the user's AI video tool (prompts with the skill `video-prompts`):
   only after the base is approved, silent, one per window, a little longer than the window. A
   person in a cutaway is the same person as in the base (attach the base's frames as the
   reference) or nobody at all: no stranger's hands or skin.

## Steps

Check every command and its parameters with `app_commands` for FilmCraft first (the names below
are examples; they change between versions), and run them with `app_execute`.

1. **Open and measure the base.** A project (`file.newProject`), `file.import` with `paths`, an
   empty sequence (`file.newSequence` with `name`), then the base on V1 with its sound on A1 at 0
   (`timeline.place` with `matchSequence: true`, so the sequence takes its size and rate). `sequence.inspect`: write the
   base's exact length and frame rate into `cutaways.md`. Lock V1 and A1 (`timeline.setTrack`
   with `locked: true`) so nothing moves them.
2. **The words and their times.** The tool `transcribe` with the base's `path` (and `language`
   when you know it) writes an `.srt`, a `.words.json` (every word with `start_ms` and
   `end_ms`) and a `.txt` into the assets folder, with the speech model on this computer and
   without an app. Give FilmCraft the same words: `transcript.set` with `item` (the base's id
   in `project.inspect`) and `transcript` (the path of the `.words.json`; the hub sends the
   words in FilmCraft's ticks), then `transcript.inspect` shows the words with `start` and
   `end` in ticks (254 016 000 000 a second; divide) and `transcript.search` with `query`
   finds a word. FilmCraft's own `transcript.generate` with `items` (the base) and `language`
   does the same when `transcript.models` shows a speech model there. When `transcribe` says
   the speech model is missing, tell the user what it says (they install it in Settings ›
   Media tools): `transcript.downloadModel` is a download the user decides on too. From an `.srt` the user gave: `captions.import` with `path`,
   then `captions.list` for the timings (whole lines, not words: cut on line boundaries, or at a
   pause inside a line you can hear). Check a few times against the picture (`file.exportFrame`
   at a word's start).
3. **The cut plan, `cutaways.md`, shown to the user before anything is placed.** One row per
   cutaway: number, start, end, length, **the words it covers, quoted from the transcript**, the
   shot, the source (file, stock with license, a generated clip to make), and whether it is a
   full-frame cutaway or a panel. A cutaway whose words
   you cannot quote is a guess: drop it. Rules in › Where to cut away.
4. **Gather the b-roll** for every row (› Material) and check each clip is at least as long as
   its window from the in-point you want; a clip too short gets a shorter window or another clip,
   never a loop, a freeze or a slow-down to fill.
5. **Place the cutaways** on V2: `timeline.place` with `item`, `track: "V2"`, `time` (`seconds`
   or `frame`), `sourceIn`, `duration`, `audio: false`, `insert: false`: an overwrite on V2,
   nothing on V1 or A1 moves. Then for each:
   - fill the frame (`clip.fillFrame`); a clip of another shape is reframed on its subject
     (`effects.setParam` with `effect: "motion"`), never stretched, never letterboxed;
   - match it to the base's look: `lumetri.applyMatch` with `referenceTime` at a frame of the
     base, or the base's grade preset (`lumetri.applyPreset`);
   - a still gets a slow push-in (100 → 108 % over the window), so nothing sits frozen;
   - straight cuts in and out; no dissolves, no sound.
6. **Captions**, when the video gets them: `transcript.createCaptions` (or `captions.import` of
   the user's `.srt`), styled with `captions.setStyle` as the skill `promo-video` does (Build ›
   FilmCraft), the font from the skill `typography`. They run across the cutaways unchanged.
   Page sizes, placement per format and side files: skill `captions`.
7. **Check** (› Checklist), then a half-resolution preview: `file.exportMedia` with `path`,
   `format: "h264"`, `scale: 0.5` (and `burnCaptions: true` with captions; CraftCrew follows the
   export, and the answer comes when the file is complete), and a
   frame at the middle of every cutaway and of every return to the face (`file.exportFrame`).
   Offer two or three variations to react to (fewer cutaways, a different shot on one claim, a
   tighter run in the middle). Then the finals at full size, and save the project.

## Where to cut away

- **Cutaway, panel or nothing: decide per line and write why.** A **full-frame cutaway** when
  the frame is all speaker and the line names something to see (the product, a process, a
  comparison, a number). A **panel** when the base already leaves room beside the speaker (a
  picture-in-picture box, a split, an empty wall): the clip or graphic sits in that room, scaled
  and placed with the motion effect, clear of the speaker at every moment, and may stay far
  longer than a cutaway (15 s and more) because the face never leaves. **Nothing** when the
  line is about the speaker (an opinion, a feeling, their own story) or another cutaway is too
  close.
- **On the noun being named.** The cutaway starts at the start of the word it shows ("the
  **serum**", "my **commute**"), or up to 3–4 frames before it so the picture leads the word; it
  ends at a word's end or in a pause. **Never mid-word**: both cuts fall between words. A
  graphic that has to build first (a chart's axes, a card) may lead by about six frames, so
  that its key part lands on the word.
- **It shows what is being said now.** The product named → the product; a problem described → the
  problem. A shot that illustrates nothing in the sentence is filler: leave the face on.
- **The hook stays on the face.** The first sentence (at least the first 2–3 s), the face making
  its claim, is never covered: it is what makes people stay.
- **Claims, numbers and the verdict on the face**: "I've used it for three months", a price, a
  result, the recommendation and the CTA. Trust comes from the person saying it. The last beat
  ends on the face, never on b-roll.
- **Face, cutaway, face, cutaway.** Never two cutaways back to back; at least about 1 s of face
  between them. The b-roll may travel between places; the base never moves.
- **Lengths:** 1–1.5 s for most cutaways, up to about 2.5 s for a demo that needs it, never
  shorter than about 0.7 s (a flash reads as a mistake). About 4–6 cutaways per 15 s, covering
  35–50 % of the video. Fewer is fine for a calm piece; say why when you leave this range.
- **An arc, not a list:** for an ad, roughly problem → product up close → product in use →
  result, about two product shots for every three context shots.
- **Keep what the face does**: a laugh, a product held up to the lens, a pointing hand stay on
  screen; cut away where the face only talks.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `plan` | the base's length, the transcript and `cutaways.md` with every window, the quoted words and the shot | `cutaways.md` | every window quotes its words; the hook and the last beat stay on the face |
| `material` | a clip for every window: the user's footage, stock with its license, generated clips | a contact sheet of one frame per clip | every clip is at least as long as its window; the product is never stock |
| `preview` | the cutaways placed and matched on V2, a half-resolution export and a frame per window | the preview MP4 and the frames | the checklist passes; the length equals the base |
| `finals` | the full-size export (captions burned in when asked), the project saved | one frame per cutaway at full size | the checklist passes again on the final file |

## Checklist

- [ ] The final length equals the base's, to the frame (`sequence.inspect` and the export).
- [ ] V1 and A1 untouched: same in and out points as at the start; no cutaway carries sound.
- [ ] Every cut in and out falls between words; every window quotes the words it covers.
- [ ] The hook, the claims and the last beat are on the face; the face returns between
      cutaways.
- [ ] Lengths and count inside the range above, or the reason said.
- [ ] Every full-frame cutaway fills the frame (a panel stays in its room, clear of the
      speaker), matches the base's color, nothing stretched or looped.
- [ ] People in cutaways are the base's person or nobody; stock has its license in `SOURCES.md`.
- [ ] Captions (if any) above the cutaways, matching the words, in the planned font.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<campaign>_broll_<length>s_<w>x<h>.mp4` (the base's name with `_broll` is fine), the preview
`…_preview.mp4`, the plan `cutaways.md`; new versions `-v2`, never over a file.

## At the end

The table from `cutaways.md` (window, quoted words, shot, source), the base's length and the
final's, the coverage in percent, which clips came from the user, the web (source, license) and
the user's AI tool, and what footage would make the next cut better (a real shot of the product
in use where you had to use stock).

Parts adapted from agent-skills by NOVO SpA (MIT; the license is in NOTICE.md next to this file).
