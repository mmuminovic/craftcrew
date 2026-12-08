---
name: product-scenes
description: Generated product photography around the user's real product in ten modes (studio, hero, lifestyle, flat lay, floating, close-up, on-model, seasonal, infographic, creative) - per frame the composition, light, props and camera; prompts in prompts.md for the user's own AI image tool (such as ArtCraft) with the real product photo as the reference; the takes judged, the real packshot and label composited and matched in PhotoCraft so the product is never redrawn, callouts and text set in the apps, and a consistent set cropped per channel. Use it when the user wants product scenes, lifestyle, hero, flat lay, floating, seasonal, on-model or infographic images of their product without a photo shoot. Real photos to develop, match or put on white are product-photo; a 3D model is product-3d.
---

# Product scenes

The user's real product in scenes nobody photographed. The pictures come from an AI image tool
the user brings (such as ArtCraft); CraftCrew does not make them. Your work: pick the mode and the
look of every frame, write the prompts into `prompts.md`, judge the takes the user brings back,
and finish them in PhotoCraft with **the real product put back into every scene**, so its shape,
color and label are the photo's, never the generator's. Each mode: [modes.md](modes.md). Light,
shadow, material, the fixed prompt blocks and compositing: [craft.md](craft.md).

## This skill or another

| The job | Skill |
|---|---|
| real photos of the product: develop, match, clean, white background, crops per channel | `product-photo` |
| the real product placed into a generated scene (any mode below) | this one |
| no photo at all: a packshot from a 3D model | `product-3d` |
| a finished ad with headline, offer and CTA | `ad-creative`, then `graphic-design` (this skill can make its key visual) |

- **`product-photo` comes first** when the source photo needs work (a RAW to develop, a color to
  match, dust, a background to clear): its true-color, cleaned photo is this skill's reference.
- **The shop's white packshots stay real photos** (`product-photo`): a generated studio frame is
  for social, campaign and brand pages, never the product page or a marketplace listing, where the
  buyer must get exactly what they see.

## Material

Shared rules: skill `craftcrew-basics` › Material, references and quick questions.

- **Required: a photo of the real product**, sharp, in its true color, ideally several angles
  (front, three-quarter, top; the underside for a floating frame; the label or texture up close
  for a close-up). With none and this message may ask: a `files` question (`why`: "the scenes can
  show your real product only if I have a photo of it; the generator never invents it"). Without
  one: write no prompts that invent the product; offer `product-3d` instead.
- **Worth asking for:** the label or packaging artwork as a flat file (the cleanest label to
  composite), where the frames run, who buys it, `brand.json` (skill `brand-kit`), a picture whose
  look the user likes, and for on-model frames photos of their model with a release.
- **The tool is the user's.** Note which tool and model they use; if they have none, a free stock
  background (`fetch_file` with source and license) with the real product composited by the same
  step 6 replaces the generated scene.
- Never stock, a look-alike or a generated product standing in for the real one.

## Rules for every frame

- **The product is the photo.** The generator draws a stand-in from the reference; in the finish
  the real cut-out goes over it (step 6). Shape, proportions, color, label and printing never come
  from the generator.
- **The prompt does not describe the product**: the reference carries it. Words go only to what
  the photo cannot show: the angle, the state, the underside, the action. Never write out the
  label's text: spelled out, it gets redrawn and comes back warped.
- **No text in a generated picture**: no headline, price, logo, badge or callout. They are set in
  PhotoCraft or FigCraft afterwards, in the brand's fonts (skill `typography`).
- **The product keeps its state**: closed stays closed, full stays full, unless the user asks for
  it open (craft.md › The product's state).
- **One look per set**, written once and pasted unchanged into every prompt; the same reference,
  the same tool and the same model for every frame of the set.
- **No names in prompts**: no photographer, publication or rival brand; the look is described in
  physical terms. No real person's face without a release.
- **Claims are the brand's**: a number or a promise on an infographic comes from the user.
- The takes are the user's files: never write over them; work on a master copy.

## Steps

Check every command and its parameters with `app_commands` for the installed version first (the
names below are examples; they change between versions).

1. **Brief.** Product, buyer, channels and their sizes (skill `social-formats`), how many frames.
   For each frame one sentence: what it argues (it is light, it pours cleanly, it is a gift). Then
   its mode from [modes.md](modes.md) › Choosing the mode. Frames in a set differ in argument, not
   only in angle; a sequence (a carousel, a launch drop) is ordered first: what stops the scroll,
   what carries the middle, what the last frame leaves.
2. **Read the product from the photo**, not from its name: form and proportions, what opens or
   moves and its state, each surface's material and how it takes light (craft.md › Material), how
   a person really uses it, which details must stay identical, and **which angles you have photos
   of**. Write these notes at the top of `prompts.md`. Each frame's camera angle is one you have a
   real photo of: the composite can only put back an angle that exists.
3. **The cut-out (PhotoCraft).** Open the best photo for each angle (`app.open` with `path`),
   `select.subject`, check the edge (`select.refineEdge`; glass and hair need the most care), make
   it a mask (`layer.layerMask.revealSelection`), save `<product>_cutout_<angle>.psd` and a PNG
   with transparency (`app.save` with `path`). It is both the reference for the tool and the
   layer you composite later.
4. **The look and the prompts.** Write the set's look once (craft.md › One look per set). Then per
   frame in `prompts.md`: id, mode, channel, aspect ratio, which images to attach and in which
   order (Image 1 = the cut-out, Image 2 = the label close-up…), and the prompt in English, in
   this order: the fidelity block, the mode's fields from [modes.md](modes.md), the set's look,
   the quality line, the avoid block (craft.md › Fixed blocks). Generate at the largest crop the
   frame needs, with room around the product, so a crop never has to invent. Ask for 2–4 takes
   per frame, named by frame id, in the material folder. Then tell the user what to run and wait.
5. **Judge the takes.** Open each in PhotoCraft and `app_screenshot` it whole and zoomed on the
   product, hands and edges. Per take: does the generated product sit where the real one can go
   (angle, size, perspective); light direction and shadows match the look; a contact shadow;
   the frame's argument reads at phone size; no generated errors (craft.md › Judging a take).
   Keep the best per frame and note in `prompts.md` which take and why. When none works, say what
   is wrong and change one thing in the prompt; never ask for more takes without a reason.
6. **Composite the real product (PhotoCraft)**, per chosen take (craft.md › Compositing):
   - open the take and save it at once as the master `<product>_<frame>_master.psd`;
   - bring the cut-out in over the generated product: `app.open` the cut-out PNG (it opens as a
     document of its own), `layer.copyToDocument` with `document` (the master's index), `source`
     (the cut-out's) and `center` or `at`, then close the cut-out's document (skill
     `craftcrew-basics` › Placing an image into PhotoCraft; the Place commands are refused under
     automation). Line it up with the layer at half opacity or in Difference (`layer.setProps`
     with `opacity` 0–1, `blend`);
     scale, rotate and move it. A few degrees of perspective may be fixed on the whole object
     (`edit.perspectiveWarp`); a bigger difference needs another photo or another take;
   - remove what shows of the generated product around it: select that area, expand it a few
     pixels, `edit.fill` with `contents: "contentAware"` on the take's layer;
   - match the light, not the color: clipped adjustment layers on the product
     (`layer.createClippingMask`) for brightness, contrast and the light's direction; the
     product's own hue stays the photo's (compare with the original side by side);
   - shadows and edges: a contact shadow where it touches, a cast shadow that follows the scene's
     key, a reflection on a gloss surface, no halo, the take's grain on the product;
   - garments and anything that bends on a body: see [modes.md](modes.md) › On-model;
   - check it beside the original photo at the same size: silhouette, color and label read the
     same.
7. **Text and callouts**, only on frames that carry them (infographic, an ad's key visual): set in
   PhotoCraft (`type.create`; leader lines with `shape.create`, `kind: "line"`) or laid out in
   FigCraft (skill `graphic-design`). Fonts from the skill `typography`; check them with
   `type.fonts`. The copy comes from the user or `ad-creative`. Rules: [modes.md](modes.md) ›
   Infographic.
8. **The set and the crops.** Look at all frames together (a contact sheet, or one FigCraft frame
   with all of them): the same light direction, temperature, grade and product size per channel;
   the same adjustment layers copied across the set. Then a document per channel and format,
   **re-laid out, never stretched**: `image.crop` with `targetWidth` and `targetHeight`, missing
   background extended with `image.canvasSize` then content-aware fill (or the tool's
   outpainting). Resample once. Masters as `.psd`, PNG from PhotoCraft; JPEG finals for the user to
   hand on through LightCraft as in `product-photo` (PhotoCraft's JPEG is 4:2:0). Text inside the
   safe zones (`social-formats`).

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the frame list: argument, mode, channel and angle per frame; the product notes; no app work | the frame list and the set's look in a few lines | every frame has a mode and an angle there is a real photo of |
| `prompts` | the cut-outs and `prompts.md` with every frame's prompt, attachments and aspect ratio | `prompts.md` | the user has run the prompts and the takes are in the material folder |
| `takes` | the takes judged, the chosen one per frame noted in `prompts.md` | a contact sheet of the chosen takes, with the rejected ones and why | every frame has a usable take, or a changed prompt the user agreed to |
| `composite` | the real product composited and matched in every chosen take, layered masters | each master beside the original product photo, zoomed on the product | silhouette, color and label match the photo; no halo, shadows follow the light |
| `finals` | text and callouts where planned, every crop per channel at its exact size, a contact sheet of the set | the final contact sheet | the checklist passes |

## Names

- Masters: `<product>_<frame>_master.psd`; cut-outs `<product>_cutout_<angle>.psd`.
- Finals: `<product>_<mode>_<channel>_<w>x<h>_<nn>.<ext>`, e.g.
  `bottle_lifestyle_instagram-feed_1080x1350_01.jpg`; new versions `-v2`, never over a file.
- `prompts.md`: the product notes, the set's look, then per frame its prompt, attachments, the
  takes and the chosen one.

## Checklist

- [ ] Every frame's product is the real cut-out: silhouette, proportions, color and label match
      the original photo side by side; no generated lettering anywhere.
- [ ] The product keeps its state; it is the subject of every frame (the brightest or sharpest
      thing, or where the light falls).
- [ ] Contact shadow present; every shadow falls away from the scene's key; no halo or pasted
      edge; the product has the take's grain and sharpness.
- [ ] Generated errors fixed or the take rejected: hands, fingers, faces, melted or doubled
      objects, fake letters on props.
- [ ] One look across the set: light direction, temperature, grade, camera height.
- [ ] Text and callouts set in the apps, in the planned fonts (no fallback font), claims from
      the user, readable at phone size, inside the safe zones.
- [ ] Every crop its exact size (read with `image_info`), re-laid out, nothing stretched;
      resampled once.
- [ ] The takes and the original photos untouched; every result in the session's folder.

## At the end

A table: frame, mode, argument, channel, size, file, take used. Then the tool and model the user
ran, what you changed in the prompts between takes, what you fixed in the composite (a perspective
nudge, a rebuilt shadow, a recolored garment), which frames show a generated shape (on-model), and
any stock with its source and license. Then what material would make the next set better (a
photo at another angle, the label artwork, the user's own location).

Parts adapted from superCMO-skills by SupercmoHQ (Apache 2.0; the license is in NOTICE.md next to this file).
