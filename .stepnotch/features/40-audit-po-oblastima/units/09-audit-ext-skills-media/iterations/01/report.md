---
schema_version: 1
iteration: 1
intent: initial
summary: 158 media skills in ~/.claude/skills reviewed; 33 feed 12 new built-in skills (A), 18 need a local-programs lane (B), 45 are knowledge for existing skills (C), 62 are not needed (D)
created_at: 2026-12-07T23:55:00Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - Decide whether CraftCrew gets a local-programs lane (HyperFrames, ffmpeg, whisper); 18 B skills and the code-rendered half of the goal wait on it
  - Check in the installed apps what the new skills assume (alpha video export and audio-reactive effects in EffectCraft, Ken Burns and speed ramps in FilmCraft)
  - Find the source repos of the unlicensed packs (motion pack 0.1.0, yt pack, reel kit) before any text is copied from them
---

# Audit: Claude skills for video, animation, image and sound

Scope: every skill in `~/.claude/skills` about producing media. 158 of the 254 entries fall in this part
(157 with a `SKILL.md`, plus `synced`, the account-synced folder whose media skills are the user's own).
`ffmpeg-skill` and `ffmpeg-usage` are another unit's. For each skill I opened `SKILL.md` and listed its folder;
nothing was installed and no script was run. Working files (inventory, table data) are in
`/private/tmp/claude-501/s/181451958278/scratchpad/ext-skills-media/`.

## Summary

- The 158 skills are of two kinds. 26 are pure knowledge (timing and easing numbers, cut types, delivery
  specs, YouTube packaging) and about 20 more carry such knowledge inside a tool workflow. The rest are
  instructions for code: 61 need Node, 52 a headless Chrome, 44 ffmpeg, 35 Python, 26 Remotion, 13 HyperFrames;
  54 are code for web pages only, 37 of all are three.js API references.
- CraftCrew's skills may not name a program (`skills/README.md:15`), so today only the first kind can be added.
  That kind is enough for 12 new built-in skills, fed by 33 installed skills (grade A).
- The biggest holes they fill are not ads, which the 36 built-ins and 218 templates already cover well. They are
  editing a recording, captions, cutting shorts from a long video, YouTube packaging, product demos, explainers,
  lower thirds, logo stings and one shared motion language.
- 18 skills are useful only as they are (grade B): they render video from code with Node, Chrome and ffmpeg.
  They need a decision on a local-programs lane; HyperFrames (Apache-2.0) is the best candidate for it, Remotion
  is not (its own license asks companies above 3 people to pay).
- 15 skills cannot be used as written because they need a cloud key or a paid cloud service (fal, Atlas Cloud,
  Gemini, ElevenLabs, HeyGen Pro, Figma token). Nine HyperFrames skills also tell the agent to send usage
  telemetry.
- Licensing limits what may be copied: 106 of the 158 have no license I could find. Six sources with a clear license
  hold most of the value: `cinetic` (MIT), `motionmaxxing` (Apache-2.0), `ghost-editor` (MIT), `shorts` (MIT),
  `video-shotcraft` (Apache-2.0) and the HyperFrames references (Apache-2.0 upstream).
- Nine of the installed skills (superCMO's, `broll-overlay`) are already adapted into built-ins and credited in
  `skills/NOTICE.md`; there is little left to take from them.
- Grades: A 33, B 18, C 45, D 62. Priority 1: 27 skills, priority 2: 28, priority 3: 103.

## What works well

- The built-in set already holds the ad side of the goal: `promo-video`, `spec-ad`, `ai-commercial`,
  `ugc-video`, `broll-cutaways`, `storyboard`, `video-prompts`, `voice-over`, `music-for-video`. The speech
  budgets (2.5 words a second), safe zones and loudness targets the external skills teach are already there
  (`skills/voice-over/SKILL.md:18`, `skills/social-formats/reference.md:52-53`).
- The adaptation pattern is proven and should be kept: knowledge rewritten for the apps, the source and license
  in `skills/NOTICE.md`, no program named. `spec-ad` (from marketing-videos) and `broll-cutaways` (from
  `broll-overlay`) show it works for video.
- `COMPANIONS` in `crates/core/src/skills.rs:281` is the right mechanism for a shared motion skill: every
  visual skill brings `typography` the same way.
- Phases with a cheap preview before expensive finals match what the best external skills do (stills, then a
  draft, then the final render).
- FilmCraft already has the commands the editing skills need: `transcript.generate`, `transcript.removePauses`,
  `transcript.removeFillers`, `transcript.createCaptions`, `captions.setStyle`, `lumetri.applyMatch`,
  `essentialSound.generateDucking` (used in `skills/ugc-video`, `skills/broll-cutaways`, `skills/promo-video`).

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| XSM-01 | high | gap | `skills/` (36 folders); `grep -l -i 'J-cut' skills/*/*.md` returns nothing | No built-in skill teaches general video editing: cut types, rhythm, retiming, grade order. Every video skill is an ad format. | New skill `video-editing` (task 2) | M |
| XSM-02 | high | gap | `grep -l -i -E 'lower third\|chapters\|Ken Burns' skills/*/*.md` returns nothing; `retake\|dead air\|removePauses` only in `ugc-video/SKILL.md` and `voice-over/directing.md` | No coverage of captions as a job, lower thirds, YouTube chapters and packaging, shorts from a long video, photo slideshows, or editing a raw talking-head recording | New skills `talking-head-edit`, `captions`, `shorts-cutdowns`, `youtube-package`, `lower-thirds` (tasks 3-6, 9, 11) | L |
| XSM-03 | high | gap | `crates/core/src/skills.rs:281` (`COMPANIONS` brings only `typography`, `storyboard`, `video-prompts`) | Motion craft (easing by role, durations, stagger, holds, transitions with a cause, the "looks generated" list) is scattered in `promo-video` and `spec-ad`; other video skills get none of it | New companion skill `motion-direction` (task 1) | M |
| XSM-04 | high | debt | `skills/README.md:15` ("No scripts and no other programs"); table below: 61 skills need Node, 52 a headless Chrome, 44 ffmpeg | 18 grade-B skills and the whole code-rendered-video approach cannot be used; the rule is only in the README (the test at `skills.rs:827-831` checks `app_` tool names, not program names) | Decide on a local-programs lane with a dependency check; if yes, start with HyperFrames (task 14) | L |
| XSM-05 | medium | bug | `crates/core/src/skills.rs:367-368` returns "the description must be on one line" | A user skill whose frontmatter uses a folded description (`description: >`) is left out. 40 of the 158 reviewed skills are written that way (all `yt-*`, `shorts`, `vox-director`, `music-mix`, 24 three.js) | Fold the continuation lines into one line instead of refusing | S |
| XSM-06 | medium | ux | `comm -12 <(ls ~/.claude/skills) <(ls skills)` prints `ad-creative promo-video`; `skills/README.md` last paragraph | There is no way to bring a skill from `~/.claude/skills` into CraftCrew except copying by hand, and a copy named `ad-creative` or `promo-video` silently replaces the built-in | Import command or screen that checks the frontmatter, the license, named programs and keys, and warns on a name clash (task 15) | M |
| XSM-07 | medium | security | `~/.claude/skills/hyperframes/SKILL.md:8` and 8 more (`grep -l 'hyperframes events --skill' */SKILL.md` lists 9) | These skills tell the agent to run a usage beacon and to ask the user to sign in to HeyGen; imported as they are, CraftCrew's agents would send telemetry | Never import them verbatim; an adapted lane sets telemetry off and drops the sign-in, cloud and credit parts | S |
| XSM-08 | medium | security | `grep -l` per key: `FAL_KEY` talking-head; `ATLASCLOUD_API_KEY` vox-director; `GEMINI_API_KEY` ghost-editor, remotion-ads; `FIGMA_TOKEN` figma; `ELEVENLABS_API_KEY` in 16 skills of this part | 15 skills require a cloud key or paid cloud generation and 14 more offer one as an option; a skill "never names a speech service, a program or a key" (`skills/README.md`) | Exclude them (grade D) or take only the knowledge; the importer of XSM-06 flags key names | S |
| XSM-09 | medium | docs | A license file or frontmatter field is present in 43 of 157 folders (script over file names and frontmatter); `~/.claude/skills/anything2explainer/LICENSE:5-7` | With README statements and known upstreams counted, 106 of 158 still have no license (motion pack 53, three.js single-file 12, yt 11, reel kit 11, HyperFrames folders 9, others 10); `anything2explainer` is noncommercial-only. Their text and code may not be copied into the repo | From unlicensed sources take ideas and numbers only, rewritten; copy or adapt closely only from the MIT and Apache-2.0 sources and add them to `skills/NOTICE.md` | S |
| XSM-10 | medium | gap | `ls templates/*/ \| grep -c '\.md'` prints 218; none mentions chapters, lower thirds, audiogram, text-message, chart or explainer as a format (`grep -rl` over `templates/`) | All 218 templates are ads and campaign material; none for editing, YouTube, explainers, demos, data videos or overlays | New template categories once the skills exist (task 13) | M |
| XSM-11 | low | gap | `skills/music-for-video/SKILL.md:19-21` (download a CC0 sound with `fetch_file`), `:45-47` (synth hits); `find ~/.claude/skills/sound-effects/sfx -name '*.ogg' \| wc -l` prints 109 | Real sound effects depend on a download per task: there is no cue-to-sound map, no licence table (which free libraries may be shipped or used) and no offline kit. `BUILTIN` embeds text only (`include_str!`, `skills.rs:39-45`), so audio cannot ship in a skill today | Add the cue map and timing rules to `music-for-video`; ship a small CC0 kit through a new asset mechanism or a manifest for `fetch_file` (task 10) | M |
| XSM-12 | low | bug | `ls -d ~/.claude/kit` prints "No such file or directory"; `~/.claude/skills/graph/build.py:9-10` resolves the kit to `~/.claude/kit` | 10 installed reel skills and the alias `zach-3d-films` (`breakdown`, `dan-koe`, `graph`, `kurzgesagt`, `low-poly`, `map-route`, `minecraft`, `minimalistic-graphics`, `stick-figure`, `zach-d-films`) need a shared `kit` folder that was not installed, so they cannot run | Outside the repo: reinstall the whole source repo or remove them. For CraftCrew: do not count on them | S |
| XSM-13 | low | debt | Version probes on this machine: node 24.21.0, ffmpeg 9.1, whisper.cpp 1.9.6, yt-dlp, ImageMagick and Google Chrome present; `manim`, `latex`, `bun`, `uv` missing; Python 3.15 has none of numpy, PIL, cv2, librosa, torch, faster_whisper | Every Python-based skill (35) would need a virtual environment and downloads; the Node, Chrome and ffmpeg route needs nothing new here | A local-programs lane should prefer Node + Chrome + ffmpeg and treat Python as opt-in | S |
| XSM-14 | low | docs | `grep -l -i 'AI Creative Studio' ~/.claude/skills/*/SKILL.md` lists 15 (14 in this part) | These installed copies were patched locally (they point at the user's own Remotion project and the Higgsfield connector), so they are not the upstream text | When adapting, read the upstream repo's version; credit the upstream license | S |

## Per-skill table

Legend. **Needs locally**: what must be on the computer to use the skill as written (`chrome` = a headless Chrome or
Chromium through Playwright, Puppeteer or Remotion; `browser` = code for a web page, no render step; `kit` = the
missing shared folder of XSM-12; `-` = knowledge only). **License · source**: `none` = no license file or field in
the folder; MP = the 51-skill motion pack with `version: 0.1.0` and empty READMEs, source unknown.
**Grade**: A = feeds a new built-in skill (named in the next column), B = useful as it is if local programs are
allowed, C = knowledge for an existing built-in skill, D = not needed. **P** = priority 1 to 3. "shared" marks a
skill that also belongs to the marketing unit.

| Skill | What it does | Needs locally | API or cloud | License · source | Overlap with built-ins | Grade | Target in CraftCrew | P |
|---|---|---|---|---|---|---|---|---|
| `60fps-animation` | Fixes janky CSS animation (transform/opacity only, FLIP, layout thrash) | browser | no | none · MP | none | D | - | 3 |
| `accessible-animation` | Tiered reduced-motion patterns for web CSS/JS, WCAG 2.3.3 | browser | no | none · MP | none | D | - | 3 |
| `ad-creative-video` | Video ad anatomy, hook taxonomy, 1 template x CSV = N variants, multi-aspect export | node,remotion,chrome | no | none · MP | ad-variants, promo-video | C | ad-variants + promo-video (video variants from a CSV) | 2 |
| `ad-studio` | The user's own brief-to-finished-ads pipeline over their Remotion studio project, with gates and four critics | node,remotion,chrome,ffmpeg,python | optional: Higgsfield, ElevenLabs | none · the user's own | spec-ad, storyboard, creative-review, phases | C | spec-ad + creative-review (production lanes, sync check) | 2 |
| `adapting-formats` | Recomposes an image ad for other ratios with a plan shown first (shared) | - | yes as written: image generation | Apache-2.0 · superCMO | social-formats, ad-variants | C | social-formats (recompose plan per shape) | 3 |
| `after-effects` | After Effects expressions, alpha/codec export recipes, performance triage, project hygiene, .jsx scripts | after-effects | no | none · MP | delivery-handoff (partly) | C | delivery-handoff (alpha and codec recipes), lower-thirds | 3 |
| `animated-infographic` | Sequenced infographic video: static frame first, reveal order, icon pops, counters, connectors | node,remotion,chrome | no | none · MP | data-report (static only) | A | data-video (new) | 2 |
| `animation-principles` | Tool-agnostic timing, easing, stagger, anticipation and beat-sync numbers; diagnosis of stiff or floaty motion | - | no | none · MP | promo-video and spec-ad (scattered numbers) | A | motion-direction (new) | 1 |
| `anything2explainer` | Topic to 3-5 min narrated motion-graphics explainer (Remotion template, TTS, storyboard, multi-agent build) | node,remotion,chrome,python,ffmpeg,tts-local | edge-tts is a cloud voice (no key) | custom: noncommercial free, commercial use needs the author's permission · Vincentwei1021/anything2explainer | voice-over, storyboard | B | - (no text or code may be copied) | 3 |
| `ascii-animation` | ASCII art animation for web and terminal | browser,node | no | none · MP | none | D | - | 3 |
| `audiogram` | Podcast or voice clip to waveform video with captions and cover art | node,remotion,chrome | no | none · MP | none | C | template "podcast clip" + captions (new) | 3 |
| `bang-motion` | Cinematic motion graphics in HTML+CSS+GSAP with a mechanical "is this a slide deck" test, style from the theme | browser | no | MIT · bangtutorial/bang-motion | promo-video ("not a slideshow") | A | motion-direction (new; the slide-deck test) | 2 |
| `beat-sync-editing` | Cuts on the BPM grid, cut types (match, J, L), speed ramps, pacing arc, edit-timing plan | - | no | none · MP | promo-video, spec-ad (beat grid only) | A | video-editing (new) | 1 |
| `brand-motion-guidelines` | Fill-in brand motion system: duration and easing tokens, entrance/exit rules, logo rules | - | no | none · MP | brand-kit (no motion block) | C | brand-kit (a `motion` block in brand.json) | 2 |
| `breakdown` | 3D exploded-view reel of a layered device with leader lines and labels, from a JSON spec | kit,node,three,hyperframes,chrome,ffmpeg,python | no | none · reel kit, source unknown | product-3d, template 01/08 | B | - | 3 |
| `broll-overlay` | Silent cutaways over a finished base video from an EDL; base audio and length unchanged | python,ffmpeg,whisper | no (NovoAds API removed locally) | MIT upstream (novoads/agent-skills, per skills/NOTICE.md) | broll-cutaways (already adapted from it) | C | broll-cutaways (done) | 3 |
| `caption-animation` | Word-timed captions: page size, active-word highlight, 9:16 placement, burn-in vs SRT | node,remotion,chrome,whisper | no | none · MP | typography (caption fonts), promo-video | A | captions (new) | 1 |
| `chart-animation` | Bar chart race, counters, CSV to animated chart video, batch per dataset | node,remotion,chrome | no | none · MP | data-report (static) | A | data-video (new) | 2 |
| `cinetic` | Director's method for premium product films in Remotion: nine quality bars, hard rules, joins, type, worlds, sound | node,remotion,chrome,ffmpeg | no (fetches sounds and logos) | MIT · Leonxlnx | spec-ad, promo-video | A | motion-direction (new) + creative-review | 1 |
| `client-revisions` | Revision-cap contract language, vague-feedback translator, change-order email (shared: business) | - | no | none · MP | business-documents | D | - | 3 |
| `color-motion` | Palette, OKLCH interpolation, grading order, Rec.709/sRGB gamma shift on render | browser | no | none · MP | product-photo (LightCraft only) | A | video-editing (color.md: grade order, color management) | 2 |
| `countdown-video` | Frame-accurate countdown timer video, digit flip, loop | node,remotion,chrome | no | none · MP | template 02/07-promo-launch-countdown | C | promo-video (clock-driven timer rule) | 3 |
| `creative-brief` | Turns a vague client ask into a sign-off motion brief with clarifying questions (shared: business) | - | no | none · MP | business-documents (creative brief) | C | business-documents (11 brief dimensions) | 3 |
| `dan-koe` | Minimal black-and-white line-art reel (dot grows into a branching tree) from a JSON spec | kit,node,gsap,chrome,ffmpeg,python | no | none · reel kit | none | B | - | 3 |
| `diagram-animation` | Step-by-step reveal of flowcharts, architecture diagrams and charts | browser | no | none · MP | none | A | explainer-video (new; progressive disclosure) | 2 |
| `explainer-default` | 45-90 s clean product demo from code: short centred lines, product UI rebuilt and used, logo close | node,chrome,ffmpeg | no | MIT per README, no holder named | app-store-assets, ui-screens | A | product-demo-video (new; structure and premium rules) | 1 |
| `explainer-engaging` | 10-30 s one-take explainer: one hero element travels through stations, camera follows, pull-out reveal | node,chrome,ffmpeg | no | MIT per README, no holder named | spec-ad (stations, one camera) | C | spec-ad (hero-element journey, loop seam) | 2 |
| `explainer-high-energy` | 12-20 s beat-locked hype promo: kinetic type, one shape carried across transitions | node,chrome,ffmpeg | no | MIT per README, no holder named | promo-video | C | promo-video (beat-locked scene plan) | 2 |
| `explainer-video` | 30-90 s explainer: script, storyboard, scene build, VO timing math, caption sync | node,remotion,chrome | no | none · MP | storyboard, voice-over | A | explainer-video (new) | 1 |
| `figma` | Figma assets, tokens and components into a HyperFrames video | hyperframes,node | yes: FIGMA_TOKEN | none in folder · heygen-com/hyperframes | FigCraft skills | D | - | 3 |
| `generating-ad-videos` | Product ad workflow: concept, voiceover, casting, storyboards, prompts, stitch | - | yes as written: generation MCP or Higgsfield, ElevenLabs | Apache-2.0 · SupercmoHQ/superCMO-skills | ai-commercial (adapted from it) | C | ai-commercial (done) | 3 |
| `generating-ai-actors` | One reusable photorealistic presenter image: casting, scene, shot, prompt order | - | yes as written: image generation | Apache-2.0 · superCMO | ai-commercial, ugc-video (adapted) | C | ai-commercial (done) | 3 |
| `generating-audio` | Directs a voiceover read: model, voice, text preparation, splitting | - | yes as written: ElevenLabs | Apache-2.0 · superCMO | voice-over/directing.md (adapted) | C | voice-over (done) | 3 |
| `generating-product-photos` | Product photography direction in ten modes with the real product held identical | - | yes as written: image generation | Apache-2.0 · superCMO | product-scenes (adapted) | C | product-scenes (done) | 3 |
| `generating-storyboards` | Storyboard sheets, one image per clip, panels in a row, continuity between sheets | - | yes as written: image generation | Apache-2.0 · superCMO | storyboard (adapted) | C | storyboard (done) | 3 |
| `generating-ugc-videos` | UGC video in modes (review, try-on, tutorial, unboxing): concept, script, casting, storyboards, prompts | - | yes as written: video generation | Apache-2.0 · superCMO | ugc-video (adapted) | C | ugc-video (done) | 3 |
| `generative-illustration` | AI-generated illustration sprites composited and animated in code | node,chrome,ffmpeg,python | yes: image API key (Gemini/Replicate) | none · MP | spec-ad (generated plates), product-scenes | C | spec-ad (generated plates as layers) | 3 |
| `ghost-editor` | Raw talking-head recording to finished 9:16 reel: best take per sentence, pause trimming, captions clear of the face, B-roll checks | python,ffmpeg,hyperframes,node,chrome,whisper | yes: GEMINI_API_KEY for B-roll and audit checks; ElevenLabs in some recipes | MIT · kurbaitaev/ghost-editor (upstream MIT mariagorskikh) | ugc-video (creator path), broll-cutaways | A | talking-head-edit (new) | 1 |
| `glassmorphism` | Frosted and liquid glass UI effects in CSS/SVG | browser | no | none · MP | none | D | - | 3 |
| `graph` | Minimal line graph that draws itself while one number counts up, from real values | kit,node,gsap,chrome,ffmpeg,python | no | none · reel kit | data-report (static) | C | data-video (new; one-number graph recipe) | 3 |
| `gsap-web` | GSAP timelines, ScrollTrigger, Lenis for web pages | browser | no | none · MP | none | D | - | 3 |
| `hyperframes` | HTML-to-video render contract, work loop, film types, motion/story/sound/review references | hyperframes,node,chrome,ffmpeg | optional: HeyGen sign-in; sends usage telemetry unless refused | none in folder · heygen-com/hyperframes (Apache-2.0 upstream) | spec-ad, promo-video (other tools) | B | motion-direction and explainer-video take its references | 1 |
| `hyperframes-cli` | HyperFrames CLI: init, check, snapshot, timeline edits, preview, render, history | hyperframes,node,chrome,ffmpeg | optional: cloud render (paid), telemetry | none in folder · heygen-com/hyperframes | none | B | - | 1 |
| `hyperframes-registry` | About 450 ready blocks and components (transitions, captions, charts, lower thirds) | hyperframes,node,chrome,ffmpeg | network for `add`; telemetry | none in folder · heygen-com/hyperframes | none | B | - | 2 |
| `image` | Marketing images: model choice table, prompting, design tools, optimization, OG images (shared) | - | names API tools (Gemini, Flux, Ideogram) | MIT · coreyhaines31/marketingskills | graphic-design, product-scenes, social-formats | C | product-scenes (which model for text, references, vectors) | 3 |
| `isometric-animation` | 2.5D isometric scenes in CSS/SVG/Three.js | browser | no | none · MP | none | D | - | 3 |
| `javascript-animation` | Every frame drawn on an HTML canvas, deterministic seek, rendered to MP4, self-check scripts | node,chrome,ffmpeg | no | none · pack 0.4.1 | none | B | - | 2 |
| `kinetic-typography` | Split-text reveals, stagger by character/word/line, variable font weight, text on a path | browser | no | none · MP | promo-video (kinetic type), typography | C | promo-video + typography (split granularity, reveal recipes) | 2 |
| `kurzgesagt` | Flat-vector space explainer shot (planets to scale) from a JSON spec | kit,node,gsap,chrome,ffmpeg,python | no | none · reel kit | none | B | - | 3 |
| `launch-video` | Hook, tease, reveal, feature montage, end card arc; beat-synced reveal | node,remotion,chrome | no | none · MP | promo-video, spec-ad, templates 01/02 | C | promo-video (launch arc) | 2 |
| `logo-animation` | Logo sting, draw-on, build-on, sound-logo sync, delivery targets (web, video, app splash) | browser | no | none · MP | creative-review mentions logo animation only | A | logo-sting (new) | 1 |
| `lottie-animation` | Lottie/dotLottie playback on web and mobile, AE export checklist | browser | no | none · MP | none | C | logo-sting (Lottie export checklist for `file.exportLottie`) | 3 |
| `low-poly` | PS1-style low-poly 3D story reel | kit,node,gsap,three,chrome,ffmpeg,python | no | none · reel kit | none | B | - | 3 |
| `lower-thirds` | Animated lower thirds and broadcast overlays as files with alpha (WebM VP9, ProRes 4444), with checks | node,chrome,ffmpeg | no | none · source unknown | none | A | lower-thirds (new) | 1 |
| `manim` | Manim CE math animations (3Blue1Brown style) rendered to MP4 | python,manim,latex,ffmpeg | no | none · MP | none | B | - | 3 |
| `map-animation` | Vox-style map zooms, routes, pins, 12 fps stutter; Earth Studio to AE or GeoJSON | node,remotion,chrome | partly: Google Earth Studio (web) | none · MP | none | C | data-video (map section) | 3 |
| `map-route` | 3D map route reel: route draws, pin drops, ETA card | kit,node,three,hyperframes,chrome,ffmpeg,python | no | none · reel kit | none | B | - | 3 |
| `media-use` | Media for HyperFrames: local TTS, transcription, background removal, grades and LUTs; HeyGen catalog and generation | hyperframes,node,ffmpeg | partly: HeyGen sign-in and credits for catalog and generation | none in folder · heygen-com/hyperframes | voice-over, music-for-video | B | video-editing takes the grading notes | 2 |
| `micro-interaction` | UI hover/press/toggle motion with Framer Motion and CSS | browser | no | none · MP | none | D | - | 3 |
| `minecraft` | Voxel build-it-block-by-block reel | kit,node,gsap,three,chrome,ffmpeg,python | no | none · reel kit | none | B | - | 3 |
| `minimalistic-graphics` | Minimal line-art reel (dot climbs steps) | kit,node,gsap,chrome,ffmpeg,python | no | none · reel kit | none | B | - | 3 |
| `motion-art-direction` | Motion language spec, tone/energy matrix, named personalities, hierarchy, restraint, consistency check | - | no | none · MP | spec-ad (partly) | A | motion-direction (new) | 1 |
| `motion-background` | Animated mesh, shader and particle backgrounds for web | browser | no | none · MP | none | D | - | 3 |
| `motion-broll` | Talking-head video and transcript to motion-graphic B-roll in a one-shape style; plan table approved first | node,chrome,python,ffmpeg | no | MIT per README, no holder named | broll-cutaways | A | talking-head-edit (new; cutaway / panel / nothing decision) | 2 |
| `motion-pricing` | Day-rate math and line-item quotes for motion jobs (shared: business) | - | no | none · MP | none | D | - | 3 |
| `motion-spot` | 15-30 s one-take brand spot rendered by a Python 2.5D renderer; the brand's mark is the motif; voice first | python,ffmpeg | optional: ELEVENLABS_API_KEY | none · source unknown | spec-ad (same idea in EffectCraft) | C | spec-ad (the mark as motif, voice first, real 9:16 re-layout) | 2 |
| `motion-video-director` | Director knowledge for code-drawn and edited videos: intensity per video type, effects catalogue, sound design, QA list | node,chrome,ffmpeg,python,whisper | optional keys: Freesound, Pexels, Pixabay, Firecrawl, ElevenLabs | none · source unknown | promo-video, music-for-video | A | video-editing (new; intensity table, footage effects, QA) | 1 |
| `motionmaxxing` | Judgment and craft laws for motion films measured on 53 professional films; never-ship list; computed gates | hyperframes,node,chrome,ffmpeg,python | optional: ElevenLabs, Codex image generation | Apache-2.0 + NOTICE · Tejashmakwana/motionmaxxing | spec-ad, creative-review | A | motion-direction (new) + creative-review (video never-ship list, gates) | 1 |
| `music-mix` | Music bed under a finished video: trimmed, faded, ducked; 2-3 named variants; instrumental only | python,ffmpeg | optional: ElevenLabs Music | MIT upstream (novoads/agent-skills) | music-for-video | C | music-for-video (track judgment, named variants) | 2 |
| `object-separation` | Separates a subject from the background in video with SAM 2 locally, outputs masks | python,torch,ffmpeg | no (model download 156-898 MB from Hugging Face) | MIT per README · source unknown | product-photo (stills only) | B | - | 2 |
| `openchatcut` | Connects an agent to the OpenChatCut video editor over its local MCP server | openchatcut-app | optional: Kling MCP for generation | none · 0xsline/OpenChatCut | FilmCraft is CraftCrew's editor | D | - | 3 |
| `page-transition-animation` | Next.js route transitions, View Transitions API | browser | no | none · MP | none | D | - | 3 |
| `particle-system` | Canvas and GPU particle systems | browser | no | none · MP | none | D | - | 3 |
| `photo-slideshow` | Photo folder to video: Ken Burns per photo, beat-synced changes, mixed aspect handling | node,remotion,chrome,ffmpeg,python,librosa | no | none · MP | template 02/08-promo-event-recap | A | photo-slideshow (new) | 2 |
| `presentation-video` | Deck rebuilt as narrated motion video; narration owns the clock | node,remotion,chrome | no | none · MP | pitch-deck, template 02/12 | C | pitch-deck (deck to narrated video) | 2 |
| `product-demo-video` | Screenshots to animated demo: device frame, cursor and click ripple, zoom to region, callouts | node,remotion,chrome | no | none · MP | app-store-assets (preview video), ui-screens | A | product-demo-video (new) | 1 |
| `promo-video` | Sale promo arc: discount reveal, was-now strike-through, promo code, honest urgency | node,remotion,chrome | no | none · MP | promo-video (same name), template 02/06 | C | promo-video (was-now move, honest urgency) | 2 |
| `remotion-ads` | Remotion video ads with ElevenLabs VO and word captions, safe zones, pre-upload checklists | node,remotion,chrome,ffmpeg | yes: ELEVENLABS_API_KEY (GEMINI_API_KEY optional) | MIT · Maarten van Onoesen | promo-video, social-formats, voice-over | C | social-formats (pre-upload checklists) | 3 |
| `remotion-to-hyperframes` | Ports Remotion and other code animation into HyperFrames | hyperframes,node,python | telemetry | none in folder · heygen-com/hyperframes | none | D | - | 3 |
| `remotion-video` | Remotion core: frame-driven animation, Sequence/Series, props, render via CLI | node,remotion,chrome | no | none · MP | none | B | - | 2 |
| `reverse-any-video` | Rebuilds an existing video frame for frame as an editable project (Pro feature, cloud render) | hyperframes,node,ffmpeg,python | yes: HeyGen Pro, cloud render, re-shoots people with HeyGen | none in folder · heygen-com/hyperframes | creative-review (reference study, weak) | D | - | 3 |
| `saas-demo-playbook` | Product demo playbook: plan, capture, narration and annotations, polish, distribution, analytics (shared) | - | no | none · source unknown | app-store-assets | A | product-demo-video (new; plan and script) | 2 |
| `shader-glsl` | GLSL fragment shaders, noise, SDF, image transitions | browser | no | none · MP | none | D | - | 3 |
| `short-form-video` | Reels/TikTok/Shorts grammar: hook, retention arc, pattern interrupts, loop, safe areas | node,remotion,chrome | no | none · MP | promo-video (hooks, re-hooks), social-formats | C | promo-video (retention arc, loop seam, interrupt rhythm) | 2 |
| `shorts` | Long video to short clips: transcript, 5-dimension scoring, user picks, cut snapping, captions, platform exports | python,whisper,node,remotion,chrome,ffmpeg | no | MIT · AgriciDaniel/claude-shorts | social-formats | A | shorts-cutdowns (new) | 1 |
| `shot-composition` | Grid, focal point, depth layers and parallax speeds, camera language, safe areas per aspect | - | no | none · MP | graphic-design (static), storyboard | A | motion-direction (composition and camera section) | 1 |
| `slideshow` | Live HTML slide deck with presenter mode served by `hyperframes present` | hyperframes,node,chrome | telemetry | none in folder · heygen-com/hyperframes | pitch-deck | D | - | 3 |
| `sound-effects` | Measured sound pass: cue list, beat-grid check, one real SFX per cue from a bundled CC0 library, -16 LUFS mix, proof sheets | python,librosa,ffmpeg | no (Mixkit items are downloaded at run time) | code: "the repo's licence" (unknown); 100+ bundled SFX: CC0 | music-for-video (synth hits only) | C | music-for-video (cue map, timing, licence table) + a bundled CC0 SFX kit | 1 |
| `soundtrack` | Code-synthesized score (Web Audio rendered offline), sync check that cuts land on beats | node,ffmpeg | optional: AI music key | none · pack 0.4.1 | music-for-video | C | music-for-video (music follows picture, no startle at start) | 2 |
| `stick-figure` | 30-45 s stick-figure explainer reel: script, local Kokoro voice, word alignment, code-drawn shots, synthesized sound | kit,node,chrome,ffmpeg,python,tts-local | optional: ELEVENLABS_API_KEY | none · reel kit (fonts OFL) | voice-over, storyboard | B | - | 3 |
| `style-sampling` | New episode in one of five paid HyperFrames Pro style templates | hyperframes,node,chrome,ffmpeg | yes: HeyGen account, Pro plan, credits | none in folder · heygen-com/hyperframes (Apache-2.0 upstream) | none | D | - | 3 |
| `svg-animation` | SVG stroke draw-on, path morph, motion along a path | browser | no | none · MP | none | C | logo-sting (draw-on and morph) | 3 |
| `synced` | Account-synced folder; its media skills are the user's own artcraft-video-reklama, artcraft-slika-reklama, reklamni-koncept (Bosnian) | ffmpeg | the generation tool ArtCraft | none · the user's own | ad-creative, promo-video, ai-commercial, product-scenes | C | already reflected in ad-creative and promo-video; nothing to add | 3 |
| `talking-head` | AI talking head from photos and a voice sample: fal MiniMax H3 video, ElevenLabs voice, canvas graphics | node,ffmpeg | yes: FAL_KEY + ELEVENLABS_API_KEY (uploads photos and voice) | none · @iart-ai/talking-head-skill (private package) | ugc-video (AI presenter prompts) | D | - | 3 |
| `talking-head-b-roll` | Graphics over a finished talking-head recording: speaker / overlay / cover plan, per-beat timing, face box | node,chrome,ffmpeg,whisper | optional: ELEVENLABS_API_KEY for the transcript | none · source unknown | broll-cutaways (clips, not graphics) | A | talking-head-edit (new; the three treatments and timing rules) | 1 |
| `testimonial-video` | Quote card video: verbatim quote, one emphasized phrase, star rating, author block, batch | node,remotion,chrome | no | none · MP | templates 02/11, 09/11 | C | promo-video (quote card anatomy) | 3 |
| `text-message-animation` | Chat thread video with typing indicator, read receipts, pop sound per message | node,remotion,chrome | no | none · MP | none | C | template "text-message story" | 3 |
| `threejs-agents-model-optimizer` | GLTF optimization pipeline (Draco, KTX2, simplification, LOD) with gltf-transform (developer reference) | node | no | MIT · OpenAEC-Foundation (frontmatter) | product-3d (GLB hand-off) | C | product-3d (GLB size targets and compression choices) | 3 |
| `threejs-agents-scene-builder` | Decision trees for composing a Three.js scene (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-animation` | Keyframe, skeletal and morph animation in three.js (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-asset-pipeline` | Shrinking glTF with gltf-transform (Draco, meshopt, KTX2, WebP/AVIF) (developer reference) | node | no | none · single-file three.js set, source unknown | product-3d (GLB hand-off) | C | product-3d (GLB size targets and compression choices) | 3 |
| `threejs-core-math` | Vectors, matrices, quaternions (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-core-raycaster` | Picking and hover with Raycaster (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-core-renderer` | Renderer setup, tone mapping, color spaces (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-core-scene-graph` | Scene graph, hierarchies, disposal (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-errors-performance` | Diagnosing low FPS and leaks (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-errors-rendering` | Diagnosing black screens, wrong colors, z-fighting (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-fundamentals` | Scene, camera, renderer, loop (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-geometry` | Built-in and custom geometry, instancing (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-impl-animation` | AnimationMixer, crossfades, GLTF clips (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-audio` | Audio, positional audio, analyser (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-drei` | Drei helpers for React Three Fiber (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-ifc-viewer` | IFC/BIM model viewing (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-lighting` | Light types, environment maps (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-physics` | cannon-es and Rapier physics (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-post-processing` | EffectComposer passes, bloom, DOF (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-react-three-fiber` | React Three Fiber basics (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-shadows` | Shadow maps and artifacts (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-webgpu` | WebGPU renderer and TSL (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-impl-xr` | WebXR VR/AR (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-interaction` | Raycasting, controls, gizmos, drag (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-lighting` | Lights, shadows, HDR environments (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-loaders` | glTF and texture loading (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-materials` | Material types and PBR (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-performance` | Draw calls, instancing, LOD (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-postprocessing` | Composer chains and node pipeline (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-react-three-fiber` | R3F and drei scenes (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-shaders` | Custom GLSL and TSL shaders (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `threejs-syntax-controls` | Camera controls (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-syntax-geometries` | BufferGeometry and built-ins (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-syntax-loaders` | GLTF/FBX/OBJ/texture loaders (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-syntax-materials` | Materials and textures (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-syntax-shaders` | ShaderMaterial and uniforms (developer API reference for web code) | browser | no | MIT · OpenAEC-Foundation (frontmatter) | none | D | - | 3 |
| `threejs-textures` | Textures, color spaces, render targets (developer API reference for web code) | browser | no | none · single-file three.js set, source unknown | none | D | - | 3 |
| `tiktok-lower-thirds` | Lower third anatomy, in/out timing and dwell, safe area, type hierarchy, roster batch | node,remotion,chrome | no | none · MP | none | A | lower-thirds (new) | 2 |
| `video` | Marketing video: programmatic vs AI generation vs avatars, model table, repurposing (shared) | - | names API tools | MIT · coreyhaines31/marketingskills | video-prompts, promo-video | C | video-prompts (model table) | 3 |
| `video-delivery-specs` | Per-platform specs incl. broadcast, OOH and web hero; cutdown matrix; QC and collect-files checklist | - | no | none · MP | social-formats, delivery-handoff, campaign-pack | C | social-formats + delivery-handoff (broadcast/OOH/web rows, video QC list) | 1 |
| `video-shotcraft` | Cinematic product promos from real page captures: shot cards, beat sync, SFX; 62 MB of demos | node,remotion,chrome,ffmpeg,python,librosa | optional: UPLOAD_POST_API_KEY (paid posting) | Apache-2.0 · Vincentwei1021/video-shotcraft | spec-ad, app-store-assets | A | product-demo-video (new; real captures, one move per shot, holds) | 1 |
| `vox-director` | Topic to Vox-style paper-collage video fully generated through Atlas Cloud (images, video, voice, music) | python,ffmpeg | yes: ATLASCLOUD_API_KEY (everything is generated in the cloud) | MIT · Alisa Qian | ai-commercial | D | - | 3 |
| `webgl-threejs-animation` | Three.js scenes, GLTF clips, camera lerp, R3F, disposal | browser | no | none · MP | none | D | - | 3 |
| `whiteboard-animation` | Draw-on whiteboard explainer with a marker hand, erase transitions | browser | no | none · MP | none | C | explainer-video (new; whiteboard style) | 3 |
| `wrapped-video` | "Wrapped" recap: one data row to one shareable video, big-number reveals, batch | node,remotion,chrome | no | none · MP | none | C | data-video (new; recap grammar) + template | 3 |
| `writing-video-prompts` | Motion prompt per clip in the shape each video model reads | - | no (writes text only) | Apache-2.0 · superCMO | video-prompts (adapted) | C | video-prompts (done) | 3 |
| `writing-video-scripts` | Spoken script sized to seconds: word budget, eight hook patterns, splitting at breath points | - | no | Apache-2.0 · superCMO | voice-over, ugc-video, storyboard (budgets present) | C | voice-over (seam rules for splitting a script into clips) | 3 |
| `youtube-intro-outro` | 3-5 s logo sting intro, end screen inside YouTube's element zones, reusable template | node,remotion,chrome | no | none · MP | social-formats (sizes only) | A | youtube-package (new) | 1 |
| `yt-audit` | YouTube channel audit that ends in one fix (shared: marketing) | - | no | none · yt pack, source unknown | creative-review | D | - | 3 |
| `yt-chapters` | Chapters from a transcript, validated against YouTube's rules (00:00 first, 3 or more, 10 s minimum) | python | no | none · yt pack | none | A | youtube-package (new) | 1 |
| `yt-comment` | Triage and reply drafts for YouTube comments (shared: marketing) | - | no | none · yt pack | none | D | - | 3 |
| `yt-edit` | Edit decision list from a transcript: dead air, filler cues, retakes | python | no | none · yt pack | ugc-video (creator path, brief) | A | talking-head-edit (new) | 1 |
| `yt-package` | Title and thumbnail as one unit: truncation at 60/40 characters, three words on the thumbnail, no repetition | python | no | none · yt pack | graphic-design (thumbnail), template 09/07 | A | youtube-package (new) | 1 |
| `yt-plan` | Week or month of uploads sized to the creator's hours (shared: marketing) | - | no | none · yt pack | campaign-plan (organic) | D | - | 3 |
| `yt-retention` | Reads a retention export: hook leak, cliffs, slide; one change | python | no | none · yt pack | creative-review | C | creative-review (video: reading a retention export) | 3 |
| `yt-script` | Script from an idea: five hooks scored on 21 formulas, first 15 seconds, beats with what is on screen | python | no | none · yt pack | promo-video (hooks), voice-over | A | youtube-package (new; long-form script) | 1 |
| `yt-seo` | Description, tags and the query test | - | no | none · yt pack | none | A | youtube-package (new) | 2 |
| `yt-shorts` | Finds self-contained 20-55 s moments in a long video and rewrites the first line and loop | - | no | none · yt pack | none | A | shorts-cutdowns (new) | 1 |
| `yt-viral` | Ranks niche videos by multiple over each channel's median (shared: research) | python,yt-dlp | no | none · yt pack | none | D | - | 3 |
| `zach-3d-films` | Alias that points to zach-d-films | kit | no | none · reel kit | none | D | - | 3 |
| `zach-d-films` | 3D cartoon "what if" explainer short in three.js with captions timed to the voice | kit,node,three,chrome,ffmpeg,python,tts-local | no | none · reel kit | none | B | - | 3 |

Totals: A 33, B 18, C 45, D 62 (158). The 33 A skills feed 12 new built-in skills: `motion-direction` 6,
`youtube-package` 5, `talking-head-edit` 4, `product-demo-video` 4, `video-editing` 3, `explainer-video` 2,
`lower-thirds` 2, `shorts-cutdowns` 2, `data-video` 2, `captions` 1, `logo-sting` 1, `photo-slideshow` 1.

## The best 15: what to take and how

Paths are under `~/.claude/skills/`. "Rewrite" means ideas and numbers in new words, because the source has
no license; "adapt" means close adaptation is allowed and the source goes into `skills/NOTICE.md`.

1. **`motionmaxxing`** (Apache-2.0, Tejas Makwana; carry its `NOTICE`). Take: the eight judgments of "what
   good is", the twelve "never ship" items (page chrome, deck layouts, generic UI cards, invented stats, a
   web-footer ending, a film nobody looked at), the craft laws, and the computed gates (end hold at most
   1.4 s, the last shot at most a quarter of the film, headlines 7-11% of frame height, hook 3-6 s, CTA
   2-3.5 s). Form: the spine of the new companion skill `motion-direction`, and a "Video: never ship" list
   with gates in `creative-review/reference.md`. Adapt.
2. **`cinetic`** (MIT, Leonxlnx). Take: "what great looks like" (9 points) and the hard rules: a join
   carries the subject across the cut, frame 0 is never empty, the lockup holds at most 2.5 s, reading time =
   words / 3 + 0.5 s, the legibility numbers. Form: `motion-direction` (joins, holds, reading time) and
   `creative-review` (checks). Adapt.
3. **`hyperframes/references/`** `motion.md`, `story.md`, `captions.md`, `sound.md`, `review.md`, `types/*.md`
   (Apache-2.0 upstream, HeyGen). Take: moves of 0.3-0.6 s, ease by role, exits 40-50% shorter than entrances,
   overlaps of 30-50%, the beat grid computed per index, hold = 0.5 s + 0.3 s a word, the "defaults that look
   generated" list, transitions with a cause, the per-type structures (launch, explainer, vertical, data).
   Form: `motion-direction/reference.md`; structures into `explainer-video` and `data-video`. Adapt, without
   the CLI, telemetry and account parts.
4. **`ghost-editor`** (MIT, kurbaitaev; upstream MIT). Take: take selection (keep the fluent and the later
   take), cut points on word times (in = first word minus 0.10-0.15 s, out = last word plus 0.20-0.30 s),
   about 0.2 s of breath, a 45-75 s target, and its measured calibration (almost all cuts are hard cuts, median
   shot about 3 s, B-roll 20-35% of the runtime, at most three punch-ins, a held last frame for the loop).
   Form: new skill `talking-head-edit` in FilmCraft (`transcript.generate`, `transcript.removePauses`,
   `transcript.removeFillers`, `transcript.search`, `markers.add`, `transcript.createCaptions`). Adapt.
5. **`shorts`** (MIT, Daniel Agrici). Take: the five-part scoring of candidate segments (hook 0.30, stands
   alone 0.25, emotion 0.20, value 0.15, payoff 0.10), 8-12 candidates of 15-55 s shown to the user before any
   cut, snapping cuts to sentence ends, vertical reframing rules. Form: new skill `shorts-cutdowns`. Adapt.
6. **`sound-effects`** (code license unknown; the 109 bundled `.ogg` files are CC0, credits in
   `sfx/LICENSES.md`). Take: the cue map (movement or cut = whoosh placed 2 frames early, appear = pop,
   build-up = a riser that ends on the hit, reveal = impact and the loudest), one sound per cue, the mix order
   voice > effects > music, the licence table (what may be bundled, what may not). Form: a section in
   `music-for-video/reference.md` (rewrite), plus the CC0 files as an optional kit (task 10).
7. **`video-shotcraft`** (Apache-2.0, Vincent Wei). Take: real captures of the product's screens rather than
   redrawn UI, the look grown from the product's own colours and type, one move per shot, a hold of at least
   1 s after the wordmark lands, at most three full-frame slams, delivery with and without music. Form: new
   skill `product-demo-video` (FigCraft screens or the user's captures, animated in EffectCraft). Adapt.
8. **`yt-package`, `yt-chapters`, `yt-script`, `yt-seo`** (no license). Take: title cut-off at 60 and 40
   characters, at most three words on the thumbnail and never the title's words, chapter rules (first at
   00:00, three or more, each 10 s or longer), the first 15 seconds, the first two lines of the description.
   Form: new skill `youtube-package`: thumbnail in FigCraft or PhotoCraft, title options, chapters from
   FilmCraft's transcript, description, end screen. Rewrite.
9. **`yt-edit` and `yt-shorts`** (no license). Take: the edit decision list from a transcript (dead air,
   retakes, filler), and the definition of a short (20-55 s, opens on a complete thought, has a turn, ends on
   a line). Form: `talking-head-edit` and `shorts-cutdowns`. Rewrite.
10. **`lower-thirds`** and **`tiktok-lower-thirds`** (no license). Take: legible over any footage, inside
    title-safe, small, still while it is read, empty first and last frame, test with the longest name; in and
    out timing and dwell. Form: new skill `lower-thirds` in EffectCraft with a roster table. Rewrite.
11. **`caption-animation`** (no license) with `hyperframes/references/captions.md` (Apache-2.0). Take: words
    per page, active-word emphasis, placement clear of the face and of platform buttons, burned-in versus a
    side file. Form: new skill `captions` (`transcript.createCaptions`, `captions.setStyle`,
    `captions.export`). Rewrite, adapt the Apache part.
12. **`animation-principles`, `motion-art-direction`, `shot-composition`** (no license). Take: durations by
    role (micro 100-200 ms, UI 200-400, hero 400-800, camera 800-2000), stagger 40-80 ms with a cap, four
    motion personalities, hero / support / texture, parallax speeds by depth, one camera move per beat.
    Form: `motion-direction` (personalities, composition and camera). Rewrite.
13. **`beat-sync-editing`, `motion-video-director`, `color-motion`** (no license). Take: frames per beat =
    60 / BPM x fps, cut types and when each fits, the speed-ramp recipe, the pacing arc, intensity by video
    type, the grade order (correct, match, look), the gamma shift check on export. Form: new skill
    `video-editing` in FilmCraft. Rewrite.
14. **`video-delivery-specs`** (no license). Take: broadcast, out-of-home and web-hero rows (ProRes 422 HQ,
    -23 LUFS R128, title-safe 90%), the cutdown matrix, the video QC list, the file naming pattern. Form:
    rows in `social-formats/reference.md` and a QC list in `delivery-handoff`. Rewrite.
15. **`explainer-default`, `explainer-video`, `saas-demo-playbook`** (MIT per README without a holder; none;
    none). Take: the 45-90 s demo structure (problem line, the product used for real, three features, logo
    close), narration that owns the clock, the plan-capture-script-polish order. Form: `product-demo-video`
    and new skill `explainer-video` (script, `storyboard`, EffectCraft build, `voice-over`). Rewrite.

Also worth taking, smaller: `bang-motion` (MIT; the "is this a slide deck" test, into `motion-direction`),
`talking-head-b-roll` and `motion-broll` (speaker / overlay / cover and "cutaway, panel or nothing", into
`talking-head-edit` and `broll-cutaways`), `logo-animation` (into `logo-sting`), `music-mix` (2-3 named
variants, into `music-for-video`), `brand-motion-guidelines` (a `motion` block in `brand.json`).

## Dependencies that repeat

Counted from the "Needs locally" column (all 158 / without grade D). "Here" is this machine.

| Dependency | Skills | Without D | Here | Note |
|---|---|---|---|---|
| Node.js (18+; HyperFrames wants 22+) | 61 | 54 | 24.21.0 | the runtime of every code renderer |
| Headless Chrome or Chromium (Playwright, Puppeteer, Remotion's own) | 52 | 50 | Google Chrome present; no Playwright browser cache | frames are captured from a page |
| ffmpeg and ffprobe | 44 | 40 | 9.1 | encode, mux, loudness; see the ffmpeg unit |
| Python 3 | 35 | 31 | 3.15.2, no media packages | scripts; numpy, Pillow, OpenCV, librosa where noted |
| Remotion (npm, fetched by `npx`) | 26 | 26 | not installed | license: free up to 3 employees, paid above |
| HyperFrames CLI (npm) | 13 | 8 | not installed | Apache-2.0; telemetry and sign-in must be off |
| The reel pack's shared `kit` | 11 | 10 | missing (XSM-12) | vendored GSAP, three.js, fonts, voice models |
| Speech-to-text (whisper.cpp or faster-whisper) | 6 (+2 that take a transcript) | 6 | whisper.cpp 1.9.6 | FilmCraft's `transcript.generate` covers it |
| GSAP | 6 with a render step, about 10 more as web code | 6 | fetched | free license since 2024, not verified |
| three.js | 5 with a render step, 37 reference skills | 5 | fetched | needs WebGL in the headless browser |
| librosa (beat and onset detection) | 3 | 3 | missing | photo-slideshow, sound-effects, video-shotcraft |
| Local text-to-speech (Kokoro, edge-tts) | 3 | 3 | missing | about 1 GB of models; CraftCrew has `narrate` |
| Manim + LaTeX | 1 | 1 | missing | |
| PyTorch + SAM 2 weights | 1 | 1 | missing | 156-898 MB download |
| After Effects, OpenChatCut, yt-dlp | 1 each | 1, 0, 0 | yt-dlp present | other products |
| Web code only (nothing to install) | 54 | 8 | | no video comes out |
| Nothing (knowledge only) | 26 | 21 | | |
| A cloud key or paid cloud service, required | 15 | 10 | | ElevenLabs, fal, Gemini, Replicate, Atlas Cloud, HeyGen Pro, Figma token, image or video generation as written |
| A cloud key, optional | 14 | 13 | | ElevenLabs named in 16 skills of this part; Freesound, Pexels, Pixabay, Firecrawl, Upload-Post |

For "install dependencies from CraftCrew": 67 non-D skills need a program. Node, a Chromium and ffmpeg (npm
packages fetched on demand) cover 33 of them, 13 without Remotion. Python 3 without packages adds 11 (the yt
scripts, `music-mix`, `motion-broll` and others); the remaining 23 need the missing reel kit (10), speech-to-text
(6), Python media packages or model downloads.

## Gaps toward the goal

- **Editing video that already exists.** CraftCrew's skills make ads from scratch. Cutting a recording
  (takes, pauses, rhythm, grade, captions, cutdowns) has no skill, although FilmCraft has the commands.
- **Formats outside advertising.** YouTube videos and their packaging, explainers, product demos, podcasts
  and audiograms, slideshows, data videos, overlays (lower thirds, stings) are missing as skills and templates.
- **A shared motion language.** Stills have `typography` and `graphic-design`; motion has no equal, so motion
  quality depends on which ad skill happens to be loaded.
- **Video review.** `creative-review` judges stills and ads; it has no list of what makes a film look
  machine-made and no measurable gates (holds, reading time, last-shot share).
- **Code-rendered video.** The installed ecosystem's main route (HTML or React rendered by a headless browser)
  is closed by the no-programs rule. EffectCraft covers much of it, but not data-driven batches (one template
  times a CSV), which 6 installed skills do.
- **Sound effects.** Agents may download CC0 sounds (`skills/music-for-video/SKILL.md:19-21`), but have no cue
  map, no licence table and no offline kit.
- **Bringing the user's own skills in.** 254 skills sit in `~/.claude/skills`; CraftCrew reads only
  `~/.craftcrew/skills`, has no import, and refuses 40 of the reviewed ones for their frontmatter style.
- **AI generation.** 15 skills generate through cloud keys. CraftCrew cannot take that route; what it can take
  from them is already in `ai-commercial`, `video-prompts` and `product-scenes` (prompt writing for the
  user's own generator).

## Proposed tasks

Common checks for every task that adds or changes a built-in skill (tasks 1-12): frontmatter `name` and a
one-line `description` of at most 1024 characters; English; only CraftCrew's tools and app commands that
`docs/APPS.md` lists; no program, service or key named; a `## Phases` table of 3-6 rows for a skill that makes
a bigger result, with a cheap preview before the finals; the skill listed in `BUILTIN` (and `WITH_PHASES`,
`COMPANIONS` where it applies) in `crates/core/src/skills.rs`; every MIT or Apache-2.0 source added to
`skills/NOTICE.md`; nothing copied from a source without a license; `cargo xtask ci` passes. Source paths are
under `~/.claude/skills/` on this machine.

1. **Skill `motion-direction`, a companion of every video skill.** Why: XSM-03; one place for motion craft
   lifts every video result. What: `SKILL.md` (pick a motion personality, easing by role, durations, stagger,
   holds and reading time, transitions with a cause, composition and camera, the "looks generated" list) and
   `reference.md` (number tables, the slide-deck test). Sources: picks 1, 2, 3, 12 and `bang-motion`. Files:
   `skills/motion-direction/*`, `crates/core/src/skills.rs` (`BUILTIN`, `COMPANIONS` for `promo-video`,
   `spec-ad`, `ai-commercial`, `ugc-video`, `broll-cutaways`), `skills/NOTICE.md`, `skills/README.md`.
   Accept: a video skill given to an agent brings `motion-direction` (test like the one for `typography`);
   the duplicated numbers in `promo-video` and `spec-ad` point to it. Size M. Depends on: nothing. Parallel
   with: all others.
2. **Skill `video-editing` (FilmCraft).** Why: XSM-01. What: assemble a cut from footage: selects, cut types
   and when each fits, rhythm against the beat grid, speed ramps, the grade order with `lumetri.applyMatch`
   and `lumetri.applyPreset`, audio ducking, a draft export before the finals. Sources: pick 13. Files:
   `skills/video-editing/*`, `skills.rs`. Accept: phases brief → selects and paper cut → rough cut preview →
   finals; every FilmCraft command it names exists in `docs/APPS.md`. Size M. Depends on: 1 (links to it).
   Parallel with: 3-11.
3. **Skill `talking-head-edit` (FilmCraft).** Why: XSM-02; the most common real editing job. What: transcript
   first, a take-selection table for the user, cuts on word times, pauses and fillers removed, punch-ins,
   graphics and cutaways (speaker / overlay / cover), captions, loop tail. Sources: picks 4, 9,
   `talking-head-b-roll`, `motion-broll`. Files: `skills/talking-head-edit/*`, `skills.rs`, `NOTICE.md`.
   Accept: the phases show the cut list before anything is cut; the source file is never changed. Size M.
   Depends on: nothing. Parallel with: all.
4. **Skill `captions`.** Why: XSM-02; every vertical video needs them and four skills repeat partial rules.
   What: from transcript to styled captions, page size, emphasis, placement per format, burned-in or side
   file, a check frame per format. Sources: pick 11. Files: `skills/captions/*`, `skills.rs`, `NOTICE.md`;
   short pointers from `promo-video`, `ugc-video`, `broll-cutaways`. Accept: names `transcript.createCaptions`,
   `captions.setStyle`, `captions.export`; the safe areas come from `social-formats`. Size S. Depends on:
   nothing. Parallel with: all.
5. **Skill `shorts-cutdowns`.** Why: XSM-02; one long video becomes many posts. What: transcript, candidate
   table with the five scores and the reason, the user picks, cut and reframe to 9:16, first line and loop,
   captions, export per platform. Sources: picks 5, 9, `short-form-video`. Files: `skills/shorts-cutdowns/*`,
   `skills.rs`, `NOTICE.md`. Accept: nothing is cut before the user picks; candidates carry time ranges from
   `transcript.search`. Size M. Depends on: 4 (links). Parallel with: all.
6. **Skill `youtube-package`.** Why: XSM-02; no YouTube skill exists. What: title options within the
   cut-off, a thumbnail that does not repeat the title (FigCraft or PhotoCraft, checked at small size),
   chapters from the transcript, the description, the end screen and a short sting. Sources: pick 8,
   `youtube-intro-outro`. Files: `skills/youtube-package/*`, `skills.rs`; the template
   `templates/09-static-social/07-social-youtube-thumbnail.md` gains the skill. Accept: chapter output passes
   the three rules; the thumbnail is shown at 320 px wide before the final. Size M. Depends on: nothing.
   Parallel with: all.
7. **Skill `product-demo-video`.** Why: a demo from real screens is asked for more often than an ad, and
   `app-store-assets` covers only the store preview. What: plan and script, screens from FigCraft or the
   user's captures, device frame, cursor and click, zoom to region, callouts, narration, music. Sources:
   picks 7, 15, `product-demo-video` (motion pack). Files: `skills/product-demo-video/*`, `skills.rs`,
   `NOTICE.md`. Accept: real screens only, never invented UI; phases with a storyboard and a draft. Size M.
   Depends on: 1. Parallel with: 2-6, 8-11.
8. **Skill `explainer-video`.** Why: gap; `storyboard` and `voice-over` name explainers but nothing builds
   one. What: script sized to seconds, narration first, scenes built to the narration's clock, diagrams that
   reveal step by step, whiteboard style as an option. Sources: pick 15, `diagram-animation`,
   `whiteboard-animation`, `hyperframes/references/types/explainer.md`. Files: `skills/explainer-video/*`,
   `skills.rs`, `NOTICE.md`. Accept: every scene's length comes from the narration file. Size M. Depends on:
   1. Parallel with: all.
9. **Skills `lower-thirds` and `logo-sting` (EffectCraft).** Why: XSM-02; small, reusable, asked for with
   every edit. What: `lower-thirds`: anatomy, timing, safe area, a roster table, one comp per name, delivery
   over footage in FilmCraft. `logo-sting`: draw-on, build-on, the sound hit, 2-5 s, Lottie export with
   `file.exportLottie`. Sources: pick 10, `logo-animation`, `svg-animation`, `lottie-animation`. Files:
   `skills/lower-thirds/*`, `skills/logo-sting/*`, `skills.rs`. Accept: the longest name is tested; first and
   last frame empty. Size S each. Depends on: checking alpha export (see Not verified). Parallel with: all.
10. **Sound effects: cue map and a CC0 kit.** Why: XSM-11. What: (a) add the cue map, timing, mix order and
    licence table to `skills/music-for-video/reference.md`; (b) ship about 30 of the CC0 files (from
    `sound-effects/sfx/`, with `LICENSES.md` credits) as an asset pack CraftCrew copies into the working
    folder, or as a manifest of sources for `fetch_file`. Files: `skills/music-for-video/*`, a new
    `assets/sfx/` with its `CREDITS.md`, the code that installs skills (`crates/core/src/skills.rs`) if assets
    ship. Accept: every shipped file is CC0 with its source listed; no Mixkit file. Size S for (a), M for (b).
    Depends on: a decision on shipping binary assets. Parallel with: all.
11. **Skills `data-video` and `photo-slideshow`.** Why: gap; both are common and neither exists. What:
    `data-video`: numbers from GridCraft or a CSV, static frame approved first, reveal order, counters, a bar
    race, honest axes. `photo-slideshow`: order, a slow move per photo, changes on the beat, mixed
    orientations. Sources: `chart-animation`, `animated-infographic`, `graph`, `wrapped-video`,
    `photo-slideshow`, `hyperframes/references/types/data.md`. Files: `skills/data-video/*`,
    `skills/photo-slideshow/*`, `skills.rs`. Accept: every number on screen is in the source data. Size M and
    S. Depends on: 1. Parallel with: all.
12. **Additions to existing skills.** Why: 45 grade-C skills hold rules the built-ins lack. What:
    `creative-review` (video never-ship list and gates, picks 1 and 2); `social-formats` and
    `delivery-handoff` (broadcast, out-of-home and web-hero rows, video QC, naming; pick 14); `broll-cutaways`
    (cutaway / panel / nothing, lead by about six frames); `brand-kit` (a `motion` block); `promo-video`
    (was-now price move, loop seam, video variants from a table); `spec-ad` (the mark as motif, voice first);
    `pitch-deck` (deck to narrated video); `product-3d` (GLB size targets). Files: those skills' files,
    `NOTICE.md`. Accept: each addition names its source in the commit; no skill grows past its present
    structure (details go to the reference file). Size M in total, S each. Depends on: 1 for the pointers.
    Parallel with: 2-11 (different files).
13. **Templates for the new formats.** Why: XSM-10. What: categories such as `13-editing` (talking-head edit,
    podcast clip, shorts from a long video), `14-youtube` (package, intro and end screen), `15-explainers-demos`
    (product demo, explainer, data video, slideshow, text-message story), `16-overlays` (lower thirds, logo
    sting, captions), about 6 templates each in the existing frontmatter format. Files: `templates/13-*` to
    `templates/16-*`, whatever lists templates in `crates/core`. Accept: every template names skills that
    exist; the template tests pass. Size M. Depends on: tasks 2-11. Parallel with: 14, 15.
14. **Decide on and build a local-programs lane.** Why: XSM-04; 18 B skills and batch rendering from data.
    What: a written decision first. If yes: a per-skill `requires` list checked before the task starts, a
    dependency screen (Node, Chromium, ffmpeg found or offered for install), programs run inside the working
    folder with the key variables stripped as today, telemetry off, and one adapted skill `code-video` on
    HyperFrames (Apache-2.0) for local render only. Not Remotion (license). Files: `skills/README.md`,
    `docs/ARCHITECTURE.md` (Hard rules), `crates/core/src/skills.rs`, a new dependency module, settings UI.
    Accept: with the lane off nothing changes; with it on, a test with `fake-agent` shows the check refusing a
    skill whose program is missing. Size L. Depends on: the ffmpeg and dependency unit (11). Parallel with:
    1-13.
15. **Import of the user's Claude skills, and folded descriptions.** Why: XSM-05, XSM-06. What: accept
    `description: >` and `description: |` by joining the continuation lines; an import action (CLI and
    Settings) that lists `~/.claude/skills`, copies a chosen one to `~/.craftcrew/skills`, and reports the
    license found, programs and key names in its text, and a clash with a built-in name before it replaces
    anything. Files: `crates/core/src/skills.rs` (`parse_frontmatter`, `load`), the CLI crate,
    `crates/ui-egui/src/settings_screen.rs`. Accept: a test skill with a folded description loads; importing
    a skill named `promo-video` asks first; a skill that names `ELEVENLABS_API_KEY` is flagged. Size M.
    Depends on: nothing. Parallel with: all (touches `skills.rs` with 1-11: merge order matters).

## Not verified

- Nothing was run: no skill script (not even with `--help`), no render, no app. Judgments of quality come from
  reading the instructions, not from results.
- Read fully: `SKILL.md` of the picks above and of every single-file skill. Read in part (frontmatter,
  headings, dependency and license lines): most `references/` files of the motion pack, the three.js bodies,
  `anything2explainer` (Chinese), the reference folders of `video-shotcraft`, `cinetic`, `motionmaxxing`,
  `remotion-ads` and the HyperFrames registry and CLI, `image`, `video`, `saas-demo-playbook`, `motion-spot`.
- Licenses: checked on the web only for HyperFrames (Apache-2.0) and Remotion (own license). For the others I
  trust the `LICENSE` file, the frontmatter or the README in the folder; the upstream repo was not opened.
  The source of the motion pack, the yt pack, the reel kit and the single-file three.js set was not found.
  GSAP's license was not checked.
- The CC0 status of the 109 sound files rests on `sound-effects/sfx/LICENSES.md`; the individual Freesound and
  Kenney pages were not opened.
- App support the new skills assume was checked against `docs/APPS.md` by command name only. Not checked:
  whether EffectCraft's render queue writes video with alpha (only `render.frame` documents `transparent`,
  `docs/APPS.md:1953`), whether FilmCraft can do a slow move over a still and speed ramps by command, and how
  good `transcript.generate` is on Bosnian speech.
- XSM-05 comes from reading `parse_frontmatter`; I did not load such a skill into the running app.
- The counts in the dependency table come from my own "Needs locally" column, not from running each skill's
  preflight; a skill may need more than its `SKILL.md` says.
