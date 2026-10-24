---
name: promo-video
description: Make a short promo or ad video for social media in EffectCraft or FilmCraft - hook, problem, product, proof, call to action and end card - in 15, 30 and 60 second cuts with burned-in captions, then export MP4 and a poster frame. Use it when the user asks for a promo, teaser, ad, reel, trailer or launch video.
---

# Promo video

A promo works when it is understood in the first seconds, with the sound off, on a phone.

## Plan first

1. **Brief.** Product, audience, the one thing to remember, the CTA, platforms (sizes from the
   skill `social-formats`), length. The brand from `brand.json` (skill `brand-kit`). Material:
   the folders the user gave (screen recordings, footage, photos, logo, music).
2. **Script, as a table** in the session's folder (`script.md`): time, what is seen, on-screen
   text, voice/music (a voice-over only when the user asked for one; it is written and recorded
   with the skill `voice-over`). The structure for a 15 s cut:

   | Time | Part | What it does |
   |---|---|---|
   | 0–2 s | **Hook** | the product in use, a face, or a bold line; no logo intro |
   | 2–6 s | **Problem** | the pain in one line the audience recognizes |
   | 6–11 s | **Product** | how it solves it: 2–3 quick shots of the real product |
   | 11–13 s | **Proof** | a number, a rating, a short quote |
   | 13–15 s | **CTA and end card** | logo, one verb ("Download free"), store badges if an app |

   30 s and 60 s cuts add more product and proof; keep the hook and the end card. What the video
   says, the angle and the proof come from the skill `ad-creative` when it is an ad.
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

- [ ] Frames at 0, 1, 2, 3 s and the end (FilmCraft `file.exportFrame`, EffectCraft
      `comp.saveFrameAs`): hook visible at once, product early, brand in the first 3 s.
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
you would change with better material.

Parts adapted from marketingskills by Corey Haines (MIT; the license is in NOTICE.md next to
this file).
