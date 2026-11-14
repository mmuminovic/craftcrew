---
name: Real estate spot, real property and AI life moments (20 s)
category: AI commercial
description: New builds, apartments, sales or rentals and agencies where the ad must never misrepresent the property; only official renders and photos show it, AI adds close-up life moments.
skills: ai-commercial, storyboard, video-prompts, music-for-video, voice-over
plan_first: false
---
Make a 20 s AI commercial (skill ai-commercial) for the {{PROJECT}} project by the developer {{BRAND}} in {{CITY}}. Rule number one: the building, the apartments, the view and the surroundings are shown EXCLUSIVELY from my real photos and official renders (with a camera move in EffectCraft). Generated shots may only be close-ups of life (hands, a cup, keys; a child is never generated) where the architecture is not visible and cannot be mistaken for what the apartment actually looks like.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `renderi/` eksterijer-01.jpg …, enterijer-dnevna.jpg, enterijer-kuhinja.jpg (official)
- `foto/` gradiliste-ili-gotovo-*.jpg, pogled-sa-{{FLOOR}}.jpg
- `brand/` logo, brand.json · `facts.md`: number of apartments, floor areas {{FLOOR_AREAS}}, move-in {{MOVE_IN}}, price from {{PRICE}}, contact {{PHONE}}, CTA "{{CTA}}"

On every render: the label "Visualization" in a corner (small, legible) while the render is on screen.

=== LOOK BIBLE ===

Palette and light taken from the official renders: {{PALETTE}}, warm late afternoon. Generated close-ups: shallow focus, the background only a warm bokeh in the same palette. The grade matched to the living-room render. Never: a generated facade, a window with a view, a balcony, a floor, rooms; never legible text.

=== SHOT LIST 20 s (total = 20.0 s) ===

- 1) 0.0–2.0 G macro: a key on a key tag drops into an open palm (hook). Super: "{{HOOK_SUPER}}".
- 2) 2.0–4.5 R exterior, parallax (building cut out from the sky), "Visualization".
- 3) 4.5–6.5 G close-up: hands set a cup on a table, bokeh in the render palette.
- 4) 6.5–9.0 R living room, slow dolly (2.5 s), "Visualization".
- 5) 9.0–11.0 P a real photo of the view from floor {{FLOOR}}, push-in.
- 6) 11.0–13.0 G close-up: a potted plant being watered (sun in the droplets).
- 7) 13.0–15.5 R SIGNATURE: day→dusk from two renders of the same shot, a light crossfade over 1 s (if both renders exist).
- 8) 15.5–17.5 facts as kinetic text: {{FLOOR_AREAS}} · move-in {{MOVE_IN}}.
- 9) 17.5–20.0 end card: logo, "{{CTA}}", {{PHONE}}.

(G generated, R render, P photo.)

=== SOUND, DELIVERY, CHECK ===

Music: warm piano ambient 84 BPM, peak on 7, ends on the end card. SFX: key jingle (1), cup (3), water (6).
nekretnine_commercial_20s_1080x1920.mp4, _1920x1080.mp4; poster; commercial.md (G/R/P table per shot), prompts.md.
Check: no generated shot shows the property's space; the "Visualization" label on every render; every figure from facts.md; in the summary, the AI labels and the list of real sources.

### AI generator prompt

*Key frame, shot 1 (hook):*

```text
Image 1 = official render of the living room, for color and light reference only (do not reproduce any architecture). Scene: warm late-afternoon light, palette from Image 1, shallow depth of field.
Macro close-up: an open adult palm facing up in the lower third of the frame, a single plain brass key on a simple leather tag falling into it from above, frozen just before landing; the background a soft warm blur with no walls, windows or furniture readable. Fine grain, vertical 9:16. No text or logos on the tag or anywhere, one well-formed hand, no reflections.
```

*Motion, shot 1 (2 s):*

```text
The key drops the last few centimeters into the palm; the fingers close gently around it and the hand lowers slightly with its small weight. Camera: locked off, a tiny push-in after the catch. Pace: quick drop, then calm. Audio: a soft metallic jingle as the key lands, quiet room tone, no music. One well-formed hand. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Two renders of the same shot (day and dusk) give the strongest signature shot without a single generation.
- The agent puts "Visualization" on every render; do not remove it, not even in shorter versions.
- Real drone or phone footage from the construction site (progress of the works) builds more trust than any AI shot.
