---
name: youtube-package
description: For the packaging of a YouTube video - title options within the 60 and 40 character cut-offs, a thumbnail of at most three words that never repeats the title, chapters from the transcript, the description, the end screen and a short sting, handed over as youtube.md and the thumbnail files.
---

# YouTube package

A video is chosen, or not, on two things seen together at the size of a stamp: the title and the
thumbnail. They are **one unit**. Written apart, the thumbnail repeats the title and half of the
clickable surface says the same thing twice. Everything else in the package (the description,
the chapters, the end screen) keeps the promise those two made.

CraftCrew makes the package and hands it over; it never uploads or posts. Sizes are in the skill
`social-formats`, the thumbnail's design in `graphic-design`, fonts in `typography`. Shorts cut
from the video are the skill `shorts-cutdowns`; the edit itself `talking-head-edit` or
`video-editing`.

## Material first

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **The finished video** (or its locked cut), for the transcript, the chapters and frames for
  the thumbnail. Before the shoot, the idea and the outline are enough for titles and a script.
- **A real face or the real object** for the thumbnail: photos made for it (sharp, a clear
  expression, looking toward where the words go) or frames from the video. Never a generated
  face, never a person who did not agree.
- **The channel's voice**: three of the creator's own videos (titles and descriptions), the
  words they never use, who they talk to, and what they will not claim.
- **The facts**: numbers, names, results and links that may be used. Nothing is invented: when
  a figure would make a title stronger and there is none, ask for it or write the title
  without it.

When this message may ask: the face or object as a `files` question; the goal as a `choice`
(search, where people type a question, or the home feed and subscribers, where curiosity
decides). It changes what the title optimizes for.

## Steps

Everything written goes into `youtube.md` in the session's folder. Check app commands with
`app_commands` for the installed version first.

1. **The promise, in one sentence**: what the viewer gets and where in the video they get it
   (the time). A title or thumbnail that promises more than that sentence is clickbait and is
   not written.
2. **Ten titles, keep two.** Write ten that differ in angle (a result, a number, a question, a
   claim against the usual advice, a how-to, a story), check each against › Title rules in a
   table (length, what the first 40 characters hold, capitals, the fact it names), and keep the
   best two for the user to choose from. Never hand over one.
3. **The thumbnail's words and brief**, for the kept titles: **at most three words**, none of
   them a word of the title (other words, the same promise; together they make one question
   that the video answers). Then the brief: the face's expression or the object, the framing,
   where the words go, what the background does so the contrast holds at feed size.
4. **Chapters** from the transcript (› Chapters).
5. **The description** (› Description), the tags and up to three hashtags.
6. **The query test.** Write the three searches this video should win. The title and the first
   two lines of the description contain the words of those searches; if they do not, the
   title is the problem, not the description.
7. **Show `youtube.md`** before designing anything: the two titles, the thumbnail words and
   brief, the chapters and the description.
8. **Build the thumbnail**, 1280 × 720, with the skill `graphic-design`: the face or object cut
   out in PhotoCraft, the layout in FigCraft (› Thumbnail). Two or three variants that differ
   in exactly one thing (the words, or the expression), since YouTube can test them against each
   other.
9. **Look at it small before the final.** Export each variant at **320 px wide** (FigCraft
   `file.export` with `scale: 0.25`) and look at it next to its title, as in a feed: the face
   or object and all the words must still read. Also in grayscale. Fix and export again.
10. **The end screen** and, if the channel uses one, **the sting** (› End screen and sting).
11. **Finals**: the thumbnails as JPG under 2 MB, the end-screen plate, `youtube.md` complete,
    each block ready to paste.

## Title rules

| Rule | Why |
|---|---|
| **At most 60 characters** | search results on a desktop cut the title there; the tail is lost |
| **The subject and the hook inside the first 40** | a phone's home feed cuts there, and a cut at 40 can lose the subject itself |
| A number, a name or a date where there is a true one | it beats every adjective |
| At most two words in capitals | more reads as spam |
| It names the thing in the words people use (and type) | the title is also the strongest search signal |
| It promises only what the video delivers, and the delivery has a time | a broken promise costs the next video its viewers |
| No word that the thumbnail carries | two places, two halves of one thought |

In `youtube.md` every title has its character count and what remains at 40 characters.

## Thumbnail

- **At most three words**, large (the size in `graphic-design` › reference for 1280 × 720), a
  heavy weight, at most two lines, high contrast. A fourth word is a grey smear at feed size.
- **No word from the title**, and not the title shortened. Compare them word by word.
- **One focal point**: a face from chin to the top of the head with a clear expression, or the
  object, at 40–50 % of the frame's height, separated from the background by light or an edge.
- The background: one color or a blurred frame of the video; nothing that competes.
- **The bottom-right corner stays empty** (about 200 × 80 px): the duration badge covers it.
- At most one element in the accent color (an arrow, a ring around the object).
- It shows only what is in the video.
- Variants differ in **one** thing, written down, so the test teaches something.

## Chapters

1. Get the words with their times: the tool `transcribe` with the video's `path` (and
   `language` when you know it) writes an `.srt`, a `.words.json` (every word with `start_ms`
   and `end_ms`) and a `.txt` into the assets folder, without an app; a pause is the gap
   between one word's `end_ms` and the next one's `start_ms`. In FilmCraft, when
   `transcript.models` shows a speech model there: `transcript.generate`, then
   `transcript.inspect` with `paragraphGapSeconds`, which splits at the pauses.
2. Put a boundary where the subject changes **and** the speaker paused. A chapter every one to
   four minutes is a good density: 5–10 for a video of 10–20 minutes.
3. Name each in three to five words as the promise of that part, in the creator's voice ("Why
   the first take fails", not "Takes"). A part that cannot be named in five words is two parts,
   or filler: say so, it is also a note for the edit.
4. Write them as lines of `MM:SS Title` (or `H:MM:SS` for long videos), in ascending order.

**Three rules, or YouTube shows no chapters at all:**

- the first line is **00:00**;
- there are **at least three**;
- every chapter is **at least 10 seconds** long.

Check all three on the finished list, against the final export's length, and again after any
re-cut. In FilmCraft the same boundaries can be set as chapter markers on the sequence
(`markers.addChapter` with `time` and `name`; `markers.exportCsv` lists them).

## Description

1. **The first two lines are the only ones most people read**: they show above "more" and
   under the title in search. Say what the video gives, in the words people would type, in
   about 150 characters. No greeting, no channel slogan.
2. The link or resource the video promised, so it is visible without opening the rest.
3. The chapters.
4. The longer version: what is covered, who it is for, what it assumes.
5. Credits: music, footage and pictures with their sources and licenses (from `SOURCES.md` in
   the session's folder), and the disclosure a sponsor or an affiliate link needs.

**Tags:** up to 15, for other spellings, tool names and abbreviations people type; they are a
weak signal and a wall of them helps nothing. **Hashtags:** at most three, the first three show
above the title.

## End screen and sting

- **The end screen** is the last 5–20 seconds of a video of at least 25 seconds; up to four
  elements (a video, a playlist, subscribe, a link) are placed there in YouTube Studio, not in
  the file. Make an **end plate** for it: 1920 × 1080, the channel's name and one spoken or
  written ask on the left third, and the rest left quiet and empty for the elements: a 16:9
  box about a third of the frame wide for the next video, a circle of about 300 px for
  subscribe. Draw the two as outlines on a guide layer, export the plate without them, and
  write in `youtube.md` which video goes where. Nothing of the video's own content (a face,
  captions, a logo) may sit under an element. A still plate from FigCraft is enough; in motion
  (EffectCraft) only the background moves, slowly.
- **One ask** at the end: the next video, by its promise. Not three asks.
- **The sting**, if the channel has one, is 2–4 seconds and comes **after the hook**, never
  before it: a channel intro in the first seconds is where viewers leave. Built in EffectCraft
  (skill `logo-sting`): the mark lands on the sound's hit, to the frame, then rests.
  Without a sting the video loses nothing.

## Before the shoot: the script

When the video is not recorded yet, the package starts earlier:

- **The first 15 seconds** do three things: confirm what the title promised, open a question
  the viewer cannot close, and show that the payoff exists. Write five openings, keep two.
- **Then say what the video will do, in one sentence, and start doing it.** No channel intro,
  no "before we get started", no subscribe pitch before the first payoff.
- One idea per beat, and for every beat **what is on screen**, not only what is said.
- Deliver the promised thing explicitly ("that is the checklist; it is in the description").
- About 150 words a minute for the length; one ask at the close.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `package-plan` | `youtube.md`: the promise, ten titles with their checks and the two kept, the thumbnail's words and brief, the chapters, the description, tags and the three searches; no design work | `youtube.md` | the title rules and the three chapter rules pass; no thumbnail word is in its title |
| `thumbnail` | two or three thumbnail variants in FigCraft, each exported at 320 px wide next to its title, and in grayscale | the small copies side by side | the face or object and every word read at 320 px; the variants differ in one thing |
| `finals` | the thumbnails as JPG, the end plate (and the sting when asked), `youtube.md` complete | the files and the paste-ready blocks | the checklist passes; names as below |

## Checklist

- [ ] Title: at most **60** characters; the subject and the hook inside the first **40**; at
      most two words in capitals; a true number, name or date where there is one.
- [ ] Thumbnail: at most **three words**; **no word repeated** from the title; one focal
      point; the bottom-right corner empty; 1280 × 720, under 2 MB.
- [ ] The thumbnail was looked at 320 px wide and in grayscale, next to its title.
- [ ] Title and thumbnail promise only what the video delivers, and `youtube.md` gives the time.
- [ ] Chapters: the first at **00:00**, **at least three**, each **at least 10 s**, ascending,
      checked against the final length.
- [ ] Description: the first two lines carry the promise in searchable words; the link above
      the fold; chapters; credits with licenses.
- [ ] The three searches are answered by the title and the first two lines.
- [ ] End plate: the element areas empty; one ask; the video is at least 25 s long.
- [ ] No number, result, quote or face that the user did not provide.
- [ ] The planned fonts, no fallback (skill `typography`).
- [ ] Nothing was uploaded or posted.

## Names

`<video>_youtube-thumbnail_<a|b|c>_1280x720.jpg`, the small copies in `review/`, the end plate
`<video>_youtube-end-plate_1920x1080.png` (or `.mp4`), the sting
`<channel>_sting_<length>s_1920x1080.mp4`, and `youtube.md`; new versions `-v2`, never over a
file.

## At the end

The two titles with their counts, the thumbnail words of each variant and the one thing the
variants test, the chapter list, the first two lines of the description, and where each block
is in `youtube.md`. Then what would make the package stronger: a photo made for the thumbnail,
a fact that could go into the title, a part of the video that had no name and may want
cutting, and which moments would make good Shorts (skill `shorts-cutdowns`).
