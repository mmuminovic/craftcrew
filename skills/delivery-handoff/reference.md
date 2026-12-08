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

## Video: check before hand-over

Run this on every exported video file, not on the project: FilmCraft `sequence.inspect`, the
reply of the export, and frames with `file.exportFrame`.

- **Frame:** the pixel size, shape, frame rate and length the target asks for (to the frame for
  a fixed slot). Sizes: skill `social-formats`.
- **First and last frame**, exported and looked at: no black frame, no flash, no frame of
  another shot; the last one is the intended one.
- **Sound:** there where it is needed, absent where the target is silent; no clipping; about
  −14 LUFS for social and the web, −23 LUFS or −24 LKFS for broadcast; stereo, 48 kHz; the voice
  clear above the music.
- **Words:** every name, price, date and address on screen checked against the brief; a legal
  line on screen for its reading time; captions matching what is said, inside the caption band
  (skill `captions`).
- **Brand:** the right logo version and colors (`brand.json`); no placeholder picture or text
  left.
- **Safe zones** of each placement; nothing that matters under the platform's buttons.
- **File:** the codec and bitrate the target asks for; under the platform's size limit; it
  opens and plays again after the export, and a frame of the export has the same colors as the
  same frame in the app.
- **Versions:** with captions, without captions and without any text are separate files, each
  flagged in its name; no older version in the delivery folder.

How the film itself is judged (hook, pacing, the end hold, reading time): skill
`creative-review`.

## Video names and what goes with a video

The name pattern above, with the length before the size as the video skills write it, and a
flag at the end when there are several versions:
`acme_launch-ad_reel_15s_1080x1920_v2_captioned.mp4`. Flags: `captioned` (captions burned in),
`clean` (no captions), `textless` (no text at all, for another language), `broadcast`.

With each video go a poster frame under the same name (`.png`), the caption side file
`<the video's name>.<language>.srt` when it has speech, and, when asked, the stems (voice,
music and effects as WAV) and the project file in `01_source/`.
