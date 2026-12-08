---
name: shorts-cutdowns
description: For short vertical clips (Shorts, Reels, TikTok) cut out of a long video, podcast, talk or webinar in FilmCraft - 8-12 candidates scored from the transcript with their time ranges, the user picks, then each is cut on sentence ends, reframed to 9:16 and captioned.
---

# Shorts from a long video

A short cut out of a long video is not a clip of its best moment. It is a moment that **works
without the video around it**: it opens on a complete thought, something turns inside it, and it
ends on a line. That is a much smaller set than "the good parts", and finding it is reading
work, done on the transcript before anything is cut.

Two rules:

- **The long video is never changed.** Each short is its own sequence built from a piece of it.
- **Nothing is cut before the user has picked.** The candidates go to the user as a table with
  their time ranges, scores and reasons; only the chosen ones are built.

Tightening a talking take is in the skill `talking-head-edit`; captions in `captions`; sizes,
safe zones and export settings in `social-formats`; how things move in `motion-direction`.
CraftCrew never publishes: it hands over the files and the text to post with them.

## Material first

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **The long video** in its best quality (a 4K or 1080p file reframes to 9:16 far better than a
  download from a platform), and separate camera files if it was a multi-camera recording.
- **What it is for**: reach for the channel, a teaser that sends people to the full video, or
  clips for an ad. A teaser may end on an open question; a standalone short may not.
- **The platforms** and how many shorts are wanted; the brand's caption style if it has one.

When this message may ask: the goal as a `choice`, and the original file as a `files` question
when only a link or a compressed copy is there.

## Steps

Check every command and its parameters with `app_commands` for FilmCraft first (the names below
are examples; they change between versions), and run them with `app_execute`.

1. **Open and measure.** `file.newProject`, `file.import` with `paths`, a sequence `full` with
   the video on V1 and A1 (`file.newSequence`, `timeline.place` with `matchSequence: true`),
   its tracks locked (`timeline.setTrack` with `locked: true`). `sequence.inspect`: length,
   size and frame rate into `shorts.md`.
2. **Transcribe all of it**: the tool `transcribe` with the video's `path` (and `language`
   when you know it) writes an `.srt`, a `.words.json` (every word with `start_ms` and
   `end_ms`) and a `.txt` into the assets folder, with the speech model on this computer and
   without an app. Give FilmCraft the same words: `transcript.set` with `item` (the clip's id
   in `project.inspect`) and `transcript` (the path of the `.words.json`; the hub sends the
   words in FilmCraft's ticks), then `transcript.inspect` shows them with their `start` and
   `end` in ticks (254 016 000 000 a second) and the transcript commands of step 8 work on
   them. FilmCraft's own `transcript.generate` with `items` and `language` does the same when
   `transcript.models` shows a speech model there, and with `diarize` it tells two or more
   speakers apart (the words file of `transcribe` names none). When `transcribe` says the
   speech model is missing, tell the user what it says (they install it in Settings › Media
   tools). Read the whole `.txt` once before marking anything.
3. **What kind of picture it is**, from a few frames (`file.exportFrame`): one person talking,
   a screen recording, two people, or slides with a speaker. It decides the reframing (›
   Reframing to 9:16).
4. **Find and score the candidates** (› What makes a candidate, › Scoring): 8–12 for a long
   video (about one for every 3–5 minutes; fewer when the source is short), 15–55 s each, not
   overlapping, on different points of the video. Each gets its **time range from the
   transcript's word times**, with the first and the last words quoted.
5. **The candidate table**, in `shorts.md`, best first:

   | # | In → out | Length | Score | Opens with (quoted) | Ends with (quoted) | New first line on screen | Why it stands alone |
   |---|---|---|---|---|---|---|---|

   Under it, the five scores of each candidate and anything the user must know (a name that
   needs context, a claim that needs its source). Mark each range on the `full` sequence with
   `markers.addRange` (`name`: the number, `comment`: the reason), so it can be looked at in
   FilmCraft. **Stop and show the table. Nothing is cut.** The user picks by number, moves a
   start or an end, or asks for other candidates.
6. **Snap the chosen ranges** (› Where it starts and ends) and write the final in and out next
   to the first ones in `shorts.md`, with the difference.
7. **Build each short as its own sequence**: `file.newSequence` with `name`, `width: 1080`,
   `height: 1920` and the source's `fps`; the piece of the long video on V1 and A1 at 0
   (`timeline.place` with `item`, `sourceIn`, `duration`, `insert: false`); then the reframing.
8. **Tighten inside the short** only where it drags: pauses over about a second and fillers
   out (`transcript.removePauses` with `keepSeconds` 0.2, `transcript.removeFillers`, by the
   rules of `talking-head-edit` › Where the cut goes). What was said is never reordered so
   that it means something else.
9. **The first two seconds** (› The first line and the loop): the picture already on the
   speaker mid-thought, the new first line as text on screen in different words from the
   spoken one (`graphics.newText`, the font from the skill `typography`, inside the safe band).
10. **Keep it moving:** something changes every 2–4 s: a change of shot size on a cut, a
    keyword on screen, a cutaway (skill `broll-cutaways`), a new speaker. One kind of change at
    a time, in one motion character (`motion-direction`).
11. **Captions** as short pages with the skill `captions`, the same style on every short of the
    batch.
12. **Preview** each short at half resolution (`file.exportMedia` with `scale: 0.5`; the hub
    follows the export itself) with frames at 0.0, 1.0 and 3.0 s and the last frame. Then the
    finals: 1080 × 1920, H.264, AAC, about −14 LUFS, `burnCaptions: true`. One file serves
    Shorts, Reels and TikTok when everything sits inside the safe band common to all three
    (skill `social-formats`); make a platform's own version only when its length limit or its
    safe zone demands it.

## What makes a candidate

All three, or it is not a short:

1. **It opens on a complete thought.** If the first sentence needs the minute before it ("as I
   said", "going back to that", a "he" or "it" with no name), it is not one, unless starting
   one sentence later fixes it.
2. **Something turns in it**: a claim and what proves or complicates it, a problem and the way
   out, a question and its answer, a story and its point.
3. **It ends on a line**: a punchline, a result, a clear next step, a full stop. Not a
   trail-off, not "and another thing".

Prefer the moment where the speaker comes alive (a strong opinion, a surprise, a laugh, an
honest failure) over the moment that only summarizes.

## Scoring

Five scores from 0 to 100, then the weighted sum. Show only candidates at 60 or above; with
fewer than three, say so rather than padding the table.

| Score | Weight | High | Low |
|---|---|---|---|
| **Hook** | 0.30 | the first sentence is a bold or contrarian claim, an open question, an exact promise ("the three steps I used…"), a number, a name people know, "I tested…" | "so today I want to talk about…" |
| **Stands alone** | 0.25 | a whole small story: setup, development, resolution; nothing refers outside it | needs what came before; starts or ends mid-thought |
| **Emotion** | 0.20 | conviction, a surprise, real humor, honesty about a failure | a flat recital of facts |
| **Value** | 0.15 | a step-by-step method, a framework with an example, a specific number or finding per few seconds | general advice; more than a third of it is filler or repetition |
| **Payoff** | 0.10 | a punchline or a reveal, a specific next step | fades into the next topic |

Total = hook × 0.30 + stands alone × 0.25 + emotion × 0.20 + value × 0.15 + payoff × 0.10.
The score orders the table; it does not replace the three conditions above.

## Where it starts and ends

- **Start** at the start of a sentence: the first word's start minus 0.10–0.15 s, never
  mid-word. If the sentence opens with "and", "so" or "but", start after it when the words
  allow a clean cut.
- **End** at the end of a sentence: the last word's end plus about 0.3 s. If the sentence
  finishes within 3 s after the chosen out, extend to it; never stop mid-sentence.
- Both cuts sit in a pause where there is one near. Snap to the frame grid.
- **Length:** 15–55 s. Under 15 s there is rarely a turn; over 55 s it must earn every second.
  20–35 s is the safest range for a first batch.

## The first line and the loop

- The long video's sentence assumes a viewer who has been watching. The short gets **a new
  first line as text on screen** for the first 2–3 s: it says what the viewer will get, in
  other words than the speaker's, and it promises only what the clip delivers.
- A stronger spoken opening may exist inside the clip: one or two seconds of the payoff placed
  at the very start as a cold open, then the clip from its beginning. Use it only when it is
  clearly a preview, never to make the speaker appear to say something else.
- No voice is added and no words are put in the speaker's mouth; a new spoken hook needs the
  user to record it.
- **The loop:** where it fits, the last line sets up the first, so the replay feels like the
  answer. End on the last word's frame plus a short breath, no "thanks for watching", no fade
  to black, no end card longer than a second (a teaser may carry "full video on the channel"
  as a line of text over the last second).

## Reframing to 9:16

| The picture | In the 1080 × 1920 frame |
|---|---|
| one person talking | fill the height (`clip.fillFrame`), then move the clip so the face is centered with the eyes in the upper third (`effects.setParam` with `effect: "motion"`); when the person moves, a new framing at a cut, or two eased position keys, never a constant slide |
| a screen recording | do not fill: the recording across the full width in the middle, zoomed on the part being talked about (1.5–1.8 times, moved with the cursor at cuts), a blurred and enlarged copy of itself or the brand's color behind, the first line above it |
| two people | cut between a framing of each at the changes of speaker (from the transcript's speakers), or stack them, one above the other, when they answer each other fast |
| slides with a speaker | the slide across the width on top, the speaker below; a slide's small text is replaced by its one line as text on screen |

Nothing is stretched or squeezed. A crop that loses what the speaker points at is a wrong
crop: use the stacked layout instead. Check a frame at the start, the middle and the end.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `candidates` | the long video measured and transcribed; `shorts.md` with 8–12 candidates: time range from the transcript, quoted first and last words, five scores, new first line, reason; ranges marked on `full`; nothing cut | the candidate table | every candidate passes the three conditions and has its time range; the user has picked |
| `previews` | a 9:16 sequence per chosen short: snapped, reframed, tightened, first line on screen, draft captions; a half-resolution export and four frames of each | the previews and a contact sheet of the frames | every short starts and ends on a sentence; faces and screens are whole; the first line is readable on frame 0 |
| `finals` | every short at full size with captions, a poster frame each, `shorts.md` with a title and a description line per short, the project saved | one frame per short and the list of files | the checklist passes; names as below |

## Checklist

- [ ] The long video's file and the `full` sequence are unchanged; each short is its own
      sequence.
- [ ] Every short was picked by the user from the table; its in and out come from word times
      and fall on sentence boundaries.
- [ ] It makes sense to someone who never saw the long video: no "as I said", no name without
      an introduction.
- [ ] The first line is on screen on frame 0, readable at phone size, and true to the clip.
- [ ] Something changes at least every 4 s; no effect on every cut.
- [ ] 1080 × 1920, nothing stretched; the face, the screen or the slide is whole; text and
      captions inside the safe band.
- [ ] Captions match the words, one style across the batch (skill `captions`).
- [ ] It ends on a line; no black frame, no long end card; the loop works where one was
      planned.
- [ ] Sound even across the batch, about −14 LUFS; no music the user did not give or ask for.
- [ ] Nothing was posted anywhere.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<video>_short-<nn>_<length>s_1080x1920.mp4` (two digits, in the order of the table), a
platform's own version `…_<platform>_…`, the poster frame as PNG with the same name, the plan
`shorts.md`; new versions `-v2`, never over a file.

## At the end

A table: number, time range in the long video, length, score, first line, file. Then, per
short, a title (at most 40 characters so it is not cut off) and one description line; which
candidates were left out and why; what was tightened inside each; and what would make the next
batch better (the original file instead of a compressed copy, separate camera files, a spoken
hook recorded for the best clip).

Parts adapted from claude-shorts by Daniel Agrici (MIT; the license is in NOTICE.md next to
this file).
