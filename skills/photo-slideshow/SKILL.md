---
name: photo-slideshow
description: For a photo slideshow or montage video from a set of pictures - a wedding, a trip, an event, a year in review, a product gallery - with the order planned, a slow move of its own on every photo, changes on the music's beat and portrait and landscape pictures mixed without stretching, in FilmCraft.
---

# Photo slideshow

A set of stills that becomes a film: an order that tells something, a quiet move on each
picture, changes that fall on the music. What gives an amateur slideshow away is every photo
doing the same slow zoom, in file-name order, with a new transition on every change.

How things move: skill `motion-direction`. Fixing a picture itself (exposure, a crop, a
blemish): skill `photo-edit`. Music: `music-for-video`.

## Material first

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **The photos**: the user's own, in the material folder. Read them with `image_info` on the
  folder: pixels, orientation, and which are smaller than the frame (those are shown smaller or
  left out, never blown up).
- **The music**: the user's track (ask where it came from, for the credits), or one made with
  the skill `music-for-video`. Its length and tempo decide the film's.
- **What it is for**: who watches, the occasion, names and dates for a title, which pictures
  must be in.

Not there and this message may ask: the photos and the track as `files` questions, the length
as a `choice` (about 1 minute, the whole song).

## Plan

Into `slideshow.md` in the session's folder, shown with a contact sheet before anything is
built.

1. **Choose.** Leave out near-duplicates (keep the sharpest, with eyes open), pictures that are
   blurred or too small, and more than the music can carry: at a calm tempo a photo needs
   2.5–4 s, in a fast part 1–2 s. Count: the music's length ÷ seconds per photo.
2. **Order**, never the file names' order alone:
   - open on a picture that says where and who; end on a quiet one that can rest;
   - the strongest picture comes late, at the music's peak;
   - group by place, time or people, and let each group breathe: wide, then closer, then a
     detail;
   - neighbours differ in size of subject; faces look into the frame or toward the next picture.
3. **The table**:

   | # | File | Shape | Seconds | Move | Why here |
   |---|---|---|---|---|---|

4. **The contact sheet**: the chosen pictures in order, numbered, in FigCraft or PhotoCraft (or
   one HTML page turned into a PNG with `render_html`), so the user can drop and reorder.

## Motion: no two neighbours move alike

Each photo gets one slow move from a small set, and its neighbour gets another:

| Move | Range |
|---|---|
| push in | from 100–105 % to 108–112 % |
| pull out | from 108–112 % to 100–105 % |
| travel | left, right, up or down across a picture held at 108–112 % |

- The picture is always a little larger than the frame (105 % or more) while it travels, so no
  edge ever shows.
- The move goes toward the subject: a face or the horizon stays in the frame from the first
  frame to the last.
- Eased gently at both ends, one continuous motion for the whole time on screen; over about
  115 % it reads as a crash zoom.
- A group photo or a wide landscape travels; a portrait gets a push in on the eyes.

## Changes on the beat

- From the tempo: frames per beat = frame rate × 60 ÷ BPM (skill `motion-direction` › Beat
  grid). A photo lasts a whole number of beats (usually 4 or 8, 2 in a fast part); every change
  is computed, none is placed by eye. Tempo unknown: ask, or use the user's markers.
- **One kind of change for the whole film.** A hard cut on the beat, or a dissolve of 0.4–0.6 s
  centered on it (a slideshow is the one place where a dissolve between pictures is at home).
  A different one only between chapters, with a title.
- The music is cut at the end of a phrase, never faded out mid-line; the last photo rests for
  the music's last bar.

## Portrait and landscape together

Never stretch a picture, never crop through a face. Choose one treatment for the film:

| Treatment | How |
|---|---|
| a soft ground | the photo fits inside the frame; the same photo, enlarged and blurred, fills the frame behind it |
| a pair | two portraits side by side in a wide frame (or two landscapes stacked in a tall one), moving together |
| a crop | the frame is filled and the subject sits inside it whole; only when the picture allows |

For a vertical film the same rules, turned around. A film for several shapes is laid out again
for each (skill `social-formats`), not cropped from one.

## Build in FilmCraft

Check every command and its parameters with `app_commands` for FilmCraft first (the names below
are examples; they change between versions), and run them with `app_execute`.

1. `file.newProject`, `file.newSequence` with `name`, `width`, `height`, `fps`; `file.import`
   the chosen photos and the music; the music on A1 at 0.
2. Place each photo at its computed time: `timeline.place` with `item`, `track: "V1"`, `seconds`
   and `duration` from the table (`insert: false`).
3. Fit: `clip.fillFrame` for a crop; for a soft ground the photo once more on the track below,
   filled and blurred (`effects.apply` with `effect: "gaussian_blur"`).
4. The move: two keyframes on the clip's motion effect (`effects.setParam` with
   `effect: "motion"`, `param`, `value`, `time`, `keyframe: true`) for scale and position, eased
   with `effects.setInterpolation`.
5. The change: nothing for a cut, or `sequence.applyVideoTransition` with `frames` on every
   join, the same everywhere.
6. A title at the start and a line at the end when asked (`graphics.newText`, fonts from the
   skill `typography`), on screen for their reading time.
7. A preview at half size: `file.exportMedia` with `path`, `format: "h264"`, `scale: 0.5` (the
   hub follows the export and answers when the file is there), and a frame from the middle and
   from the end of a few photos (`file.exportFrame`): no edge showing, no face cut.
8. The finals at full size, about −14 LUFS; the project saved.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `plan` | the contact sheet in order and `slideshow.md` with every photo's seconds and move; nothing built | the contact sheet and the table | the count fits the music; no two neighbours share a move |
| `preview` | the film at half size with the music, and frames from several photos | the preview MP4 | the checklist passes; every change is on a beat |
| `finals` | full size per format, a poster frame, the project saved | the files | the checklist passes again on the finals |

## Checklist

- [ ] Only the user's photos; none blown up past its pixels; none stretched; no face cropped.
- [ ] The order is planned (opening, groups, the strongest late, a quiet end), not the file
      names'.
- [ ] Every photo moves, slowly, toward its subject; **no two neighbours move the same way**;
      no edge shows at any frame.
- [ ] Every change falls on a computed beat; one kind of change in the whole film.
- [ ] Portrait and landscape pictures get the same one treatment.
- [ ] The music ends on a phrase; the film ends with it; the track's source is noted.
- [ ] Titles in the planned font, on screen for their reading time.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<name>_slideshow_<length>s_<w>x<h>.mp4`, the preview `…_preview.mp4`, the plan
`slideshow.md`, the contact sheet `<name>_contact-sheet.png`; new versions `-v2`, never over a
file.

## At the end

The number of photos used and left out (and why), the order's idea, the tempo and seconds per
photo, the treatment for mixed shapes, the music's source, and the files.
