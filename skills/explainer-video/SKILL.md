---
name: explainer-video
description: For an explainer or how-it-works video of one idea, process or concept - a script measured in seconds, the narration recorded first, every scene timed from the narration's own files, diagrams that build step by step as they are named, in EffectCraft, with a whiteboard style as an option.
---

# Explainer video

One idea that the viewer understands by the end, usually in 30–90 seconds. The spine is one
concrete example worked through from start to finish, not a tour of facts. The voice is the
clock: it is recorded first, and the picture is built to its times.

A film that shows a product's screens being used is the skill `product-demo-video`; an ad is
`promo-video`. How things move: skill `motion-direction`. Fonts: `typography`.

## Material first

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **The source of the explanation**: the user's document, notes, article or their own words.
  Every claim, value and step in the film traces to it; a number the source does not give is
  left out or marked as an illustration.
- **One real example** to carry through: a real input (a sentence, an amount, an order, a photo)
  and what comes out of each step.
- **The audience** and what they already know: it decides where the film starts.
- The brand (`brand.json`, skill `brand-kit`) and the words the user's field uses.

Not there and this message may ask: the source as a `files` question, the audience as a
`choice` (new to the subject, or works in the field). Check the logic of every step against the
source before anything is animated: a beautiful wrong diagram is worse than none.

## Script

Into `script.md` in the session's folder.

1. **The idea in one line**: what the viewer can say afterwards. It is the film's last line.
2. **Start where the viewer already is**: a person, a place or a situation they know, and the
   question they would ask about it. The abstract thing (a chart, a model, a machine) enters
   inside that situation, as what answers the question; the film returns to the situation at the
   end with the answer. A film that opens on the diagram loses the people it was made for.
3. **Scenes.** One new part per scene. A narrated scene carries at most about 19 spoken words
   (7–8 s at 2.5 words a second); a film of 60 s is about 150 words in 8–10 scenes.

   | # | The voice says | What is new on screen | Shape | Words | Seconds (estimate) |
   |---|---|---|---|---|---|

4. **Shape**: most lines that can be explained are one of a few, and each has its picture:
   - a number that lands, large, with what it counts (charts and counters: skill `data-video`);
   - a wrong idea struck through and the right one set over it;
   - before and after, side by side or one becoming the other;
   - many things gathering into a few groups; one chosen out of many;
   - steps in order, each lighting up in turn;
   - a network that fills in; a real screenshot with the detail ringed.
5. **Without a voice**: large lines of at most about 10 words carry it, each on screen for its
   reading time (words ÷ 3 + 0.5 s), and the scene lengths are written by hand.

The narrator never reads out the words on screen: the screen shows, the voice explains.

## Narration first: the voice is the clock

1. Record the first line as a sample (`narrate`, skill `voice-over`); when the voice is right,
   record one clip per scene, named `<name>_vo_<nn>`.
2. Each clip comes with an `.srt` and a `.words.json` (`words`: `text`, `start_ms`, `end_ms`,
   counted from the clip's start).
3. **Every scene's length comes from its clip's files, never from the estimate:** length = the
   `end_ms` of the clip's last word + 300–500 ms of air. Scene n starts where scene n − 1 ends.
4. **Every reveal has its word.** For each part that appears, find the word that names it in
   `.words.json`; the part appears at the scene's start + that word's `start_ms` (it may lead
   by up to 3 frames, never follow). Parts are revealed across the back half of the line, when
   the voice reaches them.
5. Write it into `timing.md`:

   | Scene | Clip | Starts at (s) | Length (s) | Reveal | On the word | At (s) |
   |---|---|---|---|---|---|---|

6. A line recorded again changes its row and every start after it. Never stretch, speed up or
   cut the voice to fit a picture.

## What explains

- **The object is the explanation.** Build the thing whose working is the idea (a machine, a
  map, a model), drawn so it reads as what it is; every number on screen comes out of it, and
  the camera goes into the part that matters.
- **One diagram that grows.** Start from the simplest true picture and add one part per scene,
  each when it is named. Never a finished diagram set on screen at once.
- **One thing becomes the next.** A bar turns into an axis, a dot into a crowd: the viewer does
  not lose the thread to a cut (skill `motion-direction` › transitions with a cause).
- **The example travels** through every step to the answer.
- Labels sit on the part they name, with a leader line when needed, and arrive with it. No
  legend, no list of bullets.
- **Color means one thing** through the whole film (the accent is "the part we talk about
  now"), and that never changes.

## Build

Check every command and its parameters with `app_commands` for EffectCraft first (the names
below are examples; they change between versions), and run them with `app_execute`.

1. **Styleframes first**: the finished state of each scene as a still (the whole diagram as it
   stands at that scene's end), drawn in VectorCraft or FigCraft or directly as shape layers,
   exported with `comp.saveFrameAs`. The user approves these before anything moves.
2. **The composition**: `comp.new` with the length from `timing.md`; a marker at each scene's
   start (`comp.addMarker` with `time` and the scene's number); the clips imported
   (`file.import`) and moved to their starts (`layer.timing` with `start`).
3. **Reveals**, each at its time from `timing.md`:
   - order inside a diagram: the nodes, then the lines between them, then the labels;
   - a part arrives in 0.3–0.5 s (scale from about 80 % with opacity, eased as an arrival);
   - a line draws itself in 0.4–0.7 s: a trim on its path (`layer.addShapeItem` with
     `kind: "trim"`) keyed from 0 to 100 %;
   - the part being talked about is at full strength, the rest dims to about 35 %;
   - each step is held 0.5–1.5 s after it landed, then the next begins;
   - a number counts up only when the count itself is the point; otherwise it lands.
4. **Camera**: one move per scene, toward the part that is new; a pull back to the whole
   picture before the last line.
5. **Whiteboard style**, when asked: every stroke draws on with a trim at a steady speed (no
   ease on long strokes: a hand does not speed up and slow down), in the order the voice names
   things; writing follows the same order; the board fills and is never wiped in the middle of
   an idea. A drawing hand only when the user gives its picture, with the pen's tip on the end
   of the stroke.
6. **Sound and captions**: music, if any, far under the voice (skill `music-for-video`); one
   caption file for the film from the clips' `.srt` files with `captions_merge` (skill
   `captions`).
7. **A draft at half size** (`renderQueue.add` with `resolution: "half"`, then
   `renderQueue.render`; the hub follows the render and answers when the file is there), and a
   frame at every reveal's time: is the part there on its word?
8. **Finals** at full size. End on the idea in one line; no brand end card unless asked.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `script` | `script.md`: the idea in one line, the scene table with estimated seconds, every claim with its place in the source; no work in the apps | `script.md` | one new part per scene; every claim traces to the source |
| `narration` | the first line as a sample, then a clip per scene with its `.srt` and `.words.json`, and `timing.md` | the sample, then `timing.md` | every scene's length and every reveal's time come from the clips' files |
| `styleframes` | the finished state of each scene as a still | the stills in order | the diagram is right against the source; the look is approved |
| `draft` | the film at half size with the narration, and a frame at each reveal | the draft MP4 and the frames | the checklist passes; each part is there on its word |
| `finals` | full size, captions, a poster frame, the project saved | the file and three frames | the checklist passes again on the final |

## Checklist

- [ ] The idea is one line, and it is the last line of the film.
- [ ] Every claim, number and step is in the source; illustrations are marked as such.
- [ ] **Every scene's length comes from its narration clip's files** (`timing.md` names the
      clip and the time of its last word); no scene length was typed by feel.
- [ ] Every part appears on the word that names it (at most 3 frames early, never late).
- [ ] No diagram appears whole; one new part per scene; the active part full, the rest dimmed.
- [ ] The voice is never stretched, sped up or cut; a new take changed `timing.md`.
- [ ] The narrator does not read out the screen's words.
- [ ] None of: a slide of bullets, icons in circles, three cards in a row, a legend.
- [ ] Color keeps one meaning; labels sit on their parts.
- [ ] The checklist of the skill `motion-direction` passes; no fallback font (`typography`).
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

`<name>_explainer_<length>s_<w>x<h>.mp4`, the draft `…_draft.mp4`, the clips
`<name>_vo_<nn>.wav` with their `.srt` and `.words.json`, `script.md`, `timing.md`, the
styleframes `<name>_scene-<nn>.png`; new versions `-v2`, never over a file.

## At the end

The idea in one line, the scene table from `timing.md` (clip, start, length, reveals and their
words), what was marked as an illustration, the files, and what would make it clearer (a real
example the user could give, a step that needed two scenes).

Parts adapted from HyperFrames by HeyGen, Inc. (Apache 2.0); the license is in NOTICE.md next to
this file.
