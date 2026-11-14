---
name: Real estate, from map to living room (20 s)
category: Spec ad
description: Selling a flat or house, a new building or an agency; the camera descends from the neighbourhood map, pushes through the facade into the home and out to the terrace view, built from real photos.
skills: spec-ad, music-for-video, social-formats
plan_first: false
---
Use the spec-ad and music-for-video skills. Build a 20 s one-take spec ad for the property {{PROPERTY}} ({{LOCATION}}), agency/developer {{BRAND}}. The camera goes from a view of the neighbourhood, through the facade, inside the flat, to the view from the terrace.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `photos/` real photos: facade, living room, kitchen, terrace/view (landscape, high resolution). For the parallax: from each photo, separate the foreground (furniture, railing) onto its own layer; fill the area left empty (content-aware), never stretch.
- `plan/` floor plan (PNG/SVG) if there is one
- `facts.txt` floor area, number of rooms, floor, price, move-in date (only what is here; no price if there is none)
- `brand/` logo, fonts, colors

=== FORMAT ===

1920x1080, 30 fps, 600 frames. Tempo 90 BPM = 20 f/beat, 30 beats.

=== STATIONS ===

1) NEIGHBOURHOOD 5 beats, f0–99 (0–3.33 s): a stylised line map/plan of the neighbourhood, the camera descends toward the location pin. "{{HOOK}}" (e.g. "{{MINUTES}} min to the centre", only if it is in facts.txt).
2) FACADE 6 beats, f100–219 (3.33–7.33 s): the facade photo in 3 depth layers, "{{PROPERTY}}".
   Push through the window/door, 3,500 px, f200–240, peak ~f220.
3) LIVING ROOM ★ 7 beats, f220–359 (7.33–12.0 s): the foreground (furniture) near, the room in the middle, the window far. Two facts: {{SQM}} m² (f240), {{ROOMS}} (f280).
4) TERRACE/VIEW 6 beats, f360–479 (12.0–16.0 s): lateral to the terrace, the view far away, "{{BENEFIT}}" (e.g. "Morning sun").
5) END CARD 6 beats, f480–599 (16.0–20.0 s): pull back, the floor plan as a small layer, logo, "{{CTA}}" (e.g. "Book a viewing"), {{PHONE}} or {{URL}}.

=== SOUND ===

music-for-video, calm/ambient 90 BPM, bright piano, a soft impact on entering the flat (f220), birds or a quiet city as atmosphere on the terrace (CC0 sound, cite the source).

=== DELIVERY ===

spot.md → stop. A contact sheet of each photo's layers (so I can see the parallax) → stop. Preview → stop. Finals in 4 formats, posters from station 3, mix, projects.

Check: no photo stretched or distorted; every figure exactly as in facts.txt; no "best", "unique" or similar claims.

## Going further

- Photos taken from the same height and in the same light give a smooth path; one exterior frame at golden hour makes a difference.
- Knob: for a new development without photos, use the developer's 3D render instead of photos.
- Agency variant: 6 stations, each one a property, with lateral transitions ("meanwhile, in another neighbourhood").
