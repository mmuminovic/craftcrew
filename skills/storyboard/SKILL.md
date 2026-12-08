---
name: storyboard
description: Turn a video script into a shot-by-shot storyboard before anything expensive is made - storyboard.md with every shot's number, time, duration, framing, camera move, action, on-screen text, sound and picture source, and numbered storyboard sheets (one action per panel, the shot data under each panel) laid out in FigCraft or VectorCraft and exported as PNG and PDF for the user to approve. Panels are rough frames, sketches, the user's photos or key frames the user generates from prompts written here, with one reference image of the person and the product carried from sheet to sheet. No clip is generated before its panel is approved. Use it when a promo, ad or explainer video needs its shots planned and signed off, when the user asks for a storyboard, shot list or animatic sheets, or before writing motion prompts for generated clips.
---

# Storyboard

A storyboard is where a video is cheap to change. A wrong angle, a shot too many or a line that
does not fit its seconds costs a minute on a sheet and a whole set of takes once the clips are
made. So the video is drawn first, shot by shot, and **no clip is generated, filmed or animated
before the user has approved its panel.**

This skill does not write the video. The hooks, the beats and the script come from the skill
`promo-video` (`script.md`), what an ad says from `ad-creative`, the words for the ear from
`voice-over`, the sizes from `social-formats`. The motion prompt for each approved panel is the
skill `video-prompts`. Without a script, write the brief in five lines (product, audience, the one
thing to remember, length, platforms) and get the beats from `promo-video` first.

## Material first

What makes the boards far better (shared rules: skill `craftcrew-basics` › Material, references
and quick questions):

- **one clear photo of the person** who appears (front, even light, the clothes they will wear) and
  **one or two photos of the product** (its front, its label readable): these two references are
  carried into every sheet;
- the user's **footage, screen recordings or photos** that can stand in a panel as they are;
- a **video the user likes**, for its pace, its framing and its look.

Missing and this message may ask: put the person and the product into the quiz as `files`
questions with a one-line `why` ("With one photo of you, every key frame shows the same face").
Without them: rough frames and sketches only, and no key frames of a person or product until the
reference exists. Never a stock face or a stock product standing in for the user's.

## Plan

1. **Settle what the boards follow.** From `script.md`: the cut's length, the formats, the shots
   and their beats, the look (a phone-shot creator video, a clean studio still, a drawn style).
   Note which shots are footage, screen recordings, stills with a camera move, or generated clips.
2. **Break the script into panels.** One panel is one shot with **one primary action**: one
   continuous motion at one object. Split wherever a second motion starts or a second object is
   taken up: *picks it up*, *turns it to the light*, *puts it on* are three panels, never one. A
   shot of a generated clip runs 2 s where possible, 3 s at most (a faster cut is trimmed from a
   longer take in the edit). A sheet holds **at most five panels**: one generated clip or one
   scene. A clip with more actions than that keeps the five that carry it, always with its first
   and its last beat; the others become motion inside those panels.
3. **Write `storyboard.md`** in the session's folder, one row per panel, before any sheet:

   | # | Time | Dur | Framing | Camera move | Action | On-screen text | Sound | Picture source | Status |
   |---|---|---|---|---|---|---|---|---|---|
   | 1.1 | 0.0–2.0 s | 2.0 s | medium close-up, eye level | slow push-in | she turns the jar so its label faces the lens | "3 minutes. That's it." | VO line 1; lid tap | key frame (prompt K1.1) | draft |

   `#` is sheet.panel; sheets are numbered across the video. The durations add up to the cut:
   check the sum. On top, a **locks** block written once: the person (reference file), the product
   (reference file, its exact name as one noun phrase, its real size), the setting, the hour and
   the direction of the light, the wardrobe and its colors, the look. Every sheet follows it.
4. **Make the row tell one story.** Panels read left to right, each picking up where the last left
   off; the first panel of a sheet continues from the last one of the sheet before.
   - *Varies:* a different action in every panel, the camera position never the same twice in a
     row, a mix of distances (not all close or all wide), the expression moving through an arc.
   - *Holds:* setting and wardrobe, unless a beat changes them, and then on the cut, never inside a
     panel. A panel shows a state, not the change into it (already open, already worn); at most
     one state change per panel. State runs one way: once open, worn or emptied it stays so; a
     part taken off leaves the picture for good. Nothing appears without arriving on a cut.
   - *Hands:* say which hand does what. A selfie shot leaves one free hand, so it holds one
     thing; a beat needing two hands needs a camera that is not handheld. The grip follows the
     weight: a heavy thing takes two hands and shows effort, a small one sits in the fingertips.
   - *The product:* only the side its reference shows, at its real size; clearly in the panel or
     clearly out of it, never half-cut or balanced on an edge; handled calmly.
5. **Fit the words to the seconds** where a panel has speech. About 2.5 words a second (the pace
   of `voice-over`), never more than 3: a 2 s panel holds about 5 words, a 3 s hook line 6–10.
   Split the script at breaks the ear already hears (the end of a sentence, a comma), never in the
   middle of a phrase; joined in order, the pieces give the script exactly, nothing reworded. A
   line belongs to the panel that shows what it says. Spoken on camera, every panel keeps a moment
   with the mouth closed while the hands work. Over budget: the line is rewritten in `script.md`,
   never sped up, and the shot is never stretched to fit it.
6. **Choose each panel's picture source**, the cheapest that answers the question the panel asks:
   - **a rough frame**: gray shapes for the subject, the product and the text area, an arrow for
     the camera move; enough to approve order, framing and pace;
   - **a sketch** in VectorCraft, when the pose or the hands matter;
   - **the user's photo or a frame of their footage**, cropped to the panel's framing;
   - **a key frame** the user generates from a prompt written here, when the shot will be a
     generated clip: it becomes the clip's start frame, so it is approved like the final picture.
7. **Write the key-frame prompts** into `prompts.md` (the rules of `ad-creative` and
   `graphic-design` › Generated pictures apply), one per panel, sheet by sheet:
   - the references first, each with its label and role, **in the same order every time**: the
     product image(s), the person's image, then the previous sheet's approved key frame. Say once
     what each one is, then use the label;
   - the person by label only, never described (no age, hair, build or features: words fight the
     picture); the same person, face, hair and build identical throughout;
   - the locks block, word for word; from the second sheet on, one line on what carries over from
     the previous sheet and one on what this sheet deliberately changes;
   - the panel: camera position, framing, the one action with the hands, the product's place, a
     small piece of performance (a glance, a breath, a grin arriving late);
   - the closing constraints: no text, numbers or logo in the picture (the product's own printed
     label is the only lettering), two well-formed hands per person, faces clear, nothing floating,
     no other brand, nothing claimed that the user did not give; no mirror or phone showing the
     person in a selfie shot; no lens effects or color grade unless the look asks for them.
   The user generates them in their own tool, with one tool and one model for the whole video, and
   puts the files in the material folder. Write the next sheet's prompts only once the previous
   sheet's key frames are approved: each sheet is written against the one before.

## Build the sheets

Check every command and its parameters with `app_commands` for the installed version first.

- **FigCraft** (preferred): `file.new`, then `file.saveAs` into the session's folder. One frame per
  sheet with `frame.create` (`width` 1920, `height` 1080, `name` `sheet-01`), all top-level on one
  page and nothing else on it. A header line with `text.create`: project, sheet n of m, the clip,
  its length, the format, the version, the status.
- **Panels:** a frame per panel inside the sheet (`frame.create` with `parent`) in **the video's
  ratio**: up to five 9:16 panels in a row, or up to three 16:9 or 1:1 panels. The panel number
  large in its corner. Under each panel its shot data as text (`text.create` with a `width`
  equal to the panel's): time, duration, framing, camera move, action, on-screen text, sound,
  source, at least 16 px so the PDF reads; panel and text stacked with `layout.add`. Build the
  first panel, make it a component with `component.create` and place the others with
  `instance.create`, so all panels look the same.
- **Pictures:** `file.placeImage` with `parent` set to the panel and `mode: "fill"`, cropped to the
  framing in `storyboard.md`; rough frames with `shape.rectangle` and `shape.arrow`; the on-screen
  text drawn where it will sit, inside the safe band of `social-formats`.
- **VectorCraft** (when the panels are sketches): `file.new` with `artboards` and
  `artboardLayout`, a sketch per panel, pictures with `file.place`, the shot data with
  `text.create` and its `area`; export with `document.export` per artboard and
  `document.exportPdf`.
- **Look:** `app_screenshot` of every sheet: numbers in order, one action per panel, no two
  neighboring panels from the same camera position, text readable, the panels' durations matching
  `storyboard.md`.
- **Export:** each sheet as PNG with `file.export` (`ids` the sheet, `format: "png"`, `path`), and
  all sheets as one PDF with `file.exportFramesPdf` (`path`), into `storyboard/` in the session's
  folder.

## The approval gate

Every panel has a status in `storyboard.md`: `draft` → `approved` → `clip made` → `take chosen`.

- The user approves a sheet from its PNG or the PDF; write the date and what they said under the
  sheet in `storyboard.md` and set its panels to `approved`.
- **No clip, no motion prompt sent to a tool, no shoot, before its panel (and its key frame, when
  it has one) is `approved`.** Asked to go ahead without approval, say what is still open.
- A change after approval sends the panel back to `draft` with a new sheet version (`-v2`); its
  clip waits until it is approved again.
- Approved panels go on to the skill `video-prompts` (generated clips) or `promo-video` (the edit).

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | `storyboard.md`: the locks block and one row per panel from the script, the word budgets per panel; no work in the apps | the shot table and the sum of the durations | the durations add up to the cut; one action per panel; every panel has a picture source |
| `rough-sheets` | the sheets in FigCraft (or VectorCraft) with rough frames, sketches or the user's photos, exported as PNG per sheet and one PDF | the sheet PNGs | order, framing, camera moves and pace approved, or the notes written into `storyboard.md` |
| `key-frames` | the key-frame prompts in `prompts.md`, sheet by sheet; the user's generated frames checked and placed in their panels | each sheet with its key frames, zoomed in on faces, hands and the product | every key frame passes the consistency checks and is approved |
| `finals` | the approved sheets as PNG and PDF, `storyboard.md` with every panel `approved`, the FigCraft file saved, the hand-over to `video-prompts` or `promo-video` | the final PDF | the whole checklist passes; names as in Deliver |

## Checklist

- [ ] Every shot of the script is a row in `storyboard.md`; the durations add up to the cut.
- [ ] One primary action per panel; at most five panels per sheet; generated shots 2–3 s.
- [ ] No two neighboring panels from the same camera position; a mix of distances.
- [ ] State runs one way; nothing appears without arriving; what leaves is gone for good.
- [ ] Hands counted in every panel; the product on its reference side, at its real size.
- [ ] Every line of speech within about 2.5 words a second (never over 3), cut at phrase breaks,
      on the panel that shows what it says.
- [ ] Every panel has a picture source; no stock standing in for the user's person or product.
- [ ] Key frames: the same references in the same order on every sheet, the locks word for word,
      no generated text or logo, no generated errors left (hands, faces, label).
- [ ] Shot data under every panel, readable in the PDF; sheets numbered, panels numbered.
- [ ] Every panel `approved` before its clip is made, with the date and the user's words.

## Deliver

- `<project>_storyboard.figcraft` (or `.vectorcraft`) and `storyboard.md` in the session's folder.
- `storyboard/<project>_sheet-01-v1.png` … and `storyboard/<project>_storyboard-v1.pdf`; new
  versions `-v2`, never over an older file.
- `prompts.md` with every key-frame prompt, the tool and model, and the chosen frame per panel.

## At the end

A table: sheet, panels, length, picture sources, status. Then what the user approved and what is
still open, which references carry the person and the product, which material came from the user
and which from the web (with sources), and the next step: the motion prompts (`video-prompts`) for
the approved panels, or the edit (`promo-video`).

Parts adapted from superCMO-skills by SupercmoHQ (Apache 2.0; the license is in NOTICE.md next to this file).
