---
name: Ramadan iftar menu / Eid offer (restaurant, 15 s)
category: Promo video
description: Restaurant, pastry shop or caterer during Ramadan (iftar menu, reservations) and for Eid (sweets, pre-orders). Warm tone, no pressure. 15 s Reel + 15 s Story + Eid variant.
skills: promo-video, music-for-video, social-formats
plan_first: false
---
Use the promo-video skill. In FilmCraft, make a 15 s ad for the iftar menu at {{RESTAURANT}} ({{CITY}}), plus an Eid variant ("{{EID_OFFER}}", e.g. baklava pre-orders until {{DATE}}).

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `footage/` the real dishes of the iftar menu: soup being ladled, dates and water, somun bread coming out of the oven, a full iftar table (shot at dusk or in warm light)
- `atmo/` lanterns, a window at dusk (generated from the prompt below, atmosphere ONLY, never food)
- `menu.txt` the exact menu, price per person ({{PRICE}}), iftar time, reservations {{PHONE}}
- `brand/` logo, fonts, colors

=== HOOK ===

"Moment" type: the table is set, a hand places a date on a plate, text "{{HOOK}}" (e.g. "Iftar, just like at home."). 5 candidates with scores; avoid pushy hooks ("Hurry!").

=== BODY ===

- 3–8 s: the menu in 4 shots (soup, main course, salad, dessert), the name of each dish as text alongside it (from menu.txt).
- 8–11 s: re-hook: "{{PRICE}} {{CURRENCY}} per person" or "Every day from sunset (maghrib)", only if accurate.
- 11–15 s: end card "Book a table: {{PHONE}}", address, logo; a quiet greeting "{{RAMADAN_GREETING}}" (e.g. "Ramazan šerif mubarek olsun").

Eid variant: the same rhythm, sweets instead of iftar, end card "{{EID_GREETING}}" (e.g. "Bajram šerif mubarek olsun") + the pre-order deadline.

=== SOUND ===

music-for-video: calm/ambient 85–90 BPM, no drums, a soft pad and an oud-like pluck if it sounds natural; no imitation of the call to prayer (adhan) or of devotional hymns (ilahije). Keep the sound of the soup being poured.

=== DELIVERY ===

Plan → stop. Preview → stop. Final: {{CAMPAIGN}}_iftar_instagram-reel_15s_1080x1920.mp4, _iftar_instagram-story_15s_1080x1920.mp4 (text within y 250–1580, leaving room for the link sticker at the bottom), _eid_instagram-reel_15s_1080x1920.mp4, posters, project.

Check: every price and time as in menu.txt; no generated food; no fake calligraphy in the images.

### AI generator prompt

*Key frame (no reference), atmosphere only:*

```text
A restaurant window at dusk seen from inside, deep blue sky outside, three brass lanterns with geometric patterns glowing warm amber on the windowsill, soft bokeh of city lights, cozy and calm. No food, no people, no text, no letters, no calligraphy, no logos.
```

*Motion prompt (start frame = key frame):*

```text
The lantern flames flicker softly and the city lights outside twinkle slightly. Very slow push-in toward the lanterns. 4 seconds, calm. Avoid: lanterns changing shape, extra objects appearing, text appearing.
```

## Going further

- Shoot the table 20 minutes before sunset (maghrib) by a window: natural blue light + the warm light of the bulbs.
- Knob: for catering, swap the reservation for a pre-order and add "delivery until {{TIME}}".
- Ask for a static Story with a countdown to Eid too (skill `social-formats`).
