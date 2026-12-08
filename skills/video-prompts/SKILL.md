---
name: video-prompts
description: Write the motion prompt for each clip of a video, for the AI video tool the user brings (such as ArtCraft) - from a brief, a start frame, a source video or an approved storyboard panel - describing only what moves, the camera, the physics, the pace, the audio and what stays still, in the shape the chosen model reads, with an avoid list, 2-3 takes per clip judged frame by frame, and every prompt, take and verdict logged in prompts.md. Use it when a video has generated shots, when the user asks for video or image-to-video prompts, or after the storyboard is approved and before any clip is made.
---

# Video prompts

CraftCrew does not make video clips. The user's own AI video tool does (such as ArtCraft); you
write the prompt for every clip, the user runs it, and you judge the takes. A prompt costs nothing
to fix on paper and a full set of takes once rendered, so **every clip's prompt is written before
any of them is made**, and a clip planned on a storyboard waits until its panel is approved
(skill `storyboard`).

What the video says, its hooks and its shots come from `promo-video` (`script.md`) and
`storyboard` (`storyboard.md`); the key frames and their consistency rules from `storyboard` and
`graphic-design` › Generated pictures. This skill writes only the motion.

## What a clip starts from

Ask the user which tool and model they use, the clip's length and its ratio (the ratio is a
setting in the tool, not prompt text). **One model for the whole video**, so the clips match.

| Start | What the prompt does |
|---|---|
| **an approved storyboard panel or sheet** | one cut per panel, hard cuts between them; the panel's framing, action, hands and product place are what the model sees, so the sheet wins over the plan (say which panel disagreed and how) |
| **a start frame** (an approved key frame, the user's photo) | the frame fixes the look and what is in it: write only what happens next. An end frame: write the way from one to the other |
| **a source video** (to extend, restyle or change) | name what changes and pin the rest ("everything else stays the same"); an extension continues the action where the clip leaves off |
| **a brief only** | one continuous shot split into beats by you, with the framing and the camera position written out |

Write only what the clip has: no person, no performance lines; no product, no product rules; no
speech, no dialogue.

## Write the prompt

The model's own layout (the order of the elements, how references are labeled, how speech and
sound are marked) is in [reference.md](reference.md): read the one for the chosen model. Whatever
the model, the prompt is built from these sections, in this order; leave out one the clip does
not need, never fold two together:

1. **The look**, one line: the light and how the camera behaves across the clip; the delivery
   (calm, energetic) where someone speaks.
2. **What the clip is**, one sentence: who, where, what happens across the whole clip.
3. **The beats**, in order:
   - each beat (each cut) one or two sentences with **one verb that moves something**; a second
     moving verb is a second beat;
   - 2 s per beat where possible, 3 s at most, adding up to the clip's length exactly;
   - with cuts: each headed with its number and span (`Cut 2 (2.0–4.0 s):`) and every cut but the
     last ending with a hard-cut line on its own, in the model's own timing convention;
   - the first beat **already underway**: hands moving, a reaction on the face, the first word at
     the top of the beat. From a fixed frame, the motion starts from exactly what it shows.
4. **The camera, in every beat.** With a fixed frame, only the move: push in, pull back, pan,
   tilt, rack focus, a handheld sway. One move per beat. A locked-off beat has no word that hints
   at a shaky hand; an arm's-length selfie beat has a small natural shake and no phone in shot.
5. **The person**, when one is on camera: hands counted at every moment (a selfie leaves one free
   hand; a third job grows a third hand); several small movements and one change inside each beat
   (weight shifting forward, a breath, a grin breaking late), written a little bigger than wanted,
   since the model plays acting back flatter; a different expression from beat to beat.
6. **The audio:** the clip's lines split across the beats at phrase breaks, word for word, marked
   the way the model marks speech; on camera (lip-synced, a moment with the mouth closed in every
   beat) or as a voice-over (off-screen, no mouth moving); what the recording sounds like (a phone
   video sounds like a phone); room tone plus two or three sounds the action really makes, with
   their surface ("the lid clicks on the wooden counter"). No music unless the user asked for it.
   When CraftCrew's narrator speaks the voice-over (skill `voice-over`), write no speech here.
7. **The closing block** (the avoid list, below).

**Only what moves.** A start frame, a reference and a panel already go to the model with the
prompt: do not describe them again (the same thing said twice comes back as a slideshow), and never
introduce what is already in the frame ("a hand reaches in" when the hand is there gives two hands).
But write each beat full: written thin, the picture wins and the clip comes back as held poses.

**Labels.** Several pieces of media on one call: name each in the prompt, in the order they are
passed, and say once what each is (the model's convention is in [reference.md](reference.md)). The
person by label at the first mention in a beat, then "she" or "he". The product by its label and
its exact name, never described; drop the label while it is being opened, poured or applied (or it
snaps back to its sealed state) and pick it up again when it is shown whole. Never a label inside
quoted speech: it gets spoken.

**What renders and what does not:**
- limb-scale actions render (lift, hold, tilt, turn, point, walk); small mechanics do not
  (unscrewing a cap, a zip, a pump, a clasp): open the beat with the thing already in its new state;
- the physical chain holds: nobody drinks from a closed bottle; where the chain does not fit, start
  further along it;
- positions hold through a beat unless a visible move changes them, and stay changed;
- only what the media show: a back, an inside or a hidden part is invented;
- slow, continuous, moderate motion renders better than jumps, sprints and spins;
- mirrors, glass and polished floors come back as broken copies: keep them out of the shot;
- whatever is named is rendered, objects and sounds alike: describe what is there, not what isn't.

## The avoid list

Most models have no negative field and read "no X" as "X". Write the clean state you want, plus
the closing block at the end of every prompt, in your own words, for example:

> Faces clear and natural, two well-formed hands per person. No reflection of anyone in a mirror,
> screen or glass. No on-screen text, subtitles, captions, logo or watermark.

Leave out the people clauses when nobody is on camera, and add the model's own recurring faults
from [reference.md](reference.md) in the same plain form. Where the tool has a negative field,
put the same items there as plain nouns (extra fingers, warped label, flicker, text, watermark).
Text, captions and the logo are never generated into a clip: they are set in the edit
(`promo-video`).

## The hand-off (`handoff.md`)

The prompts reach the user through `handoff.md` in the session's `work/` folder, written once
every prompt is ready. CraftCrew reads it: it shows the user each clip with its prompt to copy,
counts the files they bring back against it and tells them when to continue. So keep its shape:

- At the top, three lines for the user: which tool and model, that each clip is made from its
  section's prompt and start frame, and that the results go in **`assets/takes/`** in the
  session's folder, named as their section (`clip01.mp4`; more takes of one clip as
  `clip01_takeB.mp4`, `clip01_takeC.mp4`).
- One section per clip, in the order they are made: a heading that starts with the file's name,
  a line with the settings and the start frame, and the whole prompt in a fenced block marked
  `prompt`, exactly as it is to be pasted, nothing else in the block:

  ````
  ## clip02 — the pour (6 s, 9:16)
  Model and settings: <model>, 6 s, 9:16. Start frame: `assets/keyframes/clip02.png`.
  Media, in order: Image 1 = product front; Image 2 = person.

  ```prompt
  <the whole prompt>
  ```
  ````
- A clip filmed for real instead of generated, labels the platforms need and anything else the
  user must do go in sections without a `prompt` block.
- Never write into `assets/takes/` yourself: it is the user's inbox. When they continue, the
  message names the files that came in.

## Takes and how to judge them

- **2–3 takes per clip.** Between takes change one thing (a beat's verb, the camera move, the
  length) and note it, never the same prompt run again hoping for luck.
- **Look at every take frame by frame:** the user puts the takes in `assets/takes/`; import
  them into FilmCraft (`file.import` with `paths`, then `timeline.place`) and export a frame every
  0.5 s with `file.exportFrame`, or look with `app_screenshot`. Check the commands with
  `app_commands` first.
- **Judge the motion first, the look second:** the action and the camera move happen as written,
  in order and on time; the acting changes inside each beat; hands, fingers, faces and teeth whole;
  the product the same object from frame to frame, its label intact, at its size; nothing appears,
  melts, doubles or teleports; the first frame matches the start frame; speech in sync; the length
  right. Then the light and the look against the other clips.
- **Choose one take per clip** and say why in a line. A beat that fails in every take goes back to
  its panel (reframe it, split it) rather than into a longer prompt. A good take with one bad
  second can be trimmed in the edit.

## Logging in prompts.md

One entry per clip, in the session's folder, next to the key-frame prompts of `storyboard`:

```
## Clip 2 — sheet 2, panels 2.1–2.3 (6 s, 9:16)
Tool / model / settings: <the user's tool>, <model>, 6 s, 9:16, <seed or quality if shown>
Media, in order: Image 1 = product front; Image 2 = person; start frame = key frame 2.1 (approved)
Prompt: <the whole prompt, exactly as sent>
Take A: <what changed> — <verdict in one line>
Take B: <what changed> — <verdict>   ← chosen: assets/takes/clip02_takeB.mp4
```

## Checklist

- [ ] A prompt for every clip, all written before the first one is made; every storyboard panel
      `approved` before its clip.
- [ ] The sections in order; one moving verb per beat; beats of 2–3 s adding up to the clip.
- [ ] Only motion, camera, physics, pace and audio: nothing restated from the frame, nothing
      already in the frame introduced again.
- [ ] Hands counted; one camera move per beat; small mechanics opened in their end state.
- [ ] Media labeled in the order they are passed; no label inside speech.
- [ ] Speech word for word from the script, split at phrase breaks; no music unless asked for.
- [ ] The closing block on every prompt; no text, logo or watermark asked of the model.
- [ ] One model for the whole video; 2–3 takes judged frame by frame, one chosen per clip.
- [ ] `handoff.md` has a section per clip with its prompt in a `prompt` block and names
      `assets/takes/` as the place for the results.
- [ ] `prompts.md` has the tool, model, settings, media order, prompt, takes and verdicts.

## At the end

A table: clip, start (panel, frame, video, brief), model, length, takes, chosen take, why. Then
the clips that failed in every take and what you propose (reframe the panel, split the beat), and
the next step: the edit in `promo-video`.

Parts adapted from superCMO-skills by SupercmoHQ (Apache 2.0; the license is in NOTICE.md next to this file).
