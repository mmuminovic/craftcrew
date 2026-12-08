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

## Groups under `deliverables/`

| job | groups |
|---|---|
| campaign, social set | one per platform or channel: `instagram/`, `tiktok/`, `youtube/`, `linkedin/`, `app-store/`, `web/` |
| campaign in waves or weeks | the wave or week first, then the channel: `launch/instagram/`, `week-2/linkedin/` |
| brand, print, documents | one per use: `print/`, `web/`, `presentation/`, `documents/`, `3d/` |
| the brief or the template names its own | those, as written |

## Name pattern

`<project>_<item>_<size>.<ext>` — lowercase, hyphens inside a part, underscores between parts.
The item says what it is and, for a platform, where it goes (`instagram-reel`, `launch-ad_story`,
`brochure`); a video carries its length before the size (`_15s_1080x1920`). Sizes as `1080x1920`,
`a4`, `16x9`. A version is `-v<N>` at the end and only goes up; an older version is never written
over.

## The README

1. Project, date, who made it.
2. The folders and what is in each.
3. One row per deliverable: group, item, file, size, length, notes.
4. Fonts used (family and style per role) and whether the receiver needs to install or license
   them.
5. What is missing or open.
