# Product in 3D: shots, light, materials and the chain of formats

## Shots

| shot | camera | use |
|---|---|---|
| hero | front, 5–15° above, a long lens look (narrow field of view) | the main ad, the shop's first picture |
| three-quarter | 30–45° to the side, 10–20° above | shows depth and the side; second picture |
| detail | close on the label, the cap, a texture | proof of quality |
| top / back | straight on | the nutrition panel, ports, a lid |
| in context | the product placed in the user's photo (PhotoCraft) | social, lifestyle |

Shop pictures: a square 2000 × 2000 px on white or very light grey, the product filling 80–85%.
Social sizes: skill `social-formats`.

## Light

- Three lights: a big soft key at 45° above, a fill on the other side at a third of its power, a rim
  behind to separate the edge. A studio environment (`render.environment.set`) gives reflections to
  metal and glass.
- A contact shadow under the product on a flat backdrop (`render.stage.backdrop` or in PhotoCraft).

## Materials (MaterialCraft PBR values to start from)

| material | base colour | roughness | metallic |
|---|---|---|---|
| polished metal | the metal's colour | 0.1–0.2 | 1 |
| brushed aluminium | light grey | 0.3–0.4 + a directional scratch pattern | 1 |
| glossy plastic | the colour | 0.2–0.3 | 0 |
| matte plastic | the colour | 0.6–0.8 | 0 |
| paper / cardboard | the colour | 0.8–0.9 | 0 |
| glass | near white, transparent | 0.0–0.05 | 0 |
| wood | a wood texture | 0.5–0.7 | 0 |

## The chain of formats

SolidCraft `.sc` → `file.export` OBJ / STL / 3MF (mesh), STEP (manufacturing)
→ TextureCraft `file.new {mesh}` → `.tcraft` → `file.exportMesh` GLB / USDZ / OBJ, `file.exportTextures` maps
MaterialCraft `.sbs` → `file.exportMaterial` `.mcmat` → TextureCraft `material.load`
Renders (PNG) → PhotoCraft → PNG / JPEG per format.

Headless sessions of TextureCraft and MaterialCraft take paths relative to the task folder only.

## GLB sizes

| Where the model goes | File | Triangles | Largest texture |
|---|---|---|---|
| a phone's browser, an AR preview | up to 2 MB | up to 50,000 | 1024 px |
| one product on a web page that loads much else | up to 1 MB | up to 30,000 | 1024 px |
| a desktop web page or a viewer | up to 5 MB | up to 200,000 | 2048 px |
| an app, or a hand-over for further work | up to 20 MB | up to 500,000 | 4096 px |

- **Textures weigh the most.** The project's `resolution` in TextureCraft (`file.new`,
  `project.new`) decides the size of the maps: choose it for the target before painting, or
  make a smaller copy of the project for the web export. Maps exported next to the model
  (`file.exportTextures`) take `size`.
- **Triangles come from the mesh SolidCraft exports.** For the web use a coarser export (look
  for the quality or tolerance parameter of `file.export` with `app_commands`); fillets,
  embossed text and threads cost the most, and a detail nobody will see may go.
- The craft apps have no tool that compresses a finished GLB. When the file is still over its
  size, write the measured size and what would bring it down; never say that it fits.
- Write the GLB's size in MB and the row it was made for into the summary.
