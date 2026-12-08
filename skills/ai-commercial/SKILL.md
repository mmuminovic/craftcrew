---
name: ai-commercial
description: For an AI commercial, product ad, TV-style spot or brand film from generated stills and clips - a look bible, one presenter reference, the real product composited in PhotoCraft or EffectCraft, the edit in FilmCraft, 6-60 s cuts. A creator's take is ugc-video; real footage is promo-video.
---

# AI commercial

A commercial made from generated stills and clips, finished in FilmCraft. **The stills you make
yourself with `generate_image` when this computer has a generator (skill `image-generation`: the
call, the limit per message, and what to do when there is none). The clips CraftCrew never makes:
you write their prompts into `prompts.md` and hand them over in `handoff.md`, the user runs them
in their own AI video tool (such as ArtCraft) and puts the takes in `assets/takes/` in the
session's folder, and you judge the takes and do everything else in the apps.** Without a
generator the stills go the same way as the clips.

Generated footage gives itself away in four places: the product changes from shot to shot, the
label comes out as warped letters, the person is a slightly different person in every shot, and
each shot has its own light and color. Every rule below holds one of these four still. The
craft itself (angles, registers, shot types, light, the packshot, pacing per length) is in
[reference.md](reference.md); read it before the concept.

Not this skill: a creator's own take on the product (skill `ugc-video`), a promo cut from real
footage or a screen recording (skill `promo-video`), a static ad (skill `ad-creative`).

## Honest people, honest claims

- **Generated people are fictional.** Never a real person's face, likeness or voice (a
  celebrity, a customer, an employee, "someone who looks like…") without their verifiable,
  written consent; a real presenter means their own photos and their signed release.
- **An actor plays a role, never a customer.** No testimonial from a generated person ("I've used
  this for 3 months", "my skin cleared up"), no invented ratings, reviews, numbers or results, no
  before/after the product did not really produce. Every claim is literally true and comes from
  the user's facts; none given means none made.
- **Label it.** Generated people and realistic generated scenes get the AI-content label the
  platform asks for (Meta's AI info, TikTok's AI-generated content setting, YouTube's altered or
  synthetic content disclosure; rules change, check the current policy), and a visible on-screen
  note where the platform or the law of the market requires one. Say in the summary which shots
  are generated and which labels the upload needs.

## Material first

The product is the one thing that cannot be invented. What makes the commercial far better (shared
rules: skill `craftcrew-basics` › Material, references and quick questions):

- **photos of the real product**, sharp and large: the front with the label straight on, a
  three-quarter view, the back or the side if the ad shows it, a detail of the material;
- a **packshot** on a plain background (or one made from those photos with the skill
  `product-photo`) and the **logo file**; the brand from `brand.json` (skill `brand-kit`);
- the **facts**: what it does, sizes, verified claims, the CTA;
- a **commercial the user likes** as a reference for look and pace (described in your notes,
  never copied);
- for a presenter: who the buyer is, and the user's own photos with consent if a real person is
  to appear.

Not in the material folders and this message may ask (see your instructions)? Put the product
photos first as a `files` question ("With photos of the real bottle every shot shows your
product, not a lookalike"). Ask as a `choice` when the direction splits: no one on screen or a
presenter, with or without a voice-over, which length. **No product photo, no commercial:** never
generate an invented stand-in and never use stock for it; stock (`fetch_file`, with source and
license) is only for settings and textures.

## Plan

Everything goes into `commercial.md` before a single prompt is written.

1. **Brief.** Product, audience, the one thing to remember, the CTA, lengths (6, 15, 30, 60 s),
   platforms and sizes (skill `social-formats`), a person on screen or not, a voice-over or not
   (only when the user asked for one). The idea in one sentence with one moment people would
   retell; without one, get it from the skill `ad-creative`. Every line of the spot (spoken,
   a super, the end card) is written and edited with the skill `copywriting`.
2. **Angle and register.** One lead angle and one register ([reference.md](reference.md) › Angles,
   Registers); they decide the setting, the light, the pace and whether anyone is on screen.
3. **The look bible**, a short block in `commercial.md` that every still prompt carries word for
   word: the one setting (surfaces, objects, time of day), the palette (2–3 colors drawn from the
   product and the brand), the light (key direction, quality, color temperature, fill and rim; never
   one flat source), framing and lens described in words (no camera brands), the grade and texture
   (contrast, saturation, fine grain), the pace, and what never appears (other brands, readable
   text, mirror-flat reflections).
4. **The product lock**, written once and pasted unchanged into every prompt (rephrased, it reads
   as another product): material and finish surface by surface; the real size in centimeters and
   how it sits in a hand; 2–5 visual anchors you can see in the photos (exact colors, the cap's
   shape, a seam, an edge); how it opens or moves; what may be done with each part. **Never write
   the label's words into a prompt**: written-out text is redrawn and comes back warped. Only the
   sides the photos show are ever on screen.
5. **The presenter** (only when someone is on screen): an adult cast to the angle (someone the
   buyer wants to be, or recognizes as themselves), face, hair, build, age, demeanor and wardrobe
   decided now; plain garments with no text or logos, the palette tied to the product's. The prompt
   opens with "a fictional, non-identifiable person, not resembling any real individual". **One
   reference image**, approved by the user, is reused as the reference for every shot that shows
   them; "the same person" in words returns a different person every time.
6. **The shot list.** One row per shot, per cut: number, seconds, shot type
   ([reference.md](reference.md) › Shots), the one action, the one camera move, the product's
   state (closed, open, in hand), whether the label must read (then it is composited, Build step
   2–3), the line said and its word count, and the source: a generated still and clip, the real
   packshot with a camera move, or a composite. Shots run 2–3 s; the scale changes on every cut; one signature shot in the middle; the packshot last. Clip lengths stay inside what
   the user's video tool makes (ask, or keep every shot 2–5 s). The lengths add up to the cut:
   check the sum. Pacing per length: [reference.md](reference.md) › Pacing.
7. **Dialogue fitted to the clip.** About 2–2.5 spoken words per second, never more than 3: a 4 s
   shot holds 8–10 words. A line that runs over is rewritten shorter; the delivery is not
   rushed and the shot is not lengthened to make room. The first line lands in the first second. Words are a voice-over over
   the picture; a generated presenter speaking on camera only when the user's tool renders lip
   sync and the user wants it. Write for the ear (skill `voice-over`), only the user's claims.
8. **The storyboard**: one panel per shot from the shot list, with the skill `storyboard`. The
   user approves the concept, the look bible, the presenter's description and the board before any
   prompt goes out: everything after this costs generations.

## Build

Check every command and its parameters with `app_commands` for the installed version first.

**The hand-off.** Each time the user has something to generate (the clips; the stills too when
`generate_image` has no generator), write
`handoff.md` in the session's `work/` folder anew, in the shape the skill `video-prompts` › The
hand-off gives: a section per still or clip whose heading starts with the file's name
(`## still01 — …` for the stills, later `## clip01 — …` for the clips, numbered as the shots), a
line with the settings and the reference images, and the whole prompt in a fenced block marked
`prompt`. Say at its top that the results go in **`assets/takes/`**, named as their section
(`still01.png`, `still01_takeB.png`, `clip01.mp4`). CraftCrew shows the user each prompt, counts
what comes back and offers them to continue; stop there and wait for the takes.

1. **Stills first.** In `prompts.md`, one still prompt per shot: the look bible, the product lock,
   the presenter reference (by file name), the framing, the action frozen at its start, the
   format's aspect ratio. The real product photo goes in as the reference image of every prompt;
   no text, logo or tagline in any prompt. With `generate_image`: the photo and the presenter
   reference as `references`, 2 takes of a shot that carries the film and 1 of the others, inside
   the limit per message (skill `image-generation` › How many); by hand-off, the user generates
   2–4 takes per shot. Judge each one
   zoomed in (`app_screenshot` of it open in PhotoCraft): the product's shape, proportions, colors
   and anchors against the photo; the presenter against the reference; hands, eyes, teeth; the
   light and palette against the bible. Keep the best take, note why, ask for a new one for a shot
   that fails. Show the chosen stills as one contact sheet (PhotoCraft, filter `"contact sheet"`).
2. **The label comes from the packshot, never from the model.** On every still where the label or
   logo shows, in PhotoCraft: `app.open` the still, bring in the real packshot (`app.open` it too,
   then `layer.copyToDocument` into the still's document and close the packshot's; skill
   `craftcrew-basics` › Placing an image into PhotoCraft), cut it out (`select.subject` or
   `layer.removeBackground`), fit it to the generated product
   (`edit.transform`, `edit.perspectiveWarp`, `edit.transform.warp` for a curved label), match its
   light with adjustment layers (curves, color balance), add the contact shadow, clean generated
   letters left around it (`paint.spotHealing`, `edit.contentAwareFill`), then `app.save` the
   `.psd` and export the PNG. That corrected still is the start frame of the clip.
3. **Clips from the approved stills.** Motion prompts with the skill `video-prompts`: image to
   video from the corrected still, the prompt describing only the movement (one action, one
   camera move, the pace, what stays still) and the sound if the tool makes it. 2–3 takes per
   shot, one model for the whole commercial; choose for the motion and the acting, then reject any
   take where the product bends, melts, changes size or its label warps. Log tool, model,
   settings, prompt and the chosen take per shot in `prompts.md`. A label that must stay readable
   while it moves goes back on in EffectCraft: `file.import` the clip and the packshot,
   `layer.addItem`, `track.motion`, `track.setType` with `kind: "perspective"`, `track.analyze`,
   `track.setTarget` on the packshot layer, `track.apply`, and `objectMatte.apply` where a hand
   passes over it; render and check every frame of the move. When that does not hold, reframe
   the shot so the label is not readable and give the label moment to the packshot.
4. **The packshot is real.** The closing shot and any shot where the brand must read are the
   real packshot with a camera move in EffectCraft (a push-in, parallax from cut-out layers, a
   light sweep), never generated: `comp.new` per format, `file.import` with `addToComp`, position
   and scale keyframes, `renderQueue.add` and `renderQueue.render`.
5. **The edit in FilmCraft.** `file.newProject`, `file.newSequence` per format (`width`,
   `height`, `fps`), `file.import` with `paths`, `timeline.place` in shot order, `timeline.razor`
   to trim on the action. One look for every clip: grade the hero shot, then match the rest to
   it (`lumetri.applyMatch`) and apply the look (`lumetri.setLook`). Speed ramps with
   `clip.speedDuration`. Hard cuts; the edit grammar of the skill `promo-video`. Supers and the
   end card: the logo with `graphics.newFromFile`, text with `graphics.newText` in the brand's
   fonts (skill `typography`), or the EffectCraft render; text only at the open and the end card,
   inside the safe band (skill `social-formats`).
6. **Voice-over** (only when the user asked for one): the lines with `narrate`, placed with the
   skill `voice-over` before the music; the narrator's voice is never a clone of a real person.
   Captions from its `.srt` (`captions.import`, `captions.setStyle`).
7. **Music and sound** once the cut is locked: skill `music-for-video`, one bounce per cut at its
   exact length, the peak on the packshot; sound effects tied to their action (a cap on stone, a
   pour); the music ducked under the voice (`essentialSound.generateDucking`).
8. **Export**: `file.exportMedia` with `path`, `format: "h264"`, `burnCaptions: true` when there
   are captions, `loudnessLufs: -14` (CraftCrew follows the export: the answer comes when the
   file is complete); frames with `file.exportFrame`; the project saved with `file.saveAs`.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `concept` | `commercial.md`: brief, angle, register, look bible, product lock, presenter description, shot list per cut with seconds and lines, the storyboard; no work in the apps | the concept, the board and every line word for word | the user approved it; each cut's seconds add up; the real product photos are in hand |
| `stills` | the presenter reference, then one corrected key still per shot (label composited from the packshot), `prompts.md` with every prompt and chosen take | one contact sheet of every still, the presenter reference beside it | the product matches the photo and the presenter the reference in every still; no generated letters |
| `clips` | the chosen take per shot, label tracks fixed in EffectCraft, the packshot animation | the chosen takes played in shot order, and the takes that were rejected and why | every shot has a take with no warp or melt; the same look in all |
| `voice` | the voice-over clips and `vo-script.md` (skill `voice-over`), only when the user asked for one | the clips' lengths against the shot list, one line listened to | every line inside its shot |
| `preview` | the main cut assembled and graded in FilmCraft, rendered at half resolution (`scale: 0.5` on the export) with a rough sound bed, and a frame per shot | the half-resolution MP4 and the frames side by side | the length is exact; the checklist passes on the frames |
| `finals` | every cut and format at full size with music, captions where there is speech, poster frames, the projects saved, the AI-label notes | the poster frames and one frame per format | the whole checklist passes; names as in Deliver |

## Check before you deliver

- [ ] The product is the real one in every shot: shape, proportions, colors, anchors, true size;
      only the sides the photos show; nothing the product cannot do.
- [ ] No generated letters anywhere: every readable label and logo is the real packshot,
      checked zoomed in on the stills and frame by frame where it moves.
- [ ] One presenter: the same face, hair and wardrobe in every shot as the approved reference.
- [ ] One look: palette, light direction and grade the same from the first shot to the packshot.
- [ ] No warp, melt, extra fingers, floating objects or mirror reflections; no frozen frame.
- [ ] The scale changes on every cut; each shot has a single action and a single camera move.
- [ ] Every line fits its shot (3 words per second at most); the hook in the first second.
- [ ] Every claim is literally true and from the user's facts; no testimonial, rating or result
      from a generated person; the people are fictional or have given written consent.
- [ ] The packshot is last, real, moving, at most 2 s before the end card; logo and CTA verb on
      the end card for at least 2 s.
- [ ] Music ends on the end card; the voice clearly above it; the commercial still works muted.
- [ ] Each format framed for itself, nothing stretched; exact length; MP4 H.264, AAC audio.
- [ ] The AI-content labels the platforms need are listed for the upload.
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.
- For a deeper look use the skill `creative-review` on the export.

## Deliver

- `<campaign>_commercial_<length>s_<w>x<h>.mp4`, e.g. `serum_commercial_15s_1080x1920.mp4`; new
  versions `-v2`, never over an older file.
- A poster frame per cut as PNG with the same name; the corrected stills as
  `<campaign>_shot<nn>.png` with their `.psd`; the presenter reference as
  `<campaign>_presenter.png`.
- `commercial.md`, `prompts.md`, `handoff.md` and the FilmCraft and EffectCraft projects in the
  session's folder so the next message can change them; the user's takes stay in `assets/takes/`,
  untouched.

## At the end

A table: cut, length, size, file, poster, the voice-over (yes or no). Then which shots are
generated, which are the real packshot and where the label was composited; the tool and model
used; whether the presenter is generated or a real person with consent; and the AI-content label
each platform needs on upload. Then what came from the user and what from the web (from
`SOURCES.md`), what material would make the next version better (more product angles, a real
location), and 3–5 sentences for the client on why this angle, look and last shot serve the goal.

Parts adapted from superCMO-skills by SupercmoHQ (Apache 2.0; the license is in NOTICE.md next to this file).
