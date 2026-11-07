# Apps: what they read and write, and the ways between them

Formats are those of the installed versions as `docs/APPS.md` describes them; check the exact
command and its parameters with `app_commands` (a filter such as `"export save"`) first.

## What each app reads and writes

| app | opens / places | exports | text and fonts |
|---|---|---|---|
| VectorCraft | SVG, PDF, AI, EPS, images | SVG, PDF, PNG, JPEG | its font list; check missing fonts after setting |
| PhotoCraft | PSD, PNG, JPEG, TIFF, raw | PNG, JPEG, PSD, TIFF | type layers; read the warnings |
| LightCraft | raw and JPEG into a library | JPEG, TIFF, PNG | no fonts (watermark images only) |
| DesignCraft | its documents, IDML, images, PDF placed | PDF, EPUB, IDML, HTML, PNG, JPEG | no list of installed fonts; check `font.list` |
| FigCraft | `.fig`-style files, SVG, images | PNG, SVG, PDF | its font list |
| EffectCraft | images, video, audio, Lottie | MP4/MOV renders, PNG frames, Lottie | its font list |
| FilmCraft | video, audio, images | MP4, audio, PNG frames; burned-in captions | its font list |
| SoundCraft | WAV, AIFF, FLAC, MP3, MIDI, video | WAV, AIFF, FLAC (the mix or stems) | none |
| DeckCraft | `.deckcraft`, PPTX; places images (SVG too), video, audio, other decks' slides | PPTX, PDF, PNG/JPEG per slide, GIF | bundled families only; `missingFonts` after opening |
| GridCraft | XLSX, XLS, ODS, CSV, TSV, JSON; places PNG/JPEG | XLSX, CSV, TSV, HTML, PDF — **no chart or sheet images** | any name; its PDF uses only Helvetica/Times/Courier |
| WordCraft | DOCX, DOC, ODT, RTF, HTML, MD, TXT; places images (**no SVG**) | DOCX, PDF, PNG of a page, ODT, RTF, HTML, MD, TXT | `font.list {all: true}`; set fonts in the styles |
| PdfCraft | PDF; images and text turned into pages | PDF, PNG/JPEG/TIFF per page, DOCX, PPTX, HTML, RTF, MD | new text only Helvetica/Times/Courier and Western European letters |
| CADCraft | DXF, DWG, SVG; images attached | PDF, DXF, DWG, SVG, PNG (**no JPEG**) | text styles; a missing font is accepted silently: check `trueType` |
| SolidCraft | `.sc`, STEP, IGES, STL, OBJ, 3MF, glTF, DXF, SVG | STEP, STL, 3MF, OBJ, DXF of a sketch, renders (PNG) — **no PDF/SVG** | `sketch.text` with an installed font or a font file |
| TextureCraft | meshes (GLB, glTF, FBX, OBJ, USD, STL), images, materials | GLB, USDZ, OBJ, USD with textures; texture maps (PNG, EXR, …) | `text.fonts`, text drawn into an image and placed as a decal |
| MaterialCraft | `.sbs`, images and SVG | texture maps (PNG, EXR, …), `.mcmat` | a built-in stroke font only |

## The usual ways between apps

- **Logo into anything**: VectorCraft SVG (or PNG for WordCraft and GridCraft, which take no SVG).
- **Numbers into a deck or a report**: the numbers from GridCraft (CSV or a read of the cells) go into a
  chart made in DeckCraft or WordCraft (`insert.chart`); GridCraft cannot export a chart as a picture.
- **Deck or document to a final PDF**: DeckCraft or WordCraft export a PDF into the task folder, then
  PdfCraft combines, orders, adds bookmarks and checks it.
- **Print layout**: DesignCraft exports the press PDF; PdfCraft checks pages and fonts.
- **Product in 3D**: SolidCraft model → STL/OBJ/GLB → TextureCraft (with a MaterialCraft `.mcmat`
  material) → GLB/USDZ for the web and AR, or renders as PNG → PhotoCraft for the ad image.
- **Drawing for a printer or a workshop**: CADCraft (or SolidCraft's sketch DXF) → PDF and DXF.
- **Video**: images from PhotoCraft/VectorCraft, motion from EffectCraft, the edit in FilmCraft, music
  from SoundCraft.
- `transfer` does these in one call where both apps have a window; otherwise export to the task
  folder and open or place the file in the next app.
