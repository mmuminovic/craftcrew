# Delivery: which format for which use

| use | format | from |
|---|---|---|
| print (brochure, poster, packaging) | PDF with bleed and embedded fonts; dieline as PDF + DXF | DesignCraft, VectorCraft, CADCraft; checked in PdfCraft |
| logo and brand marks | SVG + PDF (vector), PNG at 1×/2×/4× with transparency | VectorCraft |
| web and social pictures | PNG (graphics, text), JPEG (photos) at the platform's sizes | PhotoCraft, FigCraft, VectorCraft |
| video | MP4 (H.264), a poster frame PNG, captions burned in or SRT | FilmCraft, EffectCraft |
| music and sound | WAV 48 kHz 24-bit; a compressed copy only if asked | SoundCraft |
| presentation | PPTX (editable) + PDF (to read); PNG per slide for posts | DeckCraft |
| document | DOCX (editable) + PDF | WordCraft |
| data | XLSX + CSV (raw values) + PDF (to read) | GridCraft |
| drawing | PDF at a stated scale + DXF (+ DWG) | CADCraft |
| 3D | GLB (web), USDZ (iOS AR), PNG renders; STEP/STL only for making it | SolidCraft, TextureCraft |
| UI design | PNG per screen, the FigCraft file | FigCraft |

## Name pattern

`<project>_<item>_<variant>_<size>_v<N>.<ext>` — lowercase, hyphens inside a part, underscores
between parts. Sizes as `1080x1920`, `a4`, `16x9`. The version only goes up.

## The README

1. Project, date, who made it.
2. The folders and what is in each.
3. One line per deliverable: file, use, size.
4. Fonts used and whether the client needs to install or license them.
5. Open points.
