---
name: promo-video
description: Make a short promo or ad video for social media in EffectCraft or FilmCraft - a storyboard, hook, problem, product, proof, call to action and end card - in 6 (bumper), 15, 30 and 60 second cuts with burned-in captions, each format framed for itself, then export MP4 and a poster frame. Use it when the user asks for a promo, teaser, ad, reel, trailer or launch video.
---

# Promo video

A promo works when it is understood in the first seconds, with the sound off, on a phone.

## Plan first

1. **Brief.** Product, audience, the one thing to remember, the CTA, platforms (sizes from the
   skill `social-formats`), length. The idea fits in one sentence and has **one moment people
   remember** — the shot someone would retell to a friend; without one, go back to the skill
   `ad-creative`. The brand from `brand.json` (skill `brand-kit`). Material:
   the folders the user gave (screen recordings, footage, photos, logo, music).
2. **Script and storyboard, as a table** in the session's folder (`script.md`), one row per shot:
   number, time, the shot (framing, angle, camera move), the action, on-screen text, voice/music
   (a voice-over only when the user asked for one; it is written and recorded with the skill
   `voice-over`), and where the picture comes from (footage, a screen recording, a still, a
   generated clip). One clear action per shot. The shots' lengths add up to the cut's length:
   check the sum. If a shot can go and the story still works, it goes. The structure for a 15 s
   cut:

   | Time | Part | What it does |
   |---|---|---|
   | 0–2 s | **Hook** | the product in use, a face, or a bold line; no logo intro |
   | 2–6 s | **Problem** | the pain in one line the audience recognizes |
   | 6–11 s | **Product** | how it solves it: 2–3 quick shots of the real product |
   | 11–13 s | **Proof** | a number, a rating, a short quote |
   | 13–15 s | **CTA and end card** | logo, one verb ("Download free"), store badges if an app |

   30 s and 60 s cuts add more product and proof; keep the hook and the end card. What the video
   says, the angle and the proof come from the skill `ad-creative` when it is an ad. The
   placement changes the cut:

   | Placement | Length | What matters |
   |---|---|---|
   | Reels / TikTok / Shorts (9:16) | 6–30 s | the message clear in 2–3 s; looks native to the platform, not like a TV spot |
   | YouTube in-stream, skippable (16:9) | 15–60 s | the hook **and the brand** before the skip button (~5 s) |
   | Bumper (16:9) | 6 s | hook, the remembered moment, end card: one idea, one or two shots, no intro |
   | Feed video (1:1, 4:5) | 10–30 s | works muted, text on screen carries it |

   A 6 s bumper is a new cut made of the hook, the remembered moment and the end card, not the
   first 6 seconds of the 15 s one.
3. **The hook is three parts** in the first 1–3 s, written into the script, each doing its own
   job: what is seen (stops the thumb), what is said (opens a question), the text on screen
   (carries the hook with the sound off). The text never just repeats the voice.
4. **The next seconds (3–15 s) keep the hook's promise:** if the hook asks "what causes this",
   the next shot starts answering, not the brand story. A new hook needs a new on-ramp.
5. **Fonts**, before you build. Follow the skill `typography`. Roles: headline (hook, title
   cards), supporting line, CTA (end card) and captions; at most two families. Fonts from
   `brand.json` (`fonts.heading`, `fonts.body`, `fonts.captions`), else a pair from the
   `typography` reference, written into `script.md`. Check every role in **both** EffectCraft
   (`text.fonts {query}`: the family and a listed style) and FilmCraft (`fonts.list`: the family;
   captions always draw its SemiBold), with the name each app accepts
   (`fonts.<role>.apps.<app>`). Missing in one of them: the role's `fallback` in both, so a role
   looks the same in every shot.
6. **Text on screen:** words per screen, time on screen and sizes for the format from the
   `typography` reference (› Hierarchy for video), inside the safe band (skill `social-formats`).
   Over footage Regular or heavier, never Light, Thin or hairline serifs, and always a panel, an
   outline or a soft shadow behind it (`typography` › Text over footage): in EffectCraft a shape
   layer under the text, `stroke` and `strokeWidth` on `layer.setText`, or a shadow effect. Text
   enters and leaves the same way every time (a short fade or slide), is still while it is read,
   and never flickers or shows for a frame or two. Title cards and the end card follow the skill
   `graphic-design`.
7. **Captions** for speech in the `captions` font, one style for the whole video (`typography` ›
   Captions): one or two lines, white with a dark outline or the brand's text color on a band,
   above the bottom safe area, no animation in or out, each as long as its sentence.

## Build

Check every command and its parameters with `app_commands` for the installed version first.

- **EffectCraft** (motion graphics, text animation, app screens):
  - a project and a composition per format: `file.newProject`, then `comp.new` with `name`,
    `width`, `height`, `frameRate`, `duration`;
  - material: `file.import` with `paths` (and `addToComp`);
  - text, shapes and animation: find the commands with `app_commands` (filter `"text layer key"`);
  - render: `renderQueue.add` with `comp`, `format` (`h264`) and `output`, then `renderQueue.render`.
- **FilmCraft** (editing footage, music, captions):
  - a project and a sequence per format: `file.newProject`, `file.newSequence` with `width`,
    `height`, `fps`;
  - material: `file.import` with `paths`; on the timeline: `timeline.place`;
  - captions: `captions.import` from an `.srt` you write in the session's folder (one line per
    on-screen sentence, timed to the cut), or the app's caption commands (filter `"caption"`);
  - caption style, right after the import: `captions.setStyle` with `track`, `font`, `size`,
    `color`, `background` and `backgroundColor` (a band) or `outline` and `outlineColor`,
    `anchor: "bottom"` and `margin` (a fraction of the frame height) that clears the bottom safe
    area. The same style on the caption track of every sequence, the size scaled to the format;
  - export: `file.exportMedia` with `path`, `format` (`h264`), `range`, `wait: true` and
    `burnCaptions: true` (otherwise the captions and their font are not in the video).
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
- Cut to the music's beat where there is music; no shot longer than ~2 s in the first 6 s.
- **Voice-over** (only when the user asked for one; never on your own): record it with
  `narrate` line by line and place it with the skill `voice-over` **before the music**, so the
  music is made when the voice is locked and its peak does not fight the voice. Captions come
  from the clips' `.srt`.
- **Music:** if the material has none (or the user asks for it), make it in SoundCraft with the
  skill `music-for-video` once the cut is locked: one bounce per cut, exactly its length, the peak
  on the CTA, the ending on the end card. Put the WAV under the video — FilmCraft: `file.import`
  with `paths`, then `timeline.place` on an audio track; EffectCraft: `file.import` with
  `addToComp` — or move it with `transfer`.
- Sound: music under voice (12–18 dB below it, ducked where the voice speaks), about −14 LUFS
  overall; the video must still work muted.

## Check before you deliver

- [ ] A frame every second of the first 6 s and the end (FilmCraft `file.exportFrame`,
      EffectCraft `comp.saveFrameAs`), looked at side by side: hook visible at once, product early,
      brand in the first 3 s (before ~5 s in a skippable YouTube ad).
- [ ] Muted, the story is understood from the picture and the text alone; afterwards someone can
      say the message in one sentence.
- [ ] No shot that could go without a loss; the lengths add up to the cut.
- [ ] Every format framed for itself, nothing stretched; generated clips: faces and objects stay
      the same from shot to shot, nothing melts.
- [ ] Every line of text readable at phone size, inside the safe zones, on screen long enough.
- [ ] Captions on, matching what is said.
- [ ] No fallback font: every text is in the planned font (checked in the app and on the export).
      EffectCraft `file.findMissing {what: "fonts"}` is empty, FilmCraft `graphics.fonts.used`
      has no `missing: true`, and frames with text and with captions, looked at zoomed in
      (`app_screenshot` of the frame from the render), show the planned letter shapes, not Inter
      (`typography`, step 7). A fallback font is an error: fix it and render again.
- [ ] Text over footage on a panel, outline or shadow, Regular or heavier; no flicker.
- [ ] Captions in the same font, size, color and place in every cut and every format.
- [ ] When the user asked for a voice-over: recorded with narrate, captions from its .srt.
- [ ] End card: logo, CTA verb, for at least 2 s.
- [ ] Music ends on the end card (no fade running past it); the voice stays clearly above it.
- [ ] Exact length and size per cut; MP4 H.264, 30 fps (or the footage's rate), AAC audio.
- For a deeper look use the skill `creative-review` on the export.

## Deliver

- `<campaign>_<platform>-<placement>_<length>s_<w>x<h>.mp4`, e.g. `launch_instagram-reel_15s_1080x1920.mp4`;
  new versions `-v2`, never over an older file.
- A poster frame per cut (a strong frame, not the first black one) as PNG with the same name.
- The project files (`.ecproj` / FilmCraft project) saved in the session's folder so the next
  message can change them.

## At the end

A table: cut, length, size, file, poster, fonts (family and style per role: headline,
supporting line, CTA, captions); any font replaced by its fallback and in which app; and what
you would change with better material. Then 3–5 sentences for the client or the team: why this
hook, this rhythm and this last shot serve the goal; when there is a real dilemma, offer one
alternative edit (another hook or another order) — the first cut is rarely the best.

Parts adapted from marketingskills by Corey Haines (MIT; the license is in NOTICE.md next to
this file).
