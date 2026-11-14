---
name: App download poster with QR code
category: Posters & print
description: Promote an app in a physical space (mosque, gym, café, school, fair) so people scan and install — real app screen in a phone, one benefit, a tested QR to a smart store link, A3 plus A4 table stand.
skills: graphic-design, typography, brand-kit, ui-screens
plan_first: false
---
Make a download poster for the app {{APP}} ({{BRAND}}): a real app screen in a phone, one benefit, a QR code that leads to the download. An A3 poster + an A4 for a table stand.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `screenshots/` REAL screenshots of the app (e.g. 1206×2622), clean status bar; the most important screen: {{MAIN_SCREEN}}
- `brand/` app-icon.png, logo, brand.json, fonts/
- `info.txt` name, one benefit {{BENEFIT}} (e.g. "Prayer times and qibla wherever you are"), free or {{PRICE}}, platforms ({{PLATFORMS}}), download link {{URL}} (one link that sends each phone to the right store), a UTM parameter for this poster
- `badges/` (optional) the official app store badges as the original files from their marketing pages, unaltered. If there are none: the text "Free on {{PLATFORMS}}" (exactly the platforms where it exists).

Colors: {{COLORS}}. Font: {{FONT}}.

=== FORMAT ===

A3 297×420 mm portrait, 3 mm bleed, 10 mm safe zone, 300 ppi (the screenshot in the phone must be sharp: place it at at least 300 ppi at the size it is shown). A4 210×297 mm for the table stand. Story 1080×1920 px.

=== LAYOUT (A3) ===

- Phone with the real screen: ~50% of the height, right or center (PhotoCraft: the screenshot in a generic phone frame with rounded corners, or on the phone screen from a generated scene — the screen is always replaced with the real screenshot).
- Headline = the benefit, 3–7 words, 72–96 pt.
- QR code: 50×50 mm on A3 (rule: QR side ≥ scanning distance / 10; 35×35 mm on the A4 stand), dark modules on a light background, 4-module quiet zone, error correction M or Q, vector from VectorCraft; below it, 18–20 pt "Scan to download".
- App icon 25–30 mm + name, "Free" if true, the store badges (originals) or text.
- No invented ratings, download counts or "#1" unless they are real store data: {{RATING_AND_SOURCE}}.

=== DELIVERY ===

1. The phone composite with the real screen (.psd) and prompts.md if the scene is generated — stop.
2. {{APP}}_download_A3.dcraft, _A3_print.pdf, _A4_print.pdf, _story_1080x1920.png, qr_{{APP}}.svg
3. qr-test.md: link, UTM, tested on 2 phones (one on each of the two main mobile operating systems) from 1 m and 2 m, from a printed A4 proof.

=== CHECK ===

Scan the QR from the screen and from a home test print — it must open the exact link. The screenshot in the phone sharp at 100% (UI text legible). Headline legible on an 8 cm preview.

### AI generator prompt

*Hand holding a phone (the screen is replaced with the real screenshot):*

```text
Vertical 3:4 photograph for an app poster.
Scene: a relaxed adult hand holding a generic modern smartphone upright, seen from the front at a slight angle, in a calm home setting at evening; the phone's screen is a plain, uniform dark glass surface, switched off, with a faint reflection only at the top edge; the phone has no logos and no buttons visible on the front.
Composition: the hand and phone in the right half of the frame, the screen facing the camera squarely enough to be replaced by a flat image later, filling about 45% of the frame height; the left half is a softly out-of-focus warm beige wall, calm and even, carrying the headline later.
Light: soft warm lamp light from the left, 3200 K; a gentle cool fill from the right, 5500 K, so the hand reads naturally; no light hotspots on the screen.
Camera: 70 mm lens look, f/4, the phone's edges and the fingers sharp, the background soft.
Mood: calm, personal, everyday. Palette: warm beige, soft cream, skin tones, the phone in neutral graphite.
Professional commercial photograph, photorealistic, natural skin texture.
Avoid: any text, letters, numbers, icons, interface, logos or watermarks on the screen or anywhere else; a recognizable phone brand; warped fingers or wrong numbers of fingers; skin without pores; reflections that cover the screen.
```

## Going further

- One link that routes smartly to the right store, plus a UTM per location, tells you which poster works.
- The strongest screen is the one that shows the benefit at once (e.g. the countdown to the next prayer), not the home screen.
- A test print on A4 and a scan from 2 m before printing the whole run: mandatory.
