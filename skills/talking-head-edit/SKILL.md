---
name: talking-head-edit
description: For a raw recording of someone talking to camera (a reel, a YouTube talk, a founder or expert clip) to edit in FilmCraft - best take per sentence, pauses and fillers out, jump cuts hidden, graphics and cutaways, captions, with the cut list approved before any cut.
---

# Talking-head edit

People record the way people talk: a sentence, a second try, a run that finally lands, then the
whole thing once more when they have warmed up. The recording is the script said two or three
times, with the fluent versions toward the end. The job is to pick **one version of every
sentence**, lay them back to back in the order of the script, and then decide what the picture
shows while the voice runs.

Two rules hold everything else:

- **The recording is never changed.** Its file stays as it is and so does a sequence that holds
  it whole. The edit is a new sequence built from pieces of it.
- **Nothing is cut before the user has seen the cut list.** Takes are chosen from the
  transcript's table, never by scrubbing, and the table goes to the user first.

General editing (assembling many clips, rhythm against music, grading) is the skill
`video-editing`; cutaways over a finished cut are `broll-cutaways`; captions are `captions`; how
things move is `motion-direction`. Short clips out of a long video are `shorts-cutdowns`.

## Material first

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **The recording**, in the best quality there is. A 4K recording gives a wide and a tight shot
  from one camera with no loss in a 1080 sequence.
- **The script**, if there was one: it says which sentences were meant. Without it, rebuild it
  from the fullest take and mark it as your reconstruction.
- **Where it goes** (a reel, a YouTube video, a course) and the **length** wanted: a reel is
  usually 45–75 s; a talk keeps its length minus the dead air.
- **The speaker's own pictures** for the graphics and cutaways: screen recordings, the product,
  photos. The best b-roll is the user's world; a stranger from a stock site is the worst.

When this message may ask (see your instructions): the script as a `files` question, and the
target length as a `choice`. Otherwise go on with what the recording gives and say so.

## Steps

Check every command and its parameters with `app_commands` for FilmCraft first (the names below
are examples; they change between versions), and run them with `app_execute`.

1. **Open and measure.** `file.newProject`, `file.import` with `paths`, a sequence named `raw`
   (`file.newSequence`) with the recording on V1 and A1 at 0 (`timeline.place` with
   `matchSequence: true`). `sequence.inspect`: the length, the frame rate and the size go into
   `cuts.md`. Lock its tracks (`timeline.setTrack` with `locked: true`): `raw` is never edited.
2. **Transcribe the whole recording.** The tool `transcribe` with the recording's `path` (and
   `language` when you know it) writes an `.srt`, a `.words.json` (every word with `start_ms`
   and `end_ms`) and a `.txt` into the assets folder, with the speech model on this computer
   and without an app; read the `.txt` first. Give FilmCraft the same words: `transcript.set`
   with `item` (the clip's id in `project.inspect`) and `transcript` (the path of the
   `.words.json`; the hub sends the words in FilmCraft's ticks), then `transcript.inspect`
   shows every word with its `start` and `end` in ticks (254 016 000 000 a second) and the
   transcript commands of step 5 work on them. Otherwise:
   - `transcribe` says the speech model is missing: tell the user what it says (they install
     it in Settings › Media tools). FilmCraft's own `transcript.generate` with `items` and
     `language` does the same when `transcript.models` shows a speech model there;
     `transcript.downloadModel` is a download the user decides on too.
   - two speakers who have to be told apart: `transcript.generate` with `diarize`, since the
     words file of `transcribe` names no speakers.
   - an `.srt` the user gives (`captions.import`, then `captions.list`): lines, not words, so
     every cut falls on a line boundary.

   Read all of it before deciding anything. Speech models merge a restart into one clean
   sentence and invent a line over silence: a word that lasts seconds, or a long stretch with
   few words, hides a retake. Check those places on a frame (`file.exportFrame`) and mark them.
3. **The take table**, in `cuts.md`. Number the sentences of the script. Tag every stretch of
   the transcript with the sentence it is a take of, or `x` (a restart, "okay, again", an
   abandoned start). For each sentence list its takes with their times and quoted words, and
   choose (› Choosing a take). Lines never said do not appear, not even as text on screen: if
   the script had a joke the speaker did not deliver, say so.
4. **The cut list**, in `cuts.md`, one row per piece: number, in and out in the recording,
   length, the words quoted, and a note (a pause shortened, a filler out). In and out come
   from word times (› Where the cut goes). Add up the lengths: the recording's length, the
   cut's, and the target. **Stop here and show the user `cuts.md`** (the take table and the cut
   list). Nothing has been cut.
5. **Build the cut** once the list is approved: a new sequence `cut` with the recording's size
   and rate, and every row placed back to back on V1 and A1 (`timeline.place` with `item`,
   `seconds`, `sourceIn`, `duration`, `insert: false`). Picture and sound are placed as one
   piece at the same frame-snapped times, never cut separately. A single clean take with only
   pauses to remove: place it whole in `cut`, then `transcript.removePauses` (`minSeconds`
   about 0.8, `keepSeconds` 0.2) and `transcript.removeFillers` there; the list of what they
   will remove is still shown first.
6. **Audit the rough cut.** Export a half-resolution preview (`file.exportMedia` with
   `scale: 0.5`; the hub follows the export itself) and a frame on each side of every join.
   Then read the cut's own words, from `transcribe` with the preview's `path` (or from
   `sequence.transcribe`, when FilmCraft has its speech model), against the script: a phrase
   said twice, a word missing at a join, a sentence that starts mid-breath. Fix the row in
   `cuts.md` and the piece on the timeline, and export the preview again.
7. **Hide the joins** (› Jump cuts): a change of shot size, a cutaway or a graphic over the
   join, a short dissolve where the frames almost match. Not a zoom on every cut.
8. **Decide what the picture shows**, line by line (› Speaker, overlay, cover), in a second
   table in `cuts.md`: time, the words, the treatment, what is on screen, its source. Build the
   overlays as graphics above the cut (FilmCraft `graphics.newText`, shapes, the user's
   pictures; designed scenes from EffectCraft brought in with `transfer` or `file.import`), and
   cutaways with the skill `broll-cutaways`. Moves follow the skill `motion-direction`.
9. **Sound.** The voice first: `essentialSound.setType` with `dialogue`, then
   `essentialSound.autoMatch` for an even level, and noise repair only when it is needed
   (`essentialSound.set`). Music and effects after the voice is fixed (skill `music-for-video`):
   the music ducks under every spoken line (`essentialSound.generateDucking`), sound effects
   belong to graphics, not to cuts, and are few.
10. **Captions last**, above everything, with the skill `captions`.
11. **The tail.** The picture runs to the very end of the sound: hold the last frame 0.3–0.5 s
    under the music's tail (`file.exportFrame` with `import: true`, the still placed after the
    last piece), so a looping player never flashes black. For a reel, the last line can lead
    back into the first.
12. **Finals** at full size (`file.exportMedia`, `burnCaptions: true` when captions are burned
    in, about −14 LUFS), a poster frame, the project saved.

## Choosing a take

- It says what the script meant; the live wording usually beats the written one.
- Fluent: no stumble inside the sentence, no filler the speaker would cut.
- **Later over earlier**, all else equal: people warm up.
- **A run stays a run.** When several sentences came in one breath, take the run as one piece
  rather than the best version of each: the delivery stays continuous and there is one cut
  instead of four.
- A line from another run is fine for a one-liner that landed only once, when the framing and
  the light match. A change of light cannot be hidden.
- Glances, blinks and small nods are part of talking and stay. Prefer the take with fewer real
  look-aways (eyes off the lens for more than half a second), and do not cover every glance
  with b-roll: the speaker is the reason people watch.

## Where the cut goes

- **In** = the start of the first word minus 0.10–0.15 s. **Out** = the end of the last word
  plus 0.20–0.30 s, and never later than the start of the next word spoken. Snap both to the
  frame grid.
- About **0.2 s of breath** stays between sentences. Cutting flush against speech makes the
  speaker sound out of air.
- **Pauses:** under 0.5 s they are the speaker's rhythm and stay; over about 1 s they are
  shortened from the middle, leaving a breath on each side. A pause before a point that needs
  it stays.
- **Fillers** ("um", "so, yeah", a sentence restarted) go when both cuts fall between words.
  A filler welded to the next word stays: a clipped word is worse than an "um".
- Cut on word times, never on the transcript's sentence blocks, and never mid-word.
- When something with its own sound follows a line (a sound effect, a reaction), leave
  0.6–1 s after the last word, so the two do not sit on top of each other.

## Jump cuts

- First choice: **a change of shot size.** The piece after the cut is the tight shot (110–125 %
  on the clip's motion effect, `effects.setParam` with `effect: "motion"`, reframed so the eyes
  stay on the same line), the next one wide again. Alternate; do not zoom further each time.
- A **cutaway or a cover graphic** over the join hides it completely.
- A **short dissolve** (about 6 frames) only where the two frames almost match.
- At most **three** fast punch-ins used as a joke or an accent in a reel.
- Almost every cut is a plain hard cut. Shots average about 3 s; a transition effect on every
  join is the mark of an amateur edit.

## Speaker, overlay, cover

For every line, one of three:

| Treatment | The picture | Use it for |
|---|---|---|
| **Speaker** | the person alone | the first line, an opinion or a story, an emotional beat, the call to action, the last line |
| **Overlay** | the person, with one thing drawn over the shot: a keyword, a number counting up, an icon, a logo, a short list building | a line with one concrete thing worth seeing while the speaker is still worth watching |
| **Cover** | a full-frame graphic or cutaway while the voice carries on | numbers and comparisons, a process, how something works, a screen, anything with three or more parts |

- **Open on the speaker and close on the speaker.** The strap with their name and role is the
  skill `lower-thirds`.
- No stretch of speaker alone longer than about 8 s; a cover runs 3–8 s, and the speaker
  returns for at least 2 s between covers, or the film becomes a slideshow with a voice.
- A line that does not need a picture gets none: speaker is a choice, not a gap. Covers and
  cutaways together are about 20–35 % of the length.
- Overlays stay off the face: note where the head is on a few frames and keep graphics in the
  top or bottom third or at the sides. One idea on screen at a time; it leaves when the line
  moves on.
- **Words on screen are words the speaker says**, or names and numbers from the user's
  material. Never an invented figure, claim or quote.
- **Timing, per element:** something the eye can prepare for (a chart's axes, a card, a
  structure) leads the word by about six frames; a new fact (an amount, a price, a rank) is
  readable exactly on its word; a punchline or an answer waits for the word that reveals it.
  Changes of treatment fall on line boundaries, between words.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `cut-list` | the recording measured and transcribed, and `cuts.md` with the take table and the cut list (in, out, quoted words, lengths); nothing cut | `cuts.md`: the chosen takes and the cut list | every sentence has one chosen take; every in and out falls between words; the lengths add up to the target |
| `rough-cut` | the `cut` sequence built from the approved list, its transcript, a half-resolution preview and a frame on each side of every join | the preview and the cut's transcript | no phrase twice, no clipped word; the length is the planned one; `raw` is untouched |
| `picture` | joins hidden, the treatment table, overlays, covers and cutaways placed, the voice leveled | a contact sheet with one frame per change of treatment, and a new preview | it opens and closes on the speaker; nothing sits on the face; every word on screen was said |
| `finals` | captions (skill `captions`), music and effects, the full-size export, a poster frame, the project saved | one frame per caption style and the last half second | the checklist passes |

## Checklist

- [ ] The recording's file and the `raw` sequence are unchanged; the cut is its own sequence.
- [ ] `cuts.md` holds the take table, the cut list and the treatment table, and matches the
      timeline.
- [ ] Every cut falls between words, with a breath left; no word clipped, no phrase twice (the
      cut's own transcript was read).
- [ ] Picture and sound are in sync at the last piece (a frame where a "p" or "b" is said).
- [ ] Joins: mostly hard cuts with a change of shot size; at most three accent punch-ins; no
      effect on every cut.
- [ ] Opens and closes on the speaker; no speaker-only stretch over about 8 s; covers 3–8 s.
- [ ] No graphic on the face; every word and number on screen comes from the speech or the
      user's material.
- [ ] The voice is even and clear above the music; nothing with sound sits on a word.
- [ ] The picture runs to the end of the sound; the last 0.4 s is not black.
- [ ] Captions match the words (skill `captions`); the planned fonts, no fallback
      (`graphics.fonts.used`).
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<name>_edit_<length>s_<w>x<h>.mp4`, the preview `…_preview.mp4`, the plan `cuts.md`; new
versions `-v2`, never over a file. The project is saved in the session's folder.

## At the end

The recording's length and the cut's; how many sentences, how many takes were on offer and which
runs were kept whole; what was removed (pauses, fillers, restarts, in seconds); the treatment
table (time, words, treatment, source); anything in the script that was never said; and which
footage of the user's own would make the next edit better.

Parts adapted from ghost-editor by kurbaitaev, which builds on talking-head-reel by mariagorskikh
(both MIT; the licenses are in NOTICE.md next to this file).
