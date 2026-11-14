# Prompt shapes per model

How each model family likes its prompt laid out, as these models were known in 2026. Models change
often and a tool may wrap a model in its own fields: **check the tool's own guide** for the
version the user has, and follow it where it differs. The sections of the prompt and their order
stay the ones in SKILL.md; this page only says how each model wants them written. A faster or
smaller variant of a family (`-fast`, `-lite`, `-turbo`, `-mini`) takes its family's shape. A model
not listed here: write to the family it most resembles and say so in `prompts.md`.

## Seedance (2.x)

- **Shape:** subject (pinned to two or three stable features) → action → scene → light and color
  → camera → style → quality → constraints. Read as an instruction, not as ad copy.
- **Several beats:** an ordered list, `Shot 1`, `Shot 2`, each headed with its time span; few,
  wide spans rather than many tight ones.
- **Camera:** plain shot words (close-up, medium shot, slow push-in, steady lateral track, fixed
  shot); one move per shot, several at once make the picture unstable.
- **Motion:** tie it to body parts (hands, head, shoulders) with range, speed and force; slow,
  continuous small moves render far better than bursts; let one move's momentum feed the next.
  Emotion through posture, breath and gaze, not named feelings.
- **Audio:** marked inline: dialogue in `{}`, music in full-width parentheses `（）`, sound
  effects in `<>`; only marked dialogue moves the lips. One language per line, a less common one
  named ("says in Japanese {…}"). It also has a subtitle marker: do not use it.
- **References:** each by its slot (`Image 1`, `Video 1`, `Audio 1`) in upload order, a subject
  bound to it with a label such as `Subject 1@Image 1`, the same label every time. Four or five
  assets at most; more than four people causes twins. A face: one headshot and one full-body
  image, not a multi-view sheet.
- **Avoid:** no negative field. Say plainly "keep it subtitle-free, no logo, no watermark": it
  tends to add them. Named people and brands get refused or swapped: describe, do not name. A soft
  or noisy start frame flickers; long, crowded or contradictory prompts fail quietly. Style tags
  ("cinematic, 4K") do nothing.
- **Start:** open with the subjects already in place, mid-scene, unless a reveal is the point.

## Kling (3.x)

- **Shape:** like a director's script: subject first (the same words every time it recurs, so
  faces and outfits hold) → action in concrete verbs → camera → setting and atmosphere. Two to five
  short sentences, one idea each.
- **Several beats:** split into shots, each with its own framing, subject and motion; they come
  back stitched into one video. Short clips hold motion tighter; long ones drift.
- **Camera:** real cinematography words (macro close-up, profile shot, POV, tracking shot, dolly
  zoom, rack focus) and the camera's relation to the subject (follows her, holds when she stops).
  Unwritten, it stays still or drifts.
- **Audio:** made by default. Each speaker a unique label with role and voice in brackets, bound to
  an action: `[Customer: woman in her kitchen, warm, unhurried]: "this took three minutes"`.
  `Immediately,` tightens a line to the beat before it. Speech in lowercase, capitals for names
  and acronyms only.
- **References:** start frame as an anchor (text and signs in it kept), an end frame for a planned
  transition; reference elements named by its tags `@Element1`, `@Element2`, which keep several
  people apart.
- **Avoid:** no negative field: name the clean state instead of the fault. Aesthetic tag strings
  do nothing; when people blend or details wander, simplify the wording.

## Veo (3.x)

- **Shape:** camera first, then subject, action, context, style and mood: shot size, angle and
  move → the subject by a few stable features → concrete verbs → the surroundings → the look and
  the color of the light.
- **Several beats:** timestamped segments, `[00:00-00:02]`, `[00:02-00:04]`, each opening with its
  own shot; every beat and every line short enough to land in its span.
- **Camera:** standard film words (eye-level, top-down, dolly, crane, slow pan, two-shot, macro,
  shallow focus); one move per shot, allowed to finish.
- **Audio:** speech in quotation marks with how it is said; `SFX:` before an effect, `Ambient
  noise:` before the soundscape. Say plainly whether there is dialogue, effects, music or silence.
- **References:** a start frame: write the motion and change only; two frames: the transition.
  Reference images named where they are used ("using the provided images of the woman and the
  kitchen, a medium shot…").
- **Avoid:** no separate field: describe what fills the frame instead of what is missing. Vague or
  contradictory wording weakens it; precise adjectives and adverbs help.

## Wan (2.7 and later)

- **Shape:** plain prose, no fixed template, the most important and what must stay the same
  first: subject (appearance, clothes, expression, pose) → scene → motion (speed, weight, tone) →
  camera → light → style.
- **Several beats:** each shot in the prompt with a time range and a framing:
  `Shot 1 [0–3 s] wide shot: …`; subjects carry from shot to shot.
- **Camera:** framing and move in film words (pan, dolly, tracking, orbit); unwritten, it holds.
- **Motion:** what moves, how fast, with what weight, in which order, and what stays still.
- **Audio:** dialogue written naturally in the text, no markers. A driving audio track (a voice,
  a beat) locks the motion to it; without one it adds its own music or effects, so say what
  should be heard.
- **References:** start frame as the first frame, last frame as the target; image or video
  references go with the call and are not named in the text.
- **Avoid:** no negative field: describe the clean state.

## Grok Imagine (video)

- **Shape:** short and front-loaded, about 30–60 words; the first 20–30 carry the most weight.
  Subject and the one action in the first sentence → camera move → atmosphere and light → one
  audio line → what must stay unchanged, last.
- **One action per clip:** strongest from a still start frame; keep to one moving subject and one
  camera path.
- **Camera:** name a move (push-in, orbit, crane, tracking, rack focus, a locked frame); unwritten,
  the frame stays locked. Not "cinematic".
- **Motion:** strong verbs (drifts, unfurls, surges) and how it builds, not "moves".
- **Audio:** its own line (optionally starting with `AUDIO:`), granular: the material and the
  source of each sound, each tied to an action; or silence, said explicitly.
- **Preservation:** with a start frame, describe only what changes and pin the rest ("keep the
  face, the outfit and the label unchanged").
- **Avoid:** no negative field and "no X" is unreliable: write everything as the state you want.
  Quality tags do nothing. Change one thing between takes.

## Gemini (Omni)

- **Shape:** concrete detail on the scene and mood, the subject's motion (specific, not "make it
  move"), the camera, the light, any on-screen text as the exact string, and the audio.
  Everyday film and photo words; it uses its knowledge of the world, so do not over-specify.
- **Several beats:** natural time words ("after three seconds, a figure enters") or timecodes.
  Ask for "a single continuous shot, no cuts" when you want one take.
- **Audio:** music with its character, effects as concrete cues, dialogue; plain exclusions work
  here ("no dialogue", "no extra sound effects").
- **Editing an existing clip** is its strength: say the one change (a restyle, an added object,
  other light) and "keep everything else the same"; one change per round, kept short.
- **References:** an image is read as the first frame unless you say it is only a reference.
- **On-screen text:** it renders text better than most, but text, captions and the logo are still
  set in the edit (`promo-video`), never generated into the clip.
- **Faults it shows:** complex fast motion, text not always exact, identity drifting over several
  edits: check faces and details after every change.
