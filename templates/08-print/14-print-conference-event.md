---
name: Conference / professional event system
category: Posters & print
description: Conference, meetup, panel or training event — A2 poster, A4 programme from a CSV, speaker cards and a LinkedIn announcement, all in one visual system built from the theme. Confirmed speakers only.
skills: graphic-design, typography, brand-kit
plan_first: false
---
Make a poster for the conference {{EVENT_NAME}} ({{ORGANIZER}}): {{DATE}}, {{LOCATION}}, theme "{{THEME}}". An A2 poster + an A4 programme + speaker cards for social media, all in the same system.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `brand/` logo, brand.json, fonts/
- `speakers/` REAL photos of the speakers (with their permission), name, title, organization, talk title — confirmed speakers only
- `program.csv` time, session title, speaker, room
- `info.txt` registration fee {{PRICE}} (or free), registration {{URL}}, registration deadline {{DEADLINE}}, partners (only those who have confirmed, logos in partners/)

Brand colors: {{COLORS}}.

=== VISUAL SYSTEM ===

One graphic motif derived from the theme (VectorCraft): {{MOTIF}} (e.g. "a network of dots joining up" for a theme about connection). The same motif on the poster, the programme and the cards. No stock photos of people at laptops.

=== FORMATS AND HIERARCHY ===

- A2 poster (3 mm bleed, 12 mm safe zone): name 140–180 pt; date + city 70–90 pt; theme 36–44 pt; 3–6 speaker photos (same size, same crop from the shoulders, same treatment: black and white or duotone in the brand color), name 20–24 pt Bold, title 14–16 pt; registration + a 30×30 mm QR; partners in a single row, all the same height.
- A4 programme (3 mm bleed): table time | session | speaker | room, 10–11 pt, tabular figures for the times.
- Speaker cards 1080×1350 (FigCraft, a component): photo, name 72 px, talk title 44 px, date and logo.
- LinkedIn 1200×627 for the announcement.

=== DELIVERY ===

1. The motif and one poster as a sketch — stop so I can approve the system.
2. {{EVENT_NAME}}_poster_A2.dcraft + _print.pdf, _program_A4_print.pdf, _speaker_<name>_1080x1350.png for every speaker, _linkedin_1200x627.png.
3. preflight.md.

=== CHECK ===

Every name, title and time exactly as in speakers/ and program.csv (each name spelled the way the speaker spells it). Speaker photos at the same size and with the same treatment. A2 preview at 10 cm: name and date legible.

### AI generator prompt

*Optional abstract background (no people):*

```text
Vertical 3:4 abstract photograph for a conference poster background.
Scene: a macro view of many thin, taut threads of matte off-white cotton stretched between small brass pins on a deep navy felt board, crossing each other to form an irregular network; seen at a shallow angle so the threads recede into soft focus.
Composition: the dense crossing point of the network sits in the lower right third; threads thin out toward the upper left, where the navy felt is smooth, calm and nearly empty, carrying the title later.
Light: a single soft raking light from the right, 5000 K, making the threads glow against the dark felt and casting fine soft shadows; the upper left falls into even deep navy.
Camera: macro lens look, f/4, the crossing point sharp, the receding threads soft.
Mood: connection, focus, intelligence. Palette: deep navy, off-white thread, small warm brass highlights.
Photorealistic, true-to-life materials.
Avoid: any text, letters, numbers, logos, icons or watermarks; people; glowing digital lines or circuit patterns; lens flares; oversaturation.
```

## Going further

- Speaker photos are the strongest element: ask the speakers for a high-resolution photo with a light background.
- Post one speaker card a day in the run-up to the event: same system, a different face.
- Keep the programme in the CSV: when a session changes, the agent re-exports only the programme.
