---
name: lower-thirds
description: For lower thirds, name straps and title bars over footage - the name and role graphic that says who is speaking, built in EffectCraft as one design with a composition per name, tested with the longest name, empty on its first and last frame, rendered with alpha and laid over the cut in FilmCraft.
---

# Lower thirds

A lower third is the small graphic in the bottom part of the frame that says who is speaking or
what is shown. It lies over footage it never sees, so it has to read over anything, stay out of
the way, and come and go without a pop. One design, one clip per name.

How it moves: skill `motion-direction`. Fonts and sizes: `typography`. The edit it goes into:
`video-editing` or `talking-head-edit`.

## The words, exactly

Write the roster into `names.md` in the session's folder before any design:

| # | Line 1 (name) | Line 2 (role, place, handle) | Appears at | File |
|---|---|---|---|---|

- The user's spelling, capitals and punctuation, letter for letter. Setting a line in capitals
  is styling; the words stay theirs. Never invent a title, a surname or a company.
- No second line given: leave it out, or ask; do not write one.
- *Appears at* is the time in the cut, when there is a cut (the person's first sentence, 0.5–1 s
  after they start to speak). Once per person in a video; again only after a long gap.

Not given and this message may ask: the names and roles as a `text` question, the brand's font
and colors from `brand.json` (skill `brand-kit`).

## The design

- **Two lines at most**: the name (56–80 px at 1920 × 1080), the role at about half to two
  thirds of that, never under the smallest size of `typography` (reference › Hierarchy for
  video).
- **Its own backing.** The graphic cannot know what is behind it: text sits on a panel, a bar, a
  band or a heavy shadow. Thin light text straight on the picture disappears on a bright shot.
- **Small.** It covers a few percent of the frame; the speaker's face and hands stay free.
- **Inside title-safe**: every pixel at least 5 % in from each edge (96 px from the sides and
  54 px from the bottom at 1920 × 1080). Lower left unless the shot's subject is there. In
  vertical video above the platform's bottom band (skill `social-formats`) and clear of the
  captions (skill `captions`): the two never share a line.
- **The longest name decides.** Design with the longest line 1 and the longest line 2 of the
  roster: the panel grows from its text, a wipe is as wide as the widest thing it shows, and
  nothing is cut, squeezed or run off the frame. Then check the shortest: it must not look lost.
- One accent from the brand; the same design, place and timing for every name.

## Timing

| Part | Length | What happens |
|---|---|---|
| first frame | 1 frame | empty: nothing of the graphic is visible |
| in | 0.4–0.8 s | the backing arrives, then the name, then the role, overlapping |
| hold | 4–6 s, never under 3 s, never under the reading time of both lines | completely still |
| out | 0.3–0.5 s | shorter than the way in; one motion |
| last frame | 1 frame | empty |

The motion is in the way in and the way out. While it is read, nothing moves. An empty first and
last frame means the clip can be laid anywhere in an edit without popping on or cutting off.
It never comes in or goes out across a cut of the footage.

## Build in EffectCraft

Check every command and its parameters with `app_commands` for EffectCraft first (the names
below are examples; they change between versions), and run them with `app_execute`.

1. **The master**: `comp.new` at the cut's size and frame rate, about 8 s long, with nothing
   behind the graphic. The backing as a shape layer (`layer.newShape`), the lines as text
   (`layer.newText` with `font`, `style`, `size`; the font from `brand.json`, checked with
   `text.fonts`). Set the longest name and role of the roster first.
2. **In and out**: the backing wipes or grows from its own edge; the text is revealed behind a
   matte (`layer.setTrackMatte`) or arrives with a short move, eased as an arrival
   (`keys.setEase`; skill `motion-direction` › ease by role). The role follows the name by 2–4
   frames. Out is the same in reverse, faster.
3. **Check stills** with `comp.saveFrameAs`: the first frame and the last (both must be empty),
   the middle of the hold, and the hold again over a dark still and over a bright one (two
   test layers under the graphic, switched off before rendering). Every word reads on both.
4. **One composition per name**: `project.duplicate` of the master, `project.rename` to the
   name, `layer.setText` for both lines. Look at a hold still of every one: no line cut, the
   spacing even.
5. **Render with an alpha channel**: `renderQueue.add` with `format: "prores"`,
   `proresProfile: "4444"` and `channels: "rgba"` for an editor; `format: "webm"` with
   `channels: "rgba"` for a stream tool or a web page. Then `renderQueue.render`; the hub follows
   the render and answers when the files are there. If the answer says the queue still
   renders, wait with `app_wait` and `app: "effectcraft"` alone: the render queue has no job
   id to pass, and it is followed as a whole, every clip in it. Then see that every name has
   its file.
6. **A tool that takes no alpha** (a phone editor): the same clip on a pure green ground
   (`#00FF00`) as H.264 for a chroma key, and say so. H.264 itself carries no alpha.

## Over the footage in FilmCraft

When the cut is in the session: `file.import` the clips, then `timeline.place` each on a video
track above the picture at its time from `names.md`, with `audio: false` and `insert: false`
(nothing below moves). Export a frame at each hold (`file.exportFrame`) and look: the footage
shows around the graphic, with no black box. A black box means the alpha did not arrive: say so
and build the strap in the editor instead (`graphics.newText` on a shape), with the same sizes
and times.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `design` | `names.md` and the longest name as a still over a dark and a bright picture; no motion yet | the roster's spelling and the two stills | every word reads on both; inside title-safe |
| `motion` | the longest name's clip at half size, with its first, middle and last frame | the clip and the three frames | first and last frame empty; still during the hold |
| `finals` | a clip with alpha per name, placed over the cut when there is one, the project saved | a hold frame per name over the footage | the checklist passes |

## Checklist

- [ ] Every name and role is spelled exactly as the user gave it; nothing invented.
- [ ] **The longest name was tested**: the longest line 1 and line 2 fit, uncut, inside
      title-safe; the shortest does not look lost.
- [ ] **The first frame and the last frame are empty** in every clip.
- [ ] Nothing moves during the hold; the hold is at least 3 s and at least the reading time.
- [ ] Every word reads over a dark and over a bright picture.
- [ ] Every pixel at least 5 % in from the edges; clear of the face, of captions and of the
      platform's buttons.
- [ ] The same design, place and timing for every name; the planned font, no fallback.
- [ ] The files carry alpha: checked over footage, no black box (or the green version, named).
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<show>_lower-third_<name-in-lowercase-with-hyphens>_<w>x<h>.mov` (or `.webm`), the green
version `…_green.mp4`, the roster `names.md`, the project `<show>_lower-thirds.ecproj`; new
versions `-v2`, never over a file.

## At the end

The roster with each file, the design's font, sizes, place and timing, which formats were
rendered and how to lay them over footage, and anything that was changed for a long name.
