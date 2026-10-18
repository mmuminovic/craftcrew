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

   30 s and 60 s cuts add more product and proof; keep the hook and the end card.
3. **Text on screen:** at most ~7 words at a time, each line on screen at least ~1.5 s, inside the
   safe zones, in the brand fonts.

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
  - export: `file.exportMedia` with `path`, `format` (`h264`), `range` and `wait: true`.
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

A table: cut, length, size, file, poster; and what you would change with better material.
