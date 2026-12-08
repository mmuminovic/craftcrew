---
name: motion-direction
description: For anything that moves on screen, together with the video or animation skill for the piece - one motion character, easing by role, durations, stagger, holds and reading time, transitions with a cause, depth and camera, and the list of moves that make a film look generated.
---

# Motion direction

How things move, for every video skill (`promo-video`, `spec-ad`, `ai-commercial`, `ugc-video`,
`broll-cutaways` and the rest): the skill for the piece says what is on screen and in what
order; this one says how it arrives, how long it stays, how it leaves and how one shot becomes
the next. The number tables, the transitions and the slide-deck test are in
[reference.md](reference.md).

Motion that looks generated is rarely wrong in one place. It is the same in every place: every
element fades and slides up, every move takes half a second with the same ease, every scene
enters the same way, and the title keeps creeping after it has landed. Each step below replaces
one of those defaults with a decision.

## Steps

1. **One motion character for the whole piece**, chosen from the brand's tone before anything
   moves: calm and premium, clear and corporate, playful, or energetic (reference › Motion
   characters). It fixes the range of durations, whether anything may overshoot, the rhythm of
   the cuts and how loud the sound hits are. A `brand.json` with a `motion` block (skill
   `brand-kit`) already names it: use that. Write it into the piece's plan file (`script.md`,
   `spot.md`…) with the entrance and the exit of each text role, and keep them: the same role
   enters and leaves the same way in every shot. Fonts and sizes come from the skill
   `typography`.
2. **Hero, support, texture.** Every moving thing is one of the three. One hero per frame (three
   at most) gets the big move; support follows it, smaller and a little later; texture (grain,
   drifting particles, a slow background) never stops and never draws the eye. If two things
   compete, one of them is not the hero: make it smaller, later or still.
3. **Ease by role**, never one ease for everything (reference › Ease by role):
   - **arriving**: most of the travel in the first few frames, then a long tail; no bounce
     unless the character is playful, and then on one thing in the film;
   - **leaving**: it accelerates away, in about half the time it took to arrive, as one
     motion (never slide, stop, then leave);
   - **moving while on screen** (a camera move, a re-layout, a color change): eased at both
     ends;
   - **linear** only for rotation, a progress bar and a speed that is itself the point.
4. **Duration by the size of the move** (reference › Durations): a small element is quick, a
   full-frame move slower, a camera move the slowest. A move that reads as a glitch is too
   short; one the viewer waits for is too long.
5. **Stagger and overlap.** The next element starts when the one before is a third to half
   done: strictly one after another looks robotic, all at once looks cheap. Words follow each
   other at the rhythm of speech; a list of more than six items is grouped, so the whole
   stagger stays under about 0.7 s.
6. **Land, then hold still.** A title that has landed does not keep sliding or scaling; the
   motion passes to the next element, the camera or the world behind. A line stays for its
   reading time: **words ÷ 3 + 0.5 s**, the last line of the film at least 2 s. A held frame
   keeps one living thing (a drift, a light, the product working); a hold with nothing to read
   is cut.
7. **Every transition has a cause on screen.** Use three to five kinds in a film (reference ›
   Transitions with a cause): the camera travels, an object grows into the next scene, one
   shape becomes another, the thing being watched is carried across. A hard cut lands on a beat,
   in the middle of a move, with both sides moving the same way. A cross-fade between two scenes
   and an empty frame between them are never the answer.
8. **Depth and one camera move per beat.** Near, middle and far layers move at different speeds
   (reference › Depth and camera); the camera goes to where the event is (it pushes in on the
   detail, follows the thing that acts, pulls back when the picture gets bigger), and does one
   thing at a time. What leaves to the right comes back from the left: keep the direction of
   travel across a cut.
9. **Rhythm is contrast.** Fast cuts next to one long shot; a short stillness (0.3–0.75 s)
   before the moment that matters, which then plays at normal speed. Cuts, words and hits sit on
   the beat grid, computed from the tempo, never placed by eye (reference › Beat grid).
10. **Look at it as frames.** Export two frames a second (EffectCraft `comp.saveFrameAs`,
    FilmCraft `file.exportFrame`) and run the slide-deck test and the list below on them before
    the user sees a preview.

## In the apps

Check every command and its parameters with `app_commands` for the installed version first.

- **EffectCraft.** A key's ease is set per side with `keys.setEase` (`layer`, `path`, `time`,
  `side`, `speed`, `influence`): an arrival gets a high influence (70–90 %) at speed 0 on the
  incoming side of its last key and a low one (10–20 %) on the outgoing side of its first; a
  departure is the mirror. `keys.easyEase` on both keys of every move is the flat default this
  skill replaces; use it only for a move that eases both ways. Text: `layer.addTextAnimator`
  with its selector keyed per word, or `layer.applyTextPreset` retimed to the cues (`blurIn`
  and `fadeUpCharacters` are quiet; `bounceInWords` only for a playful character; `typewriter`
  only inside the product's own input field). Overlap layers with `layer.sequence`. Motion blur
  on the layers that move fast (`layer.setSwitch` with `switch: "motionBlur"`), off on
  backgrounds and text that is being read.
- **FilmCraft.** A punch-in or a move on a clip is keyframes on its motion effect
  (`effects.setParam` with `effect: "motion"`, then `effects.setInterpolation` with `easeOut`
  for an arrival and `easeIn` for a departure; `effects.setKeyframe` with `inInfluence` and
  `outInfluence` for a longer tail). Transitions: `effects.list` with `kind: "VideoTransition"`,
  `sequence.applyVideoTransition` with `frames`; a dissolve only inside one scene.

## Looks generated: take it out

- everything fades in and slides up; every scene enters the same way;
- one duration and one ease on every move;
- breathing, floating or pulsing loops on titles and UI standing in for motion;
- a title that keeps scaling or drifting after it landed; a slow creeping push late in a scene;
- bounce on interface elements; click rings; a screen shake or a flash;
- a typed headline with a caret outside the product's own input; letters spaced wide that pull
  together; text that fades out while it rises;
- a cross-fade or a color wipe between every pair of scenes; an empty frame between scenes;
- labels in the corners (a scene number, a timecode, a section name), a progress bar, a kicker
  above every headline, a headline block held on the left with a picture on the right: that is
  a page, not a shot;
- a small card alone on an empty background; the same object pinned at the same place through
  three or more shots;
- a move repeated more than twice in a film; a transition on every cut.

A calm brand is not an excuse for stillness, and an energetic one is not a reason for a move on
everything: one strong move per shot, in the character chosen in step 1.

## Checklist

- [ ] The motion character and the entrance and exit of each role are written in the plan file,
      and every shot follows them.
- [ ] One hero per frame; nothing competes with it.
- [ ] Arrivals land on a long tail, exits are shorter and accelerate; no move uses the default
      ease on both keys without a reason.
- [ ] Every line is on screen for its reading time (words ÷ 3 + 0.5 s) and is still while it
      is read.
- [ ] No frame is empty and frame 0 already moves; no more than three flat frames in a row.
- [ ] Every transition names its cause; hard cuts land on a beat, mid-move; no cross-fade
      between scenes.
- [ ] The last shot is at most a quarter of the film; the end card holds 1.5–2.5 s, of which a
      completely frozen picture at most 1.4 s.
- [ ] The slide-deck test passes (reference › The slide-deck test); nothing from the list above
      is left.
- [ ] Cuts and hits sit on computed beats; the beats add up to the length.

## At the end

In the summary of the piece: the motion character and why, the entrance and exit per role
(duration and ease), the transitions used and what causes each, and anything from the list
above that was kept on purpose, with the reason.

Parts adapted from motionmaxxing by Tejas Makwana and HyperFrames by HeyGen, Inc. (Apache 2.0),
and from cinetic by Leonxlnx and bang-motion by Bang Tutorial (MIT); the licenses are in
NOTICE.md next to this file.
