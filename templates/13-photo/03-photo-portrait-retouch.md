---
name: Portrait retouch (natural, for a profile or a team page)
category: Photo editing
description: A portrait cleaned up the way a careful photographer would - light and color right, temporary blemishes and stray hairs gone, skin still skin, the person unchanged - cropped for a profile picture and a web page, with a before/after board. For photos of real people who agreed to it.
skills: photo-edit
plan_first: false
---
Retouch the portrait in `{{MATERIAL_FOLDER}}` for `{{USE}}` so the person looks like themselves on a good day: nothing about who they are is changed. Use the photo-edit skill: light and color in LightCraft, then only the retouch the list calls for.

## Inputs

- `{{USE}}` — where the portrait goes: a profile picture, a team page, a press photo, a print (required; default when not said: a square profile picture and a web portrait).
- `{{RETOUCH_LEVEL}}` — how far to go, in the user's words (optional; default: light — temporary blemishes, stray hairs, shine, redness, tired eyes; never the shape of a face or body).
- `{{BACKGROUND}}` — keep it, clean it, or a plain color (optional; default: keep it, with distractions removed).
- `{{OUTPUT_SIZE}}` — the sizes asked (optional; default: 1080 × 1080 and 1600 × 2000).
- `{{SLUG}}` — the short name every file starts with (default: from the file name, without the person's full name unless the user uses it).
- Material in `{{MATERIAL_FOLDER}}`: the portrait at full size (RAW before JPEG); other frames of the same sitting only as a reference for skin tone.

## Deliverables

1. `brief.md` — the filled brief and the retouch list: every thing you will change and every thing you will leave, each with one reason.
2. `{{SLUG}}_master-v<n>.psd` — the retouch on its own layers over the developed photo.
3. `{{SLUG}}_profile_1080x1080.jpg` and `{{SLUG}}_web_1600x2000.jpg`, or the sizes of `{{OUTPUT_SIZE}}`, in sRGB.
4. `{{SLUG}}_before-after.pdf`.
5. `review.md` — the checks with their results and what was left alone on purpose.

## Work plan

1. Read the material and write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. When the material does not say the person agreed to the retouch, write it as MISSING and keep to the light level.
2. Look at the portrait whole and at 100 % and write the retouch list in two columns: temporary (a blemish, a scratch, a stray hair, lint, shine, redness, a crease in the clothes) and permanent (moles, scars, lines, freckles, the shape of everything). The permanent column stays unless `{{RETOUCH_LEVEL}}` names an item.
3. Keep the before; straighten; white balance on the eye's white or a neutral, then exposure for the face, then contrast. A named version.
4. Local light, with masks: the face a little brighter than the background, eyes lifted slightly, never whitened to paper. A named version.
5. Spots in LightCraft where a heal is enough; the rest in PhotoCraft on a retouch layer, each place found and proven before it is painted (photo-edit › Steps, step 7).
6. The background as `{{BACKGROUND}}` says; a cut-out only with the hair's edge checked at 200 %.
7. Crop each size from the master: eyes on the upper third, room above the head, the same framing in every size. Export from LightCraft.
8. Make the before/after board. Review against **Checks**, fix, write `review.md`.

## Craft rules

- The person is recognizable at once and would say "that is me": no slimmer face, larger eyes, changed nose, removed mole or smoothed age.
- Skin keeps its texture at 100 %: pores visible, no blur, no plastic shine. Less retouch is better than too much.
- Teeth and eyes at most as bright as the brightest skin highlight.
- Color from the photo: skin tones are matched to the reference frame, never shifted to a fashion.
- Real people only with their consent, and nothing that changes what they look like without their asking.

## Checks

- The result beside the original at the same size, then each at 100 % on the face: the same person, the same age, skin texture present everywhere.
- Every item of the permanent column is still there, unless the brief names it.
- No halo around the hair, no repeated skin patch, no hard edge of a mask on the face.
- Eyes level, the crop the same in every size, nothing cut at a joint.
- `image_info` on every final: the exact pixel size, sRGB, JPEG.
- The original file is unchanged.
