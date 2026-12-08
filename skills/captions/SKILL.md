---
name: captions
description: For captions or subtitles on a video - from the transcript to styled captions in FilmCraft with the right page size, placement inside each format's safe zone, the spoken word emphasized when asked, burned in or as a side file, and a check frame per format.
---

# Captions

Most feeds play muted, on a phone, in daylight. Captions are what is read there, so they are
judged on three things only: the right words, at the right moment, readable where they sit.
Style comes after those.

Captions transcribe the voice. The designed lines of a video (a hook, kinetic text, a headline)
are not captions: they belong to the skill for the piece and to `motion-direction`. The fonts
come from the skill `typography`, the safe zones from `social-formats`.

## Before you start

- **The cut is locked.** Captions go on last, above everything: a re-cut moves every one of
  them, and a cutaway covers whatever is burned into the footage under it.
- **The language**, and a list of names, brands and terms with their spelling, from the user or
  the brief. Captions are never translated unless the user asks for a translation.
- **The kind** (the table below) and whether they are **burned in**, **a side file**, or both.

| Kind | Looks like | Use it for |
|---|---|---|
| **Subtitles** | a sentence or a phrase, one or two lines, quiet | talks, tutorials, landscape video, anything long; the default |
| **Short pages** | two to four words on one line, large, changing with the speech | reels, shorts and ads in 9:16 |
| **Active word** | a short page whose spoken word is in the accent color | only when the user or the brand asks for it |

| Delivery | What it is | Use it for |
|---|---|---|
| burned in | part of the picture; the font and style show | social feeds, ads, anything that autoplays muted |
| side file (`.srt`, `.vtt`) | text with times next to the video; the player draws it and the viewer can turn it off | YouTube, websites, accessibility, translation |

For YouTube, hand over both a clean video and the side file.

## Steps

Check every command and its parameters with `app_commands` for FilmCraft first (the names below
are examples; they change between versions), and run them with `app_execute`.

1. **The words and their times.** One of:
   - the tool `transcribe` with the video's `path` (and `language` when you know it): it
     writes an `.srt`, a `.words.json` (every word with `start_ms` and `end_ms`) and a `.txt`
     into the assets folder, with the speech model on this computer and without an app. Give
     FilmCraft the same words: `transcript.set` with `item` (the clip's id in
     `project.inspect`) and `transcript` (the path of the `.words.json`; the hub sends the
     words in FilmCraft's ticks), then `transcript.inspect` shows them and step 3 pages them.
     A sequence cut from several clips has no file of its own: transcribe its exported preview
     and bring that `.srt` in with `captions.import`.
   - FilmCraft's own transcript, when `transcribe` says the speech model is missing (tell the
     user what it says: they install it in Settings › Media tools) and `transcript.models`
     shows a speech model there: `transcript.generate` with `items` and `language` for a clip,
     or `sequence.transcribe` for a finished sequence. `transcript.downloadModel` is a download
     the user decides on too.
   - a voice-over recorded with `narrate` already has its `.srt` (skill `voice-over`); a file
     the user gives: `captions.import` with `path`.
2. **Read and correct the text before any styling** (`captions.list`, `captions.setText`):
   names, brands and numbers as on the list; a line invented over silence or music (often a
   stray "Thank you." at the end) removed; a word that lasts seconds or a long stretch with few
   words checked against a frame, because a retake or a wrong time hides there. Two speakers
   never share a caption. Punctuation as in writing; no filler words unless the user wants
   them verbatim.
3. **Pages.** `transcript.createCaptions` with `maxChars`, `lines`, `minSeconds`, `maxSeconds`
   and `gapFrames` (› Page sizes), then fix what it broke badly: `captions.split`,
   `captions.merge`, `captions.setTimes`. A page breaks at the end of a sentence or at a pause,
   never between an article and its noun or inside a name.
4. **Timing.** A caption appears with its first word (at most 2–3 frames early) and leaves
   with its last, or just after; never before the words are said, because that gives away the
   line. The first caption does not sit on frame 0: start it 0.1–0.3 s in. One caption at a
   time. Speech faster than about 20 characters a second gets shorter pages, not smaller type.
5. **Style**, the same for the whole video and for every cut of the campaign:
   `captions.setStyle` with `track`, `font`, `fontStyle`, `size`, `color`, and either
   `outline` with `outlineColor` or `background` with `backgroundColor` (a band), `align`,
   `anchor` and `margin`. The font is the captions role of the skill `typography` (the family
   as FilmCraft's `fonts.list` names it; Regular or heavier, never Light or Thin); the size from
   its table (› Hierarchy for video), larger for short pages. White with a dark outline, or the
   brand's text color on a band; no animation in or out.
6. **Place them per format** (› Placement). Never over the speaker's mouth, the product or
   text that is already in the picture. If the face sits low in the frame, move the captions
   for the whole video, not for one shot.
7. **Emphasis of the spoken word**, only when asked (› Active word).
8. **Check frames.** For every format export a frame (`file.exportFrame`) at: the longest
   caption, a two-line one, the place where the face or the product is lowest, the first and
   the last. Look at them at phone size before any full export.
9. **Deliver.** Burned in: `file.exportMedia` with `burnCaptions: true` (the hub follows the
   export itself). A side file: `captions.export` with `path` and `format`, or `captionSidecar`
   with the export. One caption track per language (`captions.newTrack` with `language`), and
   only the wanted one shown when burning (`captions.showActiveOnly`).

## Page sizes

| Kind | `maxChars` | `lines` | On screen | Words |
|---|---|---|---|---|
| Subtitles, 16:9 | 37–42 | 2 | 1–6 s | a phrase or a sentence |
| Subtitles, 9:16 and 1:1 | 28–34 | 2 | 1–5 s | a phrase |
| Short pages, energetic | 12–16 | 1 | 0.3–1.2 s | 2–3 |
| Short pages, conversational | 16–24 | 1 | 0.5–2 s | 3–5 |
| Short pages, calm | 22–30 | 1 | 0.8–2.5 s | 4–6 |

A line in 9:16 must fit the safe band's width (720 px of 1080): if the longest page does not
fit at the planned size, lower `maxChars`, not the size.

## Placement

`margin` is a fraction of the frame height from the anchored edge (FilmCraft takes 0 to 0.45).

| Format | `anchor` | `margin` | Why |
|---|---|---|---|
| 9:16 (1080 × 1920) | `bottom` | 0.26–0.30 | the platforms cover the bottom 340–480 px with their buttons and text; the captions' lower edge stays above y 1420 |
| 4:5 and 1:1 | `bottom` | 0.10–0.14 | above the feed's own caption fade |
| 16:9 | `bottom` | 0.07–0.10 | inside the title-safe area; YouTube's controls appear below it |
| the face or the product is in that band | `top` or `middle` | to clear the top band (9:16: below y 250) | captions never cover a mouth or the thing being shown |

Keep the same place through the whole video. When a lower third or another line of text shows
in the same band, move that element, or lift the captions for the whole video.

## Active word

FilmCraft's caption tracks have one style per track, so a word cannot change color inside a
caption. Build it as graphics instead, and keep the caption track for the side file:

1. Page the transcript as short pages. For every **word**, add a graphic text clip with the
   whole page's text, starting at that word's start and lasting until the next word starts
   (`graphics.newText` with `text`, `time`, `seconds`, `position`, `size`, `font`,
   `fontStyle`).
2. Color the spoken word in it: `graphics.setCharStyle` with `start`, `end` (character
   positions) and `style` with `color`. One accent color, which means "being said" and nothing
   else in the video.
3. Hide the caption track for the burn (`captions.hideAll`); the graphics are the captions.

That is one clip per word, so keep it to videos of up to about a minute. For longer ones use
short pages without it, or color only one key word per page (one clip per page). Emphasis is a
color or a weight; never a size jump that reflows the line while it is read. Designed, animated
captions (words that pop or build) are motion design: make them in EffectCraft with the skill
`motion-direction`, and only for short pieces.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `text` | the corrected transcript, the kind and the style written in `captions.md`, and one check frame per format with the style on the longest caption; nothing exported | the text and the check frames | names and numbers are right; the frames clear the safe zones and the face |
| `preview` | every caption paged, timed and placed; a half-resolution export with the captions burned in and the check frames of step 8 | the preview and the frames | every caption matches its words and its moment; nothing covers a mouth or other text |
| `finals` | the full-size export with burned-in captions, the side files, or both | one frame per format and the side file's first lines | the checklist passes; names as below |

## Checklist

- [ ] The words match the speech; names, brands and numbers are spelled as the user spells them.
- [ ] No caption before its words; none left on screen over silence; the first one not on frame 0.
- [ ] One kind and one style through the whole video and across the campaign's cuts.
- [ ] Every line fits its width at the planned size; at most two lines; breaks at phrases.
- [ ] Inside the safe zone of each format; never over a mouth, the product or other text.
- [ ] Readable at phone size on the brightest and the darkest frame (outline or band).
- [ ] The planned font, no fallback (`graphics.fonts.used` has no `missing: true`; a frame
      zoomed in shows the planned letter shapes).
- [ ] Burned-in export made with `burnCaptions: true`; the side file opens and its times match.
- [ ] Active word, if used: one accent color, the line does not move while it is read.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

The burned-in video keeps the name its own skill gives it. Side files take the video's name and
the language: `<video-name>.<language>.srt` (for example `launch_youtube_60s_1920x1080.en.srt`).
The notes are in `captions.md`.

## At the end

The kind and the delivery, the font, size, color and placement per format, the language, what
was corrected by hand (names, numbers, removed lines), and where the transcript came from. If a
word could not be made out, list the times so the user can check them.

Parts adapted from HyperFrames by HeyGen, Inc. (Apache 2.0; the license is in NOTICE.md next to
this file).
