---
name: product-3d
description: Make a product in 3D and the pictures of it - a model in SolidCraft (from a sketch or the user's STEP/STL), a material in MaterialCraft, labels, logos and paint in TextureCraft, renders (hero, three-quarter, detail, a clean or transparent background), finished in PhotoCraft - and hand over PNG renders, GLB/USDZ for the web and AR, and STEP/STL when it will be made. Use it when the user asks for a 3D product shot, a mockup of a bottle, box, can or device, a packshot without a photo shoot, an AR or web 3D model, or a model to print.
---

# Product in 3D

A 3D packshot sells when it looks like a photo of the real thing: true proportions, a believable
material, the logo sharp and in the right place, light that shows the shape.

## Steps

1. **The brief and the real measures.** The product, its size in mm, its materials and colours,
   the label or print, the shots needed and where they go (skill `social-formats` for sizes). The
   brand (skill `brand-kit`): logo as SVG or PNG, colours. A user's CAD or mesh file (STEP, STL,
   OBJ, GLB) is used as it is rather than modelled again.
   **What makes it true** (shared rules: skill `craftcrew-basics` › Material, references and
   quick questions): photos of the real product from the front and the side, its measures, the
   label art as a flat file (PDF, SVG or a large PNG), the logo. When this message may ask and
   they are missing, ask in the quick quiz: photos and label as `files`, the measures as `text`,
   and the look as a `choice` when it is open (clean studio white, a lifestyle scene, a dark
   premium set). Without them: look up the product (or the standard size of its kind: a 330 ml
   can, a 50 ml dropper bottle) on the web, note the source of every measure, and model from
   photos of it you only look at; a free HDRI or texture (Poly Haven, CC0) may be downloaded
   with `fetch_file`. Say which measures are estimated.
2. **Model in SolidCraft** (`app_commands` with `"sketch solid"` for the parameters; build in few
   steps and check each): `sketch.create {plane}`, profile with `sketch.line`,
   `sketch.circle.center`, `sketch.rectangle.rounded`, `sketch.finish`; then `solid.revolve` (a
   bottle, a jar, a can), `solid.extrude` (a box, a device), `solid.fillet`, `solid.shell` for a
   container; embossed text with `sketch.text` and `solid.emboss`. A file the user gives:
   `doc.open {path}` (STEP, IGES, STL, OBJ, 3MF). Check the size with its `measure` tool or
   `app_inspect` against the brief. Save `file.save_as` → `<project>_model_v1.sc`; export the mesh
   with `file.export {path, format: "obj"}` (or `stl`, `3mf`; `step` for manufacturing).
3. **Material in MaterialCraft** when the surface is more than a flat colour (brushed metal,
   frosted glass, wood, fabric, paper): `file.newPackage` + `file.new {template: "pbr"}`, nodes with
   `graph.node.add` and `graph.node.param`, then `file.exportMaterial {path}` → `.mcmat`.
4. **Paint and label in TextureCraft:** `file.new {mesh: <the exported OBJ/GLB>}` (or
   `project.new` for a stand-in shape), the material with `material.load {path}` (`.mcmat`) or a
   fill layer `layer.add.fill`; the logo and label art with `resource.import {path}` and
   `layer.add.decal {image}` (or `layer.add.image`); text with `resource.text {text, font}` → decal
   (skill `typography`; `text.fonts` lists them). Save `file.saveAs` → `<project>_textured_v1.tcraft`.
5. **Renders:** TextureCraft's viewport (`viewport.screenshot` in the window, `viewport_render`
   headless) or SolidCraft's render workspace (`render.camera.set`, `render.environment.set`,
   `render.stage.backdrop`, `render.start` → `render.status` → `render.export {path, overwrite:
   false}`). Shots from [reference.md](reference.md): hero (front, slightly above), three-quarter,
   detail of the label, top or back when it matters; the same light and background on all.
6. **Finish in PhotoCraft:** open the render, background (clean colour, gradient or the user's
   scene), a soft contact shadow, the crop for each format; export PNG (with transparency when
   asked) and JPEG. For the web and AR: TextureCraft `file.exportMesh {path, format: "glb"}` and
   `"usdz"` (iOS), within the size for where it goes ([reference.md](reference.md) › GLB sizes).
7. **Hand over:** `<project>_render_<shot>_<w>x<h>.png`, `<project>_model.glb` / `.usdz`, and the
   source files (`.sc`, `.tcraft`, `.mcmat`); STEP/STL only when it will be made or printed.

Never use SolidCraft's `file.open_in_easyprint` (it uploads the model to Printables),
`file.send_to_slicer` or its agent chat unless the user asked for exactly that.

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `brief` | the measures with their sources, the materials, the label art and the shot list; no work in the apps | the measures and the shot list | every measure has a source or is marked as estimated |
| `model` | the model in SolidCraft (`.sc`) and its mesh | an `app_screenshot` from the front and the side, with the measures | within 1 mm of the brief |
| `look` | the material (MaterialCraft) and the label (TextureCraft) on the mesh | one quick viewport render of the hero shot | the logo sharp, on the right face, the right way up; the material reads as real |
| `renders` | every shot rendered with one light, lens and background | the renders side by side at small size | the same light on every shot; nothing floats |
| `finals` | finished in PhotoCraft, crops per format, GLB / USDZ, the source files | the final PNGs | the checklist passes |

## Checklist

- [ ] Measures match the brief (height, width, diameter within 1 mm); proportions look right next
      to a known object.
- [ ] The logo and the label are sharp, not stretched, on the right face and the right way up.
- [ ] Every shot has the same light, background and lens; nothing floats (a contact shadow).
- [ ] Material reads as the real one (metal reflects, glass shows thickness, paper is matte).
- [ ] Sizes and crops per format; PNG with transparency where asked; the GLB within the
      size for where it goes (reference › GLB sizes), its size written down.
- [ ] Source files kept with versions; no file written over.

## At the end

The shots with their paths and sizes, the 3D files, the source files, what was modelled versus
taken from the user, and anything that did not work.
