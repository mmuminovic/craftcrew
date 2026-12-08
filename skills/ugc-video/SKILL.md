---
name: ugc-video
description: For a UGC video, a creator or influencer video, a TikTok-style review, unboxing, try-on, haul, tutorial or talking-head ad - a real creator (brief, shot list, edit in FilmCraft) or a labelled fictional AI presenter; no fake testimonials. A commercial is ai-commercial, product footage promo-video.
---

# UGC video

A UGC video looks like a person made it on a phone, for their own feed: a face in the first
frame, a real room, available light, jump cuts, captions in the creator's style. It wins because it
does not look like an ad, and it loses the moment it looks produced or fake. **Two paths:** a real
creator films it and you brief them and edit it, or a fictional AI presenter delivers a script
(the stills made with `generate_image` when this computer has a generator, skill
`image-generation`; the clips, and the stills without a generator, by the user in their own AI
tool, such as ArtCraft, from the prompts you write into `prompts.md`).

Not this skill: a produced commercial with an actor cast in a brand-told story (skill
`ai-commercial`), a promo cut from product footage (skill `promo-video`).

## Honest people, honest claims

- **Generated people are fictional.** Never a real person's face, likeness or voice (a
  celebrity, a known creator, a customer from a photo) without their verifiable, written consent.
- **An AI presenter is a presenter, never a customer.** It shows and explains; it never claims
  experience. No "I've used this for 3 months", "it fixed my skin", "best purchase this year", no
  star ratings, review counts, results or before/afters it could not have had. Every line is
  literally true from the user's facts; none given means none made. Allowed: "here's how it
  works", "three things it does", what is visibly shown on screen.
- **Label it.** The AI presenter and realistic generated scenes get the AI-content label the
  platform asks for (Meta's AI info, TikTok's AI-generated content setting, YouTube's altered or
  synthetic content disclosure; rules change, check the current policy), and a visible on-screen
  note ("AI presenter") where the platform or the law of the market requires one. Say it in the
  summary.
- **A real creator speaks from real use.** Their testimony is their own experience with the
  product, for as long as they say; you script the structure, never their verdict. Paid work
  carries the ad disclosure the platform and the law require (the platform's paid-partnership
  label, "#ad" or "Paid partnership" said or shown). Cut for length, never to change what they
  meant.

## Choose the path and the mode

| Path | When | You make |
|---|---|---|
| **Real creator** | the brand has a creator, a customer or the founder who will film | the creator brief and shot list, then the edit from their footage |
| **AI presenter** | no one can film, or for fast tests of hooks and scripts | the presenter, stills, clip prompts, then the same edit |

| The video is about | Mode | Tie-breaker |
|---|---|---|
| holding the product and arguing for it | **review** | nothing to open, wear or work through |
| opening the package it came in | **unboxing** | a sealed package is opened on camera |
| wearing it (clothes, shoes, jewelry, bags) | **try-on** | it ends up on the body, even if a bag is opened first |
| using it step by step | **tutorial** | numbered steps, or the ask is how to use it |

Each mode's arc, shot list and AI-presenter limits: [reference.md](reference.md).

## Material first

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **photos of the real product** (label straight on, three-quarter, any part that opens or is
  worn) and, for unboxing, **the real package**; the logo; the brand from `brand.json`;
- the **facts and claims** the brand can stand behind, and the CTA (an offer, a code);
- real creator: **who films** (their handle, their niche, their usual style) and **their raw
  footage** once it arrives;
- one or two **UGC ads the user likes** for tone and pace (described in notes, never copied).

Not there and this message may ask? Ask for the product photos as a `files` question, and as a
`choice` the path (a real creator or an AI presenter) and the mode when the brief leaves them open.
No product photo: no video; never an invented stand-in. No package photo for an unboxing: a plain
unprinted shipping box.

## Plan

Everything goes into `ugc.md`.

1. **Brief.** Product, audience in one line, the one point the viewer keeps, the CTA, platform and
   placement (sizes and safe band from the skill `social-formats`; 9:16 first), length (15–60 s),
   organic post or ad. The two most important messages, not ten.
2. **Path and mode** from the tables above; read the mode's section in [reference.md](reference.md).
3. **Hooks.** At least 5 candidates from the skill `promo-video` (its hook types and scoring);
   UGC hooks are native: the creator's face and a line said in the first second, the hook text on
   screen from frame 1, never a logo or a product on a white background. For an ad keep 2–3 hook
   variants on the same body.
4. **Beats.** The mode's arc as a shot list: number, seconds, what is seen, what is said (or the
   talking point), on-screen text, the product's state, the b-roll that covers it. One primary
   action per shot (2–3 s); the product's change of state (opened, worn, emptied) falls on a cut
   and never goes back. The lengths add up to the cut.
5. **Words.** About 2–2.5 spoken words per second, never more than 3 (a 15 s video holds 30–40
   words). Spoken, not read: contractions, short sentences, one specific detail beats a general
   claim, each point made once. Real creator: talking points and the hook lines word for word,
   the rest in their words. AI presenter: the full script, split per clip at a natural break,
   each segment inside its clip's seconds; no experience claims (above). The hook lines, the
   script and the on-screen text are written and edited with the skill `copywriting`; a real
   creator's own sentences are never rewritten.
6. **Claims check.** Every claim in `ugc.md` with its source (the user's facts, a page, a test);
   anything without one is cut.

## Path A: a real creator

1. **The brief** with the skill `campaign-plan` (its creators file: messages, audience, hook
   ideas, outline, variants) written as a document with the skill `business-documents`. Add from
   this skill: the mode's shot list from [reference.md](reference.md), the hook lines to film 3
   ways, the b-roll list, and these filming notes:
   - vertical 9:16, 1080×1920 or 4K, 30 fps, the phone's main camera at eye level, the lens wiped;
   - facing a window or outdoors in shade; no backlight; a quiet room, a clip-on mic if they have
     one; 10 s of silence in the room for clean-up;
   - each hero product shot held still for 2 s, the label to camera, in their hand;
   - raw clips straight from the phone: no music, filters, captions or edits from the app;
   - the disclosure the platform and law require, and the usage rights (organic, ads, how long,
     a partnership-ad code) agreed in writing before filming.
2. **Receive and log** the footage into the session's folder: a selects table in `ugc.md` (file,
   in and out, what it shows, usable or not, best hook take).
3. Then the native edit below.

## Path B: an AI presenter

1. **Cast** one fictional adult to the audience (someone the viewer recognizes as themselves):
   face, hair, build, age, plain wardrobe with no text or logos, one real-looking room. The prompt
   opens with "a fictional, non-identifiable person, not resembling any real individual"; a phone
   front-camera selfie at arm's length, available light, sensor grain, real skin, hands empty. The
   picture is generated (`generate_image`, or by the user from the prompt you hand over); **one
   reference image**, approved by the user, is passed to every later still and clip.
2. **Product lock and labels** exactly as in the skill `ai-commercial` (Plan step 4, Build
   step 2): one product description pasted unchanged into every prompt, the real photo as the
   reference, the label's words never in a prompt, every readable label composited from the real
   packshot in PhotoCraft or tracked on in EffectCraft.
3. **Stills, then clips.** A board with the skill `storyboard`, one still per shot (the look: a
   phone video in a real room, handheld, no studio light), corrected and approved before any clip;
   then motion prompts with the skill `video-prompts`, image to video from each still, 2–3 takes
   per shot, one model; log everything in `prompts.md`.
4. **Speech.** Spoken on camera only when the user's video tool renders lip-synced speech; the
   lines go into the clip prompt, each inside its clip's seconds. Otherwise, and only when the user
   asked for a voice-over, the lines are recorded with `narrate` (skill `voice-over`) and the
   presenter does not mouth words in those shots. Never a voice cloned from a real person.

## The native edit (both paths)

Check every command with `app_commands` for the installed version first. In FilmCraft:

- `file.newProject`, `file.newSequence` per format (`width`, `height`, `fps` of the footage),
  `file.import` with `paths`, `timeline.place` the talking-head take on V1.
- Tighten speech: `transcript.generate` on the take (without a speech model in FilmCraft: the
  tool `transcribe` with the take's `path`, then `transcript.set` with `item` and `transcript`,
  the path of the `.words.json` it wrote), then `transcript.removeFillers` and
  `transcript.removePauses` (keep about 0.1–0.2 s): jump cuts that keep the pace up. Read the cut
  through: every cut lands between words, and none changes what was meant. A recording with
  several takes of each line: choose the takes with the skill `talking-head-edit` first.
- **Hook on frame 1:** the face mid-line, the hook text on screen (`graphics.newText`, the
  creator-style font from the skill `typography`, inside the safe band). A punch-in (scale 110–
  120 % keyframed with `effects.setKeyframe`) on the key word every few cuts, so a single take
  feels cut.
- **B-roll** on a track above (`timeline.place` with `track: "new"`): product close-ups, the
  result, the package, under the voice; a cutaway every 3–5 s covers jump cuts and re-hooks.
- **Captions** for every spoken word: `transcript.createCaptions` (1–2 lines, short phrases), then
  `captions.setStyle` (font, size, `outline`, `anchor: "bottom"`, `margin` clear of the platform's
  buttons); the same style in every format (skill `promo-video`, step 8; page sizes and
  placement per format: skill `captions`).
- **Look and sound:** match the shots to each other (`lumetri.applyMatch`) but keep it phone-real,
  no cinematic grade; the voice normalized (`clip.audioGain`), music low or none, ducked under the
  voice (`essentialSound.generateDucking`; music from the skill `music-for-video` or the user).
- **Ending:** organic, the final spoken sentence closes it, with no outro. The ad version adds 1.5–2 s:
  the CTA said or shown, the product, the logo small (the end card follows `graphic-design`).
- **Hook variants:** a sequence per hook, each its own first 2–3 s into the same body.
- **Each format framed for itself:** 9:16 first; a 4:5 or 1:1 sequence is reframed shot by shot
  (position and scale, the face and the product whole), the captions and text moved into its safe
  band; never stretched.
- **Export:** `file.exportMedia` with `path`, `format: "h264"`, `burnCaptions: true`,
  `loudnessLufs: -14` (CraftCrew follows the export: the answer comes when the file is
  complete); frames with `file.exportFrame`; the project with `file.saveAs`.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | `ugc.md`: brief, path, mode, 5+ hooks scored, the beats with seconds, the script or talking points, the claims with sources; for a real creator the creator brief; no work in the apps | the hooks, the shot list and every line word for word | the user approved it; each cut's seconds add up; every claim has a source |
| `footage` | real creator: their raw clips logged in the selects table; AI presenter: the approved reference, corrected stills, the chosen clip takes and `prompts.md` | the selects table or a contact sheet of the stills and the chosen takes | every beat has usable footage; the product matches its photo; one presenter throughout |
| `rough-cut` | the main cut (one hook, 9:16) at half resolution (`scale: 0.5` on the export) with draft captions and a rough sound bed, and frames at 0, 1, 2 and 3 s | the half-resolution MP4 and the four frames | the hook reads on frame 1; the length is exact; it looks native, not produced |
| `fixes` | the review's notes fixed, the hook variants and the ad ending built, the music for the locked cut | a new half-resolution render of what changed | nothing from the review is open; the cut is locked |
| `finals` | every hook variant and format at full size with burned-in captions, poster frames, the project saved, the disclosure and AI-label notes | the poster frames and one frame per format | the whole checklist passes; names as in Deliver |

## Check before you deliver

- [ ] Frame 1 is a face mid-line with the hook text on it; never a logo, a black frame or a
      product on white.
- [ ] It looks like a person made it: a real room, available light, handheld, native captions;
      no TV polish.
- [ ] The mode's arc holds (reference): one reveal, the product never re-sealed or taken off
      again, the ending on the last line (organic) or a short CTA (ad).
- [ ] Every jump cut lands between words and keeps the meaning; a cutaway at least every 5 s.
- [ ] Captions on every spoken word, matching it, the same style in every format, clear of the
      platform's buttons.
- [ ] The product is the real one in every shot; no generated letters; one presenter throughout.
- [ ] No testimonial, rating, result or before/after from an AI presenter; every claim literally
      true and sourced; a real creator's verdict is their own.
- [ ] The AI-content label and the paid-partnership disclosure the platform requires are noted
      for the upload (and on screen where required).
- [ ] Exact length per cut; MP4 H.264, AAC, the voice clear and about −14 LUFS overall.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.
- For a deeper look use the skill `creative-review` on the export.

## Deliver

- `<campaign>_ugc-<mode>_<length>s_<w>x<h>.mp4`, e.g. `serum_ugc-review_20s_1080x1920.mp4`; hook
  variants `…_20s_hookA_1080x1920.mp4`; the ad ending `…_ad_…`; new versions `-v2`, never over an
  older file.
- A poster frame per cut as PNG with the same name; the creator brief as `.docx` and `.pdf` when
  there is one; `ugc.md`, `prompts.md` and the FilmCraft project in the session's folder.

## At the end

A table: cut, hook (type and line), mode, length, size, file, poster. Then the path (a real
creator, named, or an AI presenter), which shots are generated, and for each platform the labels
the upload needs (AI content, paid partnership). The claims used with their sources, the hook
candidates with their scores, what came from the user and what from the web (from `SOURCES.md`),
and what would make the next version better (a real creator's take, more product angles). Then
3–5 sentences on why this hook and this arc fit the audience.

Parts adapted from superCMO-skills by SupercmoHQ (Apache 2.0; the license is in NOTICE.md next to this file).
