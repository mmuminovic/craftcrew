---
name: Sensory food or drink ritual, hands only, with narration (30 s + 15 s)
category: AI commercial
description: Coffee, tea, cocoa, baked goods or any food and drink sold through aroma, texture and ritual: hands-only shots, a raw-to-finished match cut, the brand's narrator, 30 s with a 15 s cut. Plans first; you generate the stills and clips in your own AI image and video tool from the prompts it writes, and it does the label, voice, edit and sound in the apps.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: true
generator: true
---
Make a 30 s sensory AI commercial and a 15 s cut for `{{PRODUCT}}` by `{{BRAND}}`: the ritual of preparing and enjoying it, told through texture, steam and light, with only the hands of one fictional person in frame and a voice-over in `{{LANGUAGE}}`. You plan the spot, write every prompt into `prompts.md`, judge the takes the user generates in `{{AI_TOOL}}`, composite the real pack in PhotoCraft and EffectCraft, record the narration with `narrate`, edit in FilmCraft and score in SoundCraft. Use the ai-commercial skill with storyboard, video-prompts, voice-over, music-for-video and social-formats.

## Inputs

- `{{PRODUCT}}` — the product as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{AUDIENCE}}` — who the spot is for (optional; default: from the brand and the product).
- `{{KEY_MESSAGE}}` — the one thing to remember (optional; default: from the facts).
- `{{RAW_FORM}}` and `{{FINISHED_FORM}}` — the product before and after its ritual, the two halves of the match cut, with similar round or simple shapes (optional; default: from the product, such as a bean and the cup's surface, a leaf and the poured tea).
- `{{RITUAL}}` — how the product is prepared and enjoyed, step by step (optional; default: from the pack's instructions in the material).
- `{{SETTING}}` and `{{TIME_OF_DAY}}` — the one room and its light (optional; default: a home kitchen in early morning window light).
- `{{CTA}}` — a verb; `{{OFFER}}` and `{{URL}}` only from the material.
- `{{TONE}}` — three words (optional; default: warm, calm, honest); `{{AVOID}}` (optional).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`.
- `{{LANGUAGE}}` — of the voice and the on-screen text (default: the language of the user's words).
- `{{AI_TOOL}}` — the user's image and video tool and model, and `{{CLIP_LENGTH}}` in seconds (optional; default: one model, generated shots of 2–3 s).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — sharp photos of the real pack (front, three-quarter, a detail such as a valve or seal) and of the product itself in its raw form, macro (required: the model invents a generic ingredient without it).
  - `packshot/` — the pack cut out (default: cut out from the front photo in PhotoCraft).
  - `brand/` — the logo, `brand.json`, the fonts.
  - `facts.md` — origin, process, flavor or tasting notes, sizes, the offer and its end date, each with its source.

## Deliverables

1. `commercial.md` — the filled brief, look bible, product lock, the hands description, the shot list of both cuts with seconds, sources and lines; `storyboard.md` — a panel per shot.
2. `vo-script.md` — every line with its window and word count (skill voice-over).
3. `prompts.md` — every prompt with tool, model, settings, takes and the chosen take with the reason.
4. `handoff.md` — what the user generates and where the takes go, and, at the end, the AI-content labels for upload.
5. `{{SLUG}}_hands.png` (the approved hands reference), `{{SLUG}}_shotNN.png` with `.psd`, `{{SLUG}}_contact-sheet.png`.
6. `{{SLUG}}_commercial_30s_1080x1920.mp4`, `_1920x1080.mp4`, `{{SLUG}}_commercial_15s_1080x1920.mp4`, each with a poster PNG of the same name.
7. The narration WAVs and the `.srt`; the music WAV with stems; the SoundCraft session, the FilmCraft and EffectCraft projects.
8. `review.md` — the checks below with their results.

## Phases

1. **Concept** — `commercial.md` (every field filled, ASSUMPTION for each choice, MISSING for each gap), `storyboard.md` and `vo-script.md` with every line inside its window; without photos of the pack and the raw product the phase stops there and lists them; review: the concept, the board and every line word for word.
2. **Still prompts** — the prompt for one hands reference (skin tone, sleeve, no rings, no lettering) and one key-frame prompt per generated shot in `prompts.md`, the takes and their names in `handoff.md` (`assets/takes/stills/shotNN_a.png`, …; 3 takes each for 7a and 7b); review: the prompts, then the user generates the reference and the takes.
3. **Stills** — the hands reference chosen, the best take per shot judged zoomed in, 7a and 7b chosen as a pair, the pack composited from the packshot in PhotoCraft, the stills and contact sheet, the motion prompts in `prompts.md` and the clips in `handoff.md`; review: the contact sheet beside the hands reference and the photos, then the user generates the clips.
4. **Edit preview** — the chosen clips with the rejected takes and why, the real packshot animated in EffectCraft, every narration line recorded with `narrate` and its length measured, the 30 s assembled and graded in FilmCraft with the voice and a rough sound bed, `{{SLUG}}_commercial_30s_preview_540x960.mp4`; review: the preview and the table of line lengths.
5. **Finals** — the score in SoundCraft ducked under the voice, the 15 s cut new from the same takes, captions from the `.srt`, every cut and format exported, posters, projects, `review.md`, `handoff.md` with the AI-content labels; review: the posters, one frame per format and `review.md`.

## Look

- One `{{SETTING}}` at `{{TIME_OF_DAY}}`: matte surfaces (wood, ceramic, linen), never glass, mirrors or polished metal.
- Palette: the product's own colors, a neutral from the setting and `{{ACCENT_COLOR}}`.
- Light: one large soft window source from one side, a bounced fill opposite, the room falling into shadow; steam and pours always against the light.
- Shallow depth of field, fine grain, warm medium contrast, honest color.
- The hands: one fictional adult's, from the approved reference in every shot; the face never in frame.

## Shot list

Main cut, 30.0 s.

| # | Seconds | Shot | What happens | Source |
|---|---|---|---|---|
| 1 | 0.0–2.0 | Macro | `{{RAW_FORM}}` already in motion (pouring, falling, sifting). | generated |
| 2 | 2.0–4.5 | Wide | The setting, the first sign of the ritual, the window light. | generated |
| 3 | 4.5–7.0 | Top-down | A preparation step from `{{RITUAL}}`, laid out flat. | generated |
| 4 | 7.0–9.5 | Macro | The transformation: water, heat or milk meets it and it changes. | generated |
| 5 | 9.5–12.0 | In hand | Both hands lift the cup, glass or plate off the surface. | generated |
| 6 | 12.0–14.0 | Medium | The pack in a strip of light. Pack composited. | generated + packshot |
| 7a | 14.0–15.5 | Signature ★ | `{{RAW_FORM}}`, macro, centered, turning slowly. | generated |
| 7b | 15.5–17.0 | Signature ★ | `{{FINISHED_FORM}}` from above, the same position and size on the cut. | generated |
| 8 | 17.0–19.5 | POV | The view out of the window, the product in hand in the lower frame. | generated |
| 9 | 19.5–22.5 | Macro | Steam or texture against the light. | generated |
| 10 | 22.5–25.5 | Hero three-quarter | The pack, a slow dolly. Pack composited. | generated + packshot |
| 11 | 25.5–27.5 | Packshot | The real pack with the raw product as cut-out layers, parallax. | packshot |
| 12 | 27.5–30.0 | End card | Logo, `{{CTA}}`, `{{OFFER}}` when the material has one. | packshot |

The lengths add up to 30.0 s (2.0 + 2.5 + 2.5 + 2.5 + 2.5 + 2.0 + 1.5 + 1.5 + 2.5 + 3.0 + 3.0 + 2.0 + 2.5).

15 s cut, new from the same takes: 1 (0.0–2.0) · 4 (2.0–4.5) · 7a (4.5–6.0) · 7b (6.0–7.5) · 9 (7.5–10.0) · 11 (10.0–12.0) · 12 (12.0–15.0); 2.0 + 2.5 + 1.5 + 1.5 + 2.5 + 2.0 + 3.0 = 15.0 s.

## Narration

One calm, warm narrator voice for both cuts, never a clone of a real person. At most 2.5 words per second of each window; a line that runs over is rewritten shorter. Lines say only what `facts.md` states.

| Cut | Line | Window | Words at most |
|---|---|---|---|
| 30 s | 1 (the hook, from the first second) | 0.3–4.0 | 9 |
| 30 s | 2 (origin or process) | 7.0–12.0 | 12 |
| 30 s | 3 (over the match cut) | 14.0–19.0 | 12 |
| 30 s | 4 (the brand) | 22.5–27.0 | 11 |
| 15 s | 1 | 0.3–4.0 | 9 |
| 15 s | 2 | 7.5–11.5 | 10 |

## Sound

- Music with music-for-video: a warm, unhurried bed (about 80–90 BPM), audible from the first frame, ducked under the voice, the peak on the packshot, ending on the last frame; a bounce per cut.
- Effects on their frames: the raw product moving (1), the transformation (4), the cup or plate on the surface (5), the pack's paper or lid (6).
- Every motion prompt asks for no music.
- Mix to −14 LUFS integrated, true peak at most −1 dBTP.

## AI generator prompt

Key frame for shot 7b (fill the angle brackets from `commercial.md`):

```text
Image 1 = real photo of {{PRODUCT}} in its raw form (color and texture reference). Image 2 = approved key frame of shot 7a: match the position and size of the round shape exactly. Image 3 = approved hands reference, if hands are in frame. Scene: <look bible, verbatim>.
Straight top-down view of {{FINISHED_FORM}}, exactly centered and the same size in frame as the shape in Image 2, <window light as in the look bible>, the surface falling into shade at the corners. Shallow depth of field, fine grain, <aspect ratio>. No text, letters or logos anywhere, no other brands, no reflections of people or windows.
```

## Craft rules

- One angle (sensory) and one register (lifestyle: natural light, warm but true color).
- The pack's label never goes into a prompt; the readable pack is the real packshot, composited in PhotoCraft and tracked in EffectCraft where it moves.
- The same hands in every shot from the one reference; two hands at most, counted in every take.
- 7a and 7b are judged as a pair, side by side; the match cut only holds when the shapes overlap.
- One action and one camera move per shot; the scale changes on every cut.
- The spot works muted: captions from the `.srt` inside each format's safe band (skill social-formats).

## Checks

- A frame from the middle of every shot beside the photos: the pack's shape, color, seams and details match; the raw product matches its macro photo.
- No generated letters on the pack, cups or surfaces, zoomed in.
- The same hands (skin, sleeve) as the reference in every shot that shows them.
- Every narration clip's measured length inside its window; words per line within the table.
- 7a and 7b overlaid at 50 %: the shapes coincide.
- Exported lengths measured: 30.0 s and 15.0 s; loudness and true peak measured.
- Every spoken and written fact found in `facts.md`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, length, format, file, poster, generated shots, AI-content labels.
