---
name: promo-video
description: For a promo, teaser, ad, reel, trailer or launch video for social media in EffectCraft or FilmCraft - hook-first, the first 3 seconds designed, motion on every shot, burned-in captions, 6, 15, 30 and 60 s cuts with 2-3 hook variants, each format framed for itself, MP4 and a poster frame.
---

# Promo video

People decide in the first second whether to keep watching, on a phone, with the sound off. A promo
is built backwards from that: **the hook first, then the reason to stay, then the rest.** The most
common failure is a slideshow: a logo, a title card that fades in, a still, another title card, each
segment the same length, nothing moving. That is a presentation, not a video, and it is scrolled
past. Every rule below exists to avoid it.

How things move (the motion character, easing by role, durations, stagger, reading time,
transitions and the "looks generated" list) is in the skill `motion-direction`, which comes with
this one: its numbers are not repeated here.

## The mindset

- **The first 3 seconds are half the work.** Spend as much time on them as on the other 12–57.
- **Show, don't tell.** The product in use, a face, a result, a change on screen; never a sentence
  on a plain background explaining what the product does.
- **Something changes every 1–2 s in the first 6 s**: a cut, a punch-in, a camera move, a new word.
  A frame that holds still longer than that must be holding still on purpose (a reveal, a beat of
  silence before the payoff).
- **Every shot moves**: footage, a camera move on a still, kinetic type, a reveal. Nothing just sits
  there and fades.
- **Keep a question open** until the end: the hook promises something, the body pays it off in
  steps, each step opens the next ("but…", "and then…", a number that counts up).
- **Sound is part of the edit**: a hit on the first frame, whooshes on fast moves, an impact on the
  reveal, the music's peak on the CTA. Still understood muted.

## Material first

The hook is only as good as the picture in it. What makes the video far better (shared rules:
skill `craftcrew-basics` › Material, references and quick questions):

- **real footage or a screen recording** of the product in use (an app: a screen recording of the
  main flow; a physical product: phone footage of it being used, unboxed, poured, worn);
- **photos of the product** and the **logo file** (SVG or PNG);
- a **face**: the founder or a customer talking to camera (a 3-second clip is enough for a hook);
- an **ad or video the user likes** as a reference for pace and look.

Not in the material folders and this message may ask (see your instructions)? Put the one or two
that matter most into the quiz as `files` questions, each with a one-line `why`. Ask also when the
direction really splits (a funny hook or a serious one, a face or a demo), as a `choice` question.
Without them: free stock footage or photos for the setting (Pexels, Pixabay; `fetch_file` with the
source and license), the product built from what exists (its site's screenshots, its logo), and in
the summary what material would make the next cut better. Never fake the product itself with stock.

## Plan

1. **Brief.** Product, audience, the one thing to remember, the CTA, platforms (sizes from the
   skill `social-formats`), length. The idea fits in one sentence and has **one moment people
   remember** — the shot someone would retell; without one, go back to the skill `ad-creative`.
   The brand from `brand.json` (skill `brand-kit`). Material: the folders the user gave.
2. **Hooks: candidates, then a choice.** Write **at least 5 hooks of different types** from
   [hooks.md](hooks.md) (result first, contrarian claim, curiosity gap, pattern interrupt,
   before/after, POV pain, number, "stop doing X", demo in hand, social proof), each with its three
   parts: what is seen, what is said, the text on screen. Score each with the table in
   [hooks.md](hooks.md) › Scoring and keep the best. **For an ad, make 2–3 hook variants** with the
   best scores and different types: the same body, a different first 3 s, each its own cut
   (`…_hookA`, `…_hookB`), so the user can test them. All candidates and their scores go into
   `script.md`.
3. **The first 3 seconds, frame by frame**, written into `script.md` before anything else:

   | Time | Job | What is on screen |
   |---|---|---|
   | 0.0–0.5 s | **Stop the thumb** | the strongest picture of the video, already moving on frame 1 (a punch-in, a hand entering, a pour, a fast move); the hook text on screen from frame 1. Never black, a logo, a fade-in or a slow build |
   | 0.5–1.5 s | **Open the loop** | the line that makes them want the answer (said and on screen, not the same words), a cut or a punch-in on the key word |
   | 1.5–3.0 s | **Tease the payoff** | a glimpse of the result or the product, a second cut; the viewer now knows what they will get by staying |

   Describe each of these three moments as a shot: framing, what moves, the text, the sound.
4. **The body: beats, not segments.** One row per shot in `script.md`: number, time, the shot
   (framing, angle, camera move), the action, on-screen text, voice/music/sound effect, and where
   the picture comes from (footage, screen recording, still with a camera move, a generated clip).
   One clear action per shot. A **re-hook every 3–5 s**: a new question, a "but", a number, a
   surprising shot, a change of angle or pace. The shots' lengths add up to the cut: check the sum.
   Every line said or shown is written and edited with the skill `copywriting`: in the
   customer's words, one idea, short enough to be read in its shot.
   If a shot can go and the story still works, it goes. A 15 s cut, as beats:

   | Time | Beat | What it does |
   |---|---|---|
   | 0–3 s | **Hook** | step 3; the product or its result is already in it |
   | 3–7 s | **Pay off the hook, start the proof** | the hook's promise starts being answered at once, shown in the product, not explained |
   | 7–11 s | **Escalate** | 2–3 fast shots of the real product; a re-hook ("and it also…", a bigger result) |
   | 11–13 s | **Proof** | a number counting up, a rating, a short quote on a face |
   | 13–15 s | **CTA and end card** | logo, one verb ("Download free"), store badges if an app; the music's last hit |

   30 s and 60 s cuts add more escalation and proof, each part opening with its own re-hook; the
   hook and the end card stay. The beats overlap and flow: no title card between them. What the
   video says, the angle and the proof come from the skill `ad-creative` when it is an ad. The
   placement changes the cut:

   | Placement | Length | What matters |
   |---|---|---|
   | Reels / TikTok / Shorts (9:16) | 6–30 s | the hook clear in 1–2 s; looks native to the platform (handheld, a face, text like a creator's), not like a TV spot |
   | YouTube in-stream, skippable (16:9) | 15–60 s | the hook **and the brand** before the skip button (~5 s) |
   | Bumper (16:9) | 6 s | hook, the remembered moment, end card: one idea, one or two shots, no intro |
   | Feed video (1:1, 4:5) | 10–30 s | works muted, text on screen carries it |

   A 6 s bumper is a new cut made of the hook, the remembered moment and the end card, not the
   first 6 seconds of the 15 s one.
5. **The next seconds keep the hook's promise:** if the hook asks "what causes this", the next shot
   starts answering, not the brand story. A new hook needs a new on-ramp.
6. **Fonts**, before you build. Follow the skill `typography`. Roles: headline (hook, kinetic
   lines), supporting line, CTA (end card) and captions; at most two families. Fonts from
   `brand.json` (`fonts.heading`, `fonts.body`, `fonts.captions`), else a pair from the
   `typography` reference, written into `script.md`. Check every role in **both** EffectCraft
   (`text.fonts {query}`: the family and a listed style) and FilmCraft (`fonts.list`: the family;
   captions always draw its SemiBold), with the name each app accepts
   (`fonts.<role>.apps.<app>`). Missing in one of them: the role's `fallback` in both, so a role
   looks the same in every shot.
7. **Text on screen moves with the voice and the beat.** Short phrases (1–4 words at a time),
   appearing word by word or phrase by phrase on the spoken word or the beat, with the entrance
   of its role from the skill `motion-direction` (it arrives fast and settles, never a slow
   fade); the key word bigger or in the accent color. Never a centered paragraph, never a whole sentence fading in at once. Words
   per screen, time on screen and sizes for the format from the `typography` reference
   (› Hierarchy for video), inside the safe band (skill `social-formats`). Over footage Regular or
   heavier, never Light, Thin or hairline serifs, and always a panel, an outline or a soft shadow
   behind it (`typography` › Text over footage): in EffectCraft a shape layer under the text,
   `stroke` and `strokeWidth` on `layer.setText`, or a shadow effect. One motion character for
   the whole video (`motion-direction`, step 1); on screen for its reading time and still while
   it is read; it never flickers or shows for a frame or two. The end card follows the skill `graphic-design`.
8. **Captions** for speech in the `captions` font, one style for the whole video (`typography` ›
   Captions): one or two lines, white with a dark outline or the brand's text color on a band,
   above the bottom safe area, no animation in or out, each as long as its sentence. Captions are
   not the kinetic text: the hook lines are designed type, the captions transcribe the voice.
   Page sizes, placement per format, side files and the active-word style: skill `captions`.

## Edit grammar: how it stops looking like a slideshow

| Instead of | Do |
|---|---|
| a still on screen with a fade in and out | a camera move on it: a slow push-in (100 → 110 % over the shot), a pan across, or a fast punch-in on the beat; parallax when it has a cut-out (subject and background on two layers moving at different speeds) |
| a title card between parts | the words over the picture, kinetic, on the beat; the next shot already started |
| every shot the same length | rhythm: fast cuts in the hook and the escalation, one longer shot where the payoff lands (lengths: `motion-direction` › Rhythm) |
| a straight cut between unrelated shots | a transition with a cause (`motion-direction` › Transitions with a cause): a match cut, a whip, a zoom through an object, or a cut on the action |
| the product shown once, wide | a wide, then a punch-in on the detail that matters (130–150 % scale, 3–6 frames), then the result |
| one speed | a speed ramp into the key moment (fast, then slowed at the reveal), a freeze frame with a word on it |
| silence on the cuts | a whoosh on whips and fast moves, an impact on the reveal and the first frame, a riser into the CTA; the music's beat drives the cut points |
| the logo first | the logo at the end card, the brand shown in use earlier (the product, the app's colors) |
| a new price that simply appears | the price move: the old price struck through first, then the new one lands ([hooks.md](hooks.md) › The price move) |
| an ending that just stops, where the video plays again by itself | a loop seam: the last frame leads into the first ([hooks.md](hooks.md) › The loop seam) |

Keep it in the brand's tone: the motion character from `motion-direction` (a calm brand gets
slower moves and softer hits), but still motion on every shot and a hook in the first second. Overdoing it (a transition on every cut, shaking text)
is as amateur as doing nothing: one strong move per shot.

## Build

Check every command and its parameters with `app_commands` for the installed version first.

- **EffectCraft** (motion graphics, kinetic text, camera moves on stills, app screens):
  - a project and a composition per format: `file.newProject`, then `comp.new` with `name`,
    `width`, `height`, `frameRate`, `duration`;
  - material: `file.import` with `paths` (and `addToComp`);
  - text, shapes and animation: find the commands with `app_commands` (filters `"text layer key"`,
    `"text animator"`, `"keyframe ease"`, `"transform scale position"`); every still gets
    position/scale keyframes (a push-in or a punch-in) and the text an animator or keyframes per
    word or phrase;
  - motion blur on fast moves, a whip between shots: filter `"motion blur"`, `"blur directional"`;
  - render: `renderQueue.add` with `comp`, `format` (`h264`) and `output`, then
    `renderQueue.render`.
- **FilmCraft** (editing footage, rhythm, music, captions):
  - a project and a sequence per format: `file.newProject`, `file.newSequence` with `width`,
    `height`, `fps`;
  - material: `file.import` with `paths`; on the timeline: `timeline.place`;
  - punch-ins, speed ramps and transitions: find them with `app_commands` (filters
    `"scale zoom keyframe"`, `"speed retime"`, `"transition"`); cut on the beat markers;
  - captions: `captions.import` from an `.srt` you write in the session's folder (one line per
    on-screen sentence, timed to the cut), or the app's caption commands (filter `"caption"`);
  - caption style, right after the import: `captions.setStyle` with `track`, `font`, `size`,
    `color`, `background` and `backgroundColor` (a band) or `outline` and `outlineColor`,
    `anchor: "bottom"` and `margin` (a fraction of the frame height) that clears the bottom safe
    area. The same style on the caption track of every sequence, the size scaled to the format;
  - export: `file.exportMedia` with `path`, `format` (`h264`), `range` and `burnCaptions: true`
    (otherwise the captions and their font are not in the video). CraftCrew follows the export:
    the answer comes when the file is complete.
- **Hook variants:** build the body once, then a composition or sequence per hook that starts with
  that hook and continues into the same body.
- **Each format is framed for itself:** a composition or sequence per format, with the shots
  reframed so the subject stays whole (footage shot with room around the subject, or a still made
  for that format). A vertical video is never stretched or squeezed into 16:9. When there is no
  room, put the shot on a blurred, enlarged copy of itself as the background (a duplicate under
  it, scaled to fill and blurred; find the commands with `app_commands`, filter `"blur scale"`).
- **Generated clips** (from an AI video tool such as ArtCraft, brought by the user): a key frame
  as a still for every shot first (the rules of the skill `graphic-design` › Generated pictures),
  then image-to-video from it; the motion prompt describes only the movement (what moves and how,
  the camera move, the pace, what stays still), not the scene again. 2–3 takes per shot, chosen
  for the acting and the motion, not only the look; one model for the whole video so it looks
  the same; tool, model, prompt and the chosen take per shot in `prompts.md`. Short generated
  clips are fine: short shots in rhythm work better on social anyway.
- **Voice-over** (only when the user asked for one; never on your own): record it with
  `narrate` line by line and place it with the skill `voice-over` **before the music**, so the
  music is made when the voice is locked and its peak does not fight the voice. The hook line is
  the first thing said, at 0.0–0.3 s, never after a musical intro. Captions come from the clips'
  `.srt`.
- **Music and sound design:** if the material has none (or the user asks for it), make it in
  SoundCraft with the skill `music-for-video` once the cut is locked: one bounce per cut, exactly
  its length, energy from the first frame, a hit on the hook, the peak on the CTA, the ending on the
  end card; and the sound effects (whoosh, impact, riser) as their own stem placed on the cuts. A
  track the user gives wins. Put the WAVs under the video — FilmCraft: `file.import` with `paths`,
  then `timeline.place` on an audio track; EffectCraft: `file.import` with `addToComp` — or move
  them with `transfer`.
- Sound: music under voice (12–18 dB below it, ducked where the voice speaks: in FilmCraft
  `essentialSound.generateDucking` with the music `clips`), about −14 LUFS overall
  (`loudnessLufs: -14` on the export); the video must still work muted.
- The half-resolution preview: in FilmCraft `scale: 0.5` on `file.exportMedia`, in EffectCraft
  `resolution: "half"` on `renderQueue.add`.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | `script.md`: the brief, at least 5 hooks with their scores, the first 3 s frame by frame, the beats of each cut, the fonts; no work in the apps | the hooks and their scores, the 0–3 s table, the shot list | the hook (or 2–3 for an ad) is chosen; each cut's shot lengths add up; every shot has a source |
| `material` | a picture for every shot in the session's folder: footage, screen recordings, stills, key frames for generated clips, stock with its source and license | a contact sheet of one frame per shot | every shot of the script has its picture; the product is never stock |
| `voice` | the voice-over clips and `vo-script.md` (skill `voice-over`), only when the user asked for one | the clips' lengths against the script, and one line listened to | every line recorded and inside its time |
| `preview` | the main cut (one hook, one format) rendered at half resolution with a rough sound bed, and its frames at 0.0, 0.5, 1.0, 1.5, 2.0 and 3.0 s | the half-resolution MP4 and the six frames side by side | the slideshow and stranger tests pass on the frames; the length is exact |
| `fixes` | the review's notes and the checklist's failures fixed in the projects; the music for the locked cut (skill `music-for-video`) | a new half-resolution render of what changed, with its frames | nothing from the review is open; the cut is locked |
| `finals` | every cut, hook variant and format at full size with burned-in captions, a poster frame per cut, the projects saved | the poster frames and one frame per format | the whole checklist passes; names as in Deliver |

## Check before you deliver

- [ ] **The slideshow test.** Frames at 0.0, 0.5, 1.0, 1.5, 2.0 and 3.0 s (FilmCraft
      `file.exportFrame`, EffectCraft `comp.saveFrameAs`), side by side: each one looks different
      from the one before; frame 0.0 is not black, a logo or an empty background; the hook text is
      readable on frame 0.0 or 0.5.
- [ ] **The stranger test**, on frame 0.0 at phone size: would someone who has never heard of the
      product stop scrolling? Muted, is the hook understood from frames 0–3 s alone?
- [ ] A frame every second up to 6 s and the end: the product early, the brand in the first 3 s
      (before ~5 s in a skippable YouTube ad), a change every 1–2 s, no title card.
- [ ] Every shot moves (footage, a camera move, kinetic text); no still that only fades.
- [ ] The checklist of the skill `motion-direction` passes: one motion character, eases by role,
      reading time, transitions with a cause, nothing from its "looks generated" list.
- [ ] A re-hook at least every 5 s; the hook's promise is paid off before the end card.
- [ ] Muted, the story is understood from the picture and the text alone; afterwards someone can
      say the message in one sentence.
- [ ] No shot that could go without a loss; the lengths add up to the cut.
- [ ] Every format framed for itself, nothing stretched; generated clips: faces and objects stay
      the same from shot to shot, nothing melts.
- [ ] Every line of text readable at phone size, inside the safe zones, on screen long enough;
      text moves in with the voice or the beat, no centered paragraphs.
- [ ] Captions on, matching what is said.
- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
      EffectCraft `file.findMissing {what: "fonts"}` is empty, FilmCraft `graphics.fonts.used`
      has no `missing: true`, and frames with text and with captions, looked at zoomed in
      (`app_screenshot` of the frame from the render), show the planned letter shapes, not Inter
      (`typography`, step 7). A fallback font is an error: fix it and render again.
- [ ] Text over footage on a panel, outline or shadow, Regular or heavier; no flicker.
- [ ] Captions in the same font, size, color and place in every cut and every format.
- [ ] When the user asked for a voice-over: recorded with narrate, the hook line first,
      captions from its .srt.
- [ ] Sound hits on the first frame and the reveal; the music ends on the end card (no fade
      running past it); the voice stays clearly above it.
- [ ] End card: logo, CTA verb, for at least 2 s.
- [ ] Exact length and size per cut; MP4 H.264, 30 fps (or the footage's rate), AAC audio.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.
- For a deeper look use the skill `creative-review` on the export.

## Deliver

- `<campaign>_<platform>-<placement>_<length>s_<w>x<h>.mp4`, e.g. `launch_instagram-reel_15s_1080x1920.mp4`;
  hook variants `…_15s_hookA_1080x1920.mp4`; new versions `-v2`, never over an older file.
- A poster frame per cut (the hook's strongest frame, not the first black one) as PNG with the
  same name.
- The project files (`.ecproj` / FilmCraft project) saved in the session's folder so the next
  message can change them.

## At the end

A table: cut, hook (type and line), length, size, file, poster, fonts (family and style per role:
headline, supporting line, CTA, captions); any font replaced by its fallback and in which app.
Then the hook candidates with their scores and why the chosen one(s) won, which material came from
the user and which from the web (with sources), and what material would make the next cut better
(real footage, a face, the product in use). Then 3–5 sentences for the client or the team: why this
hook, this rhythm and this last shot serve the goal; when there is a real dilemma, offer one
alternative edit (another hook or another order) — the first cut is rarely the best.

Parts adapted from marketingskills by Corey Haines (MIT; the license is in NOTICE.md next to
this file).
