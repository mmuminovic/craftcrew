---
name: Concert poster
category: Posters & print
description: Concert, gig, festival or club night poster — the real artist photo in one strong treatment, the artist name as a typographic mark, weekday plus date, prices and where to buy, 500×700 mm, A3 and social.
skills: graphic-design, typography, brand-kit
plan_first: false
---
Make a concert poster for {{ARTIST}}: {{DATE}}, {{LOCATION}}, starts at {{TIME}}, tickets {{PRICE}} at {{URL}} / {{TICKET_OUTLETS}}. The look comes from the sound: {{GENRE_AND_SOUND}} (e.g. "slow, dark, strings and electronics").

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `artist/` REAL photos of the artist (promo photos with the permission of the photographer and the artist) — the main visual
- `brand/` logo of the organizer/club, fonts/
- `info.txt` artist, support act (if confirmed), date, doors and start time, venue, prices (presale / on the day), where to buy, age limit if any

Colors: taken from the artist's photo + the organizer's {{COLORS}}.

=== LOOK ===

- The artist's photo processed in PhotoCraft (duotone, high contrast, grain) so it looks like their world, not like stock.
- If there is no good photo: generated atmosphere with no faces (stage, lights, crowd from behind), and the artist's name carries the poster.
- The artist's name as a typographic mark (VectorCraft), 240–320 pt; it may run over the photo as long as it reads.

=== FORMAT AND HIERARCHY (500×700) ===

5 mm bleed, 20 mm safe zone. 1. Artist name. 2. Date (weekday + date) 90–120 pt. 3. Venue 48–60 pt. 4. Support act 36–44 pt. 5. Doors/start, prices, where to buy 24–30 pt. 6. Organizer's logo, sponsors (confirmed only) in a single row at the bottom.

A3 and the digital versions recomposed; story version: name + date + "Tickets: {{URL}}".

=== DELIVERY ===

1. The processed photo or prompts.md for the atmosphere — stop.
2. {{ARTIST}}_concert_500x700.dcraft, _print.pdf, _A3_print.pdf, _1080x1350.png, _1080x1920.png
3. A "SOLD OUT" or "Last few tickets" version only when it is true (a prepared layer, not exported).

=== CHECK ===

The artist's name spelled exactly the way they spell it; the weekday matches the date; prices from info.txt. Preview at 8 cm: name and date read.

### AI generator prompt

*Atmosphere, crowd from behind:*

```text
Vertical 5:7 concert photograph for a poster.
Scene: a small club stage seen from the middle of a crowd; the audience in the lower third as dark silhouettes from behind, a few raised hands, no faces visible; the stage empty of performers, filled with a low layer of haze cut by narrow beams of light; a microphone stand in silhouette at center stage.
Composition: the beams converge at the top center; the upper half of the frame is haze glowing in deep magenta and cold blue, smooth enough to carry the artist's name later; the crowd forms a dark, irregular band along the bottom.
Light: two back-light sources behind the stage: one deep magenta, one cold 9000 K blue, crossing in the haze; no front light; the crowd stays almost black with thin rim highlights on hair and hands.
Camera: 35 mm lens look, f/2, slight motion in the haze, fine visible grain.
Mood: anticipation in the second before the first note. Palette: near-black, deep magenta, cold blue, a little white in the beam cores.
Photorealistic concert photograph, natural grain.
Avoid: any text, letters, numbers, logos, screens, banners or watermarks; visible faces; recognizable instrument brands; warped hands; extra fingers; oversaturated neon; lens flare streaks.
```

## Going further

- A real photo of the artist in one strong treatment (duotone, grain) beats any generated scene.
- Weekday + date: people remember "Friday", not "the 14th".
- Prepare a "Tonight" story for the day of the concert right away.
