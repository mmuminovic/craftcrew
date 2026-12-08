# Motion direction: reference

Frames are at 30 fps (1 frame = 33 ms); at 25 fps take five sixths of the frame counts. These are
starting values: a reference the user gave, or a moment that breaks one on purpose, wins for that
moment. Sizes of type are in the skill `typography` (› Hierarchy for video); safe zones in
`social-formats`.

## Motion characters

Pick one for the piece and write it into the plan. A brand between two takes the calmer one.

| Character | Fits | A typical move | Overshoot | Cuts | Sound |
|---|---|---|---|---|---|
| calm, premium | luxury, beauty, finance, wellness, a brand film | 350–600 ms (10–18 f), long tails | none | few; shots of 2–4 s with motion inside them | soft hits, room for silence |
| clear, corporate | B2B, SaaS, institutions, explainers | 200–400 ms (6–12 f) | none | steady, 1.5–3 s | light ticks, a quiet bed |
| playful | consumer apps, food, games, family | 150–300 ms (5–9 f) | a small one on position or size, on one kind of element | lively, 0.8–2 s | pops and bright hits |
| energetic | sport, sales, launches, music | 100–250 ms (3–8 f), hard accelerations | none | fast, 0.3–1 s, with one longer shot for the payoff | loud hits, a whoosh on every fast move |

Opacity and color never overshoot, in any character. A spring that settles without a visible
bounce reads as premium; a visible bounce reads as playful; several bounces read as a cartoon.

## Durations

| What moves | Time | Frames |
|---|---|---|
| a small change: an icon, a tick, a state, one word | 100–200 ms | 3–6 |
| an interface element, a label, a caption-sized line | 200–400 ms | 6–12 |
| the hero: a headline, the product, a card | 400–800 ms | 12–24 |
| the camera, a full-frame move, a change of the whole ground | 800–2,000 ms | 24–60 |
| a fast move between two shots (a whip, a zoom through) | 130–600 ms | 4–18 |

- **Exits** take 40–50 % less time than the entrance of the same thing.
- **Anticipation** (a small move the other way) of 60–120 ms (2–4 f) before a big move, only for a
  playful or energetic character.
- An entrance that feels like a glitch is too short: slow the whole piece by about a second
  before you redesign it.
- A fast move carries motion blur that peaks on its fastest frame; a move slow enough to read
  carries none.

## Ease by role

| Role | Shape | EffectCraft (`keys.setEase`) | FilmCraft |
|---|---|---|---|
| arrive | fast at once, then a long tail | first key, `side: "out"`: influence 10–20 %; last key, `side: "in"`: speed 0, influence 70–90 % | `effects.setInterpolation` with `easeOut`; a longer tail with `effects.setKeyframe` and `inInfluence` 0.7–0.9 |
| leave | slow start, then it accelerates away | first key, `side: "out"`: speed 0, influence 70–90 %; last key, `side: "in"`: influence 10–20 % | `easeIn` |
| move while on screen (camera, re-layout, color) | eased at both ends | 60–75 % on both sides, or `keys.easyEase` | `bezier` on both keys |
| a camera passing through a station without stopping | never speed 0 in the middle | the drift speed on both sides of the middle keys (skill `spec-ad`) | not applicable |
| rotation, progress, a speed that is the point | constant | `keys.interpolation` with `interpolation: "linear"` | `linear` |

A long zoom looks even when the scale grows by the same percent on every frame; two linear scale
keys visibly slow down toward the end. Key the zoom in two or three steps with eased keys, or
move the camera instead of scaling the layer.

## Stagger and overlap

- The next element starts when the one before is 30–50 % done.
- Letters of one word: 1 frame apart. Words: 2–4 f apart in a fast hook, 4–6 f in a headline,
  8–12 f when a voice leads them. List items: 1–2 f (40–80 ms) apart.
- The whole stagger of one group stays under about 700 ms: with more than six items, group
  them or shorten the step.
- Letter by letter typing belongs only in the product's own input field, with an uneven human
  rhythm.

## Reading time and holds

- **Reading time = words ÷ 3 + 0.5 s** (about 0.3 s a word plus half a second). Four words: 1.8 s;
  seven words: 2.8 s. A one- or two-word chapter line may stay 0.4–0.6 s when a voice says it; a
  line no voice says stays at least 1.5 s.
- The last line of the film: at least 2 s. The end card: 1.5–2.5 s in all; within it, a picture
  where nothing at all changes lasts at most 1.4 s (a slow drift, a light or the music's tail
  keeps it alive).
- The last shot (from the last cut to the end) is at most a quarter of the film; claim and end
  card together about a fifth.
- A result on screen is held until it is read, then it becomes the next object. A hold with
  nothing to read is cut.
- A designed stillness of 0.3–0.75 s before the payoff is good; the payoff then plays at normal
  speed. More than three empty or flat frames in a row is a hole, not a pause.

## Titles in motion

Vary the entrance inside one film (not a fade and a slide for each), and keep the same entrance
for the same role:

| Entrance | Timing |
|---|---|
| word by word, from blurred to sharp and from clear to solid, no travel | 4 f a word, 2 f apart |
| word by word from a light tint to the full color, no change of position | 2–3 f apart |
| the whole line sharpening from a blur | 4–6 f |
| letter by letter for a name | 3 f apart |
| behind the subject: the title between the background and a cut-out of the person or product | lands with the shot |
| one word of the sentence cycling through options, then stopping on the right one | about 3 f an option |

A title leaves with a short blur and fade (4–8 f), word by word, or with the scene's own move.
One word per statement may carry the accent color, and the accent means one thing in the whole
film. A statement is centered only when it is paced to speech; otherwise it sits beside or over
what it talks about.

## Transitions with a cause

Three to five kinds in a film. In a designed film (motion graphics, a product film) at most a
third of the seams between scenes are hard cuts; in an edit of real footage hard cuts are the
norm (skills `talking-head-edit`, `broll-cutaways`).

| Transition | What causes it | How it is built |
|---|---|---|
| zoom through an object | a button, a lens, a window on screen | the camera goes to it in about 0.6 s, then it grows from small to past the frame in about 0.35 s, accelerating; its fill is the next scene's ground |
| the object becomes the world | a card or pill the viewer is watching | it grows past the frame in about 0.65 s, eased both ways, while what is around it blurs and fades in 0.3 s; the new content appears while it still grows |
| morph | one container turns into the next | its width and corners change in about 0.2 s with a short horizontal blur |
| carry across | the result of one scene is the input of the next | it shrinks to about 60 %, blurred most in the middle of the move, and lands inside the next scene as that builds around it |
| color flood | a change of state or mood | the hero stays while the whole ground changes color in about 0.4 s, eased both ways |
| whip | a jump to another place | a smear of 4–9 f in one direction; what arrives lands blurred and sharpens in about 4 f |
| iris from the click | a press or a tap | a circle opens from the pressed point onto the next scene in about 5 f |
| match cut | the same shape or motion on both sides | a hard cut on the fastest frame, direction and speed matched |
| dip cut | a planned hard cut | the outgoing frame darkens by about 40 % for 3 frames, then the cut |
| blur swap on one stage | new content in the same place | out: opacity to 0 with a blur in 4–6 f; in: sharp in 4 f; the ground never cuts |

Cut at the fastest frame of a move, never on a rest; a scene starts already moving.

## Depth and camera

- **Three depths in every frame:** far, middle (the subject and the text), near. On flat layers
  give them different speeds for the same camera move: far 0.1–0.3 of the camera's speed,
  middle 0.5–0.7, near 1.0–1.5. Layers at real depths under a 3D camera get this by themselves
  (skill `spec-ad`).
- **The focal point** sits on a crossing of the thirds, or dead center for a statement; the eye
  should land in the same region before and after a cut.
- **One camera move per beat**: push in, pull back, follow, or travel sideways; never two at
  once. A slow turn of a background stage: 3–5° a second.
- **The camera goes to the event**: it pushes in on typing or on the detail that matters, rides
  along with what acts, pulls back as the number of things grows.
- **Closer, not bigger type.** Interface text is made readable by moving the camera in on a
  fragment (text at least 4 % of the frame height, the fragment at least 55 % of the frame
  width), not by inflating the font inside the screen.
- **A subject the size of a thumb is a slide**: when empty ground fills half the frame, the
  camera is too far. Break a big world into places the size of the frame.
- **Each format is laid out for itself**: restack the layers for 9:16, 1:1 and 4:5 instead of
  cropping the 16:9.

## Beat grid

Frames per beat = fps × 60 ÷ BPM. Pick a tempo whose beat is a whole number of frames:

| BPM | 30 fps | 25 fps | 24 fps |
|---|---|---|---|
| 90 | 20 | – | 16 |
| 100 | 18 | 15 | – |
| 112.5 | 16 | – | – |
| 120 | 15 | – | 12 |
| 125 | – | 12 | – |
| 150 | 12 | 10 | – |
| 180 | 10 | – | 8 |

With any other tempo, compute each beat from its number (frame = round(beat × frames per beat))
and never add a rounded beat again and again: at 128 BPM and 30 fps that drifts 2 frames in 32
beats. Picture keys go on the nearest whole frame, sound on the exact beat time. Cut on the
beat, change the layout on the bar, and check that the beats add up to the length exactly.

## Rhythm

- A montage cuts every 0.13–0.8 s; ordinary shots run 1.8–3 s with motion inside them; a demo
  may hold one framing 7–10 s while the interface works.
- Something new to look at every 0.8–2.2 s; one thing first, held long enough to read, then a
  second, then many.
- At most a quarter of the beats are "the point": emphasis works because the rest is quieter.
  Big needs small around it.
- One strong move per shot; no move more than twice in a film.

## The slide-deck test

The piece is a slide deck, whatever moves inside it, when any of these is true:

1. Three or more scenes are whole frames swapped by opacity: one fades off, the next fades on.
   Scenes should change because the camera or the world moves.
2. Nothing carries through: no subject that keeps acting and no world the camera travels in,
   only a new full-frame picture per scene.
3. A scene has three levels of text (a small line above, a headline, a paragraph below). Two at
   most: one big line or number and one label.
4. A slow push on a still (100 → 105 %) is the only motion in the shot.
5. Every cut uses the same transition (a fade with a small scale bump).
6. The subject is a miniature in a mostly empty frame.
7. A list of features is three tiles side by side. Show one feature being used instead.

Fix the cause (step 7 of the skill: give the change a reason on screen), not the symptom.

## Numbers to check on the render

| Check | Passes when |
|---|---|
| the render | it plays, is not black, the picture moves, the length is the planned one, sound is there when planned |
| the proof is readable | interface text at least 4 % of the frame height; the fragment at least 55 % of the frame width |
| no hole | no more than 3 empty or flat frames in a row |
| the ending | nothing changing at the end for at most 1.4 s; the last shot at most 25 % of the film |
| one hero | two panels in a frame only if one has at least twice the other's area, or the camera moves between them |
| no page furniture | no corner labels, counters, timecodes, progress bars, header or footer bars, no kicker above a headline |

## When the user says

| They say | Change |
|---|---|
| "too fast" | slow every zoom and pan to about 0.7 of its speed, nothing else |
| "speed it up" | speed up the content and shorten the beat by the same amount; later beats move up |
| "the titles keep moving" | land them, then hold them completely still until they leave |
| "it feels like slides" | enter the next scene through an object on screen; cut a move in mid-flight |
| "it feels stiff" | longer tails on arrivals, overlap the elements, add the near and far layers |
| "it feels floaty" | shorten the moves, drop the idle loops, let landed things rest |
| "it looks cheap" | fewer moves and one ease per role; remove everything on the "looks generated" list |
