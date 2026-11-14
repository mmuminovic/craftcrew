---
name: Ramadan / Islamic event poster (iftar, mevlud, talk)
category: Posters & print
description: Community iftar, a jamaat's Ramadan program, mevlud, talk or charity drive — dignified and warm, dates from the official calendar, Arabic text only from a real verified file, never generated.
skills: graphic-design, typography, brand-kit, pdf-delivery
plan_first: false
---
Make a poster for {{EVENT_NAME}} ({{ORGANIZER}}): {{EVENT_TYPE}} (e.g. a community iftar), {{DATE}} ({{HIJRI_DATE}}), {{LOCATION}}. Dignified, warm and clear; no kitsch.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` organizer's logo, fonts/ (a Latin font + if needed a licensed Arabic font: {{ARABIC_FONT}})
- `info.txt` name, date (Gregorian and Hijri, checked against the official calendar), time (e.g. "iftar at {{TIME}}" — the maghrib time for that day and city from the official prayer timetable), venue, registration/donation {{URL}} or {{PHONE}}, who is welcome
- `calligraphy/` (optional) a REAL calligraphy file (SVG/PDF) from a calligrapher or from a source with permission, or the exact text (ayah/dua) checked by someone who knows Arabic

Colors: {{COLORS}} (e.g. deep green #0F3D2E, gold #B08D3C, cream #F4EDE0).

=== RULES ===

- Arabic text and calligraphy NEVER from the generator (it comes out as fake letters). Only a real file or the exact text set in an Arabic font, right to left, checked.
- No depiction of prophets, no faces in the key art; generic architecture (not a specific real mosque, except your own, from your own photo).
- An ayah or hadith only with its exact source (surah and ayah / collection), checked.
- Dates and prayer times only from your community's official calendar for that city.

=== FORMAT ===

A3 297×420 mm portrait, 3 mm bleed, 10 mm safe zone, 300 ppi; 500×700 mm for the mosque notice board (5 mm bleed). Digital 1080×1350 and 1080×1920 (zone x 180–900, y 250–1420). CMYK; gold as a process color (or spot/hot-foil gold if the printer offers it — on a separate layer).

=== HIERARCHY (A3) ===

1. Event name: 90–120 pt. 2. Date + time: 48–60 pt (Hijri date smaller, 28–32 pt).
3. Venue: 28–32 pt. 4. A short invitation (1 sentence): 20–24 pt.
5. Calligraphy/ayah (if any): above the title, moderate size, with translation and source at 12–14 pt.
6. Registration/donation + organizer's logo at the bottom.

Ornament (VectorCraft): one geometric motif (eight-pointed star, lattice) as a frame or band, thin, in gold; never over text.

=== DELIVERY ===

1. prompts.md for the key art (if I want one) — stop.
2. {{EVENT_NAME}}_poster_A3.dcraft, _A3_print.pdf, _500x700_print.pdf, _instagram_1080x1350.png, _story_1080x1920.png.
3. A checklist: date, Hijri date, time, source of the ayah — for me to confirm before printing.

=== CHECK ===

font.list with no missing, and the Arabic font in particular: zoom into the Arabic text and compare it with the source file (joined letters, harakat, direction). Check every date and time against info.txt. Preview at 10 cm: name and date legible.

### AI generator prompt

*Atmosphere with no people and no lettering:*

```text
Vertical 3:4 photograph for an event poster.
Scene: a quiet stone courtyard of a traditional Ottoman-style mosque complex at dusk, seen through a row of three plain stone arches; a low marble fountain in the courtyard center; warm lanterns glowing under the arches; no people, no writing, no specific recognizable building.
Composition: the arches frame the lower 60% of the image, the fountain slightly right of center; the upper 40% is the smooth deep blue dusk sky above the courtyard wall, calm and even, carrying the event title later.
Light: the last cool 8000 K blue light of dusk in the sky; warm 2400 K lantern light pooling on the stone floor and the inner faces of the arches; the fountain's water catching a few warm highlights.
Camera: 35 mm lens look, verticals straight, f/8, everything sharp, low noise.
Mood: calm, reverent, welcoming. Palette: deep dusk blue, warm lantern gold, pale limestone.
Professional architectural photograph, photorealistic, natural contrast.
Avoid: any text, letters, Arabic script, calligraphy, inscriptions, numbers, logos, signs or watermarks; people or faces; minarets of a recognizable real mosque; oversaturated sky; HDR halos; melted or doubled arches.
```

## Going further

- A photo of your own mosque or venue (with the jamaat's permission) is better than any generated one.
- Have the imam, or someone who knows Arabic, confirm every Arabic line before printing.
- For a series (the weekly Ramadan program), build one system with a changing date (see prompt 19).
