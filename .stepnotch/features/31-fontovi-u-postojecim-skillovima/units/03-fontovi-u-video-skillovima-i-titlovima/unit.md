---
schema_version: 1
id: 717bfe75-ba4e-4990-8de0-2a61764eeee5
slug: fontovi-u-video-skillovima-i-titlovima
title: Fontovi u video skillovima i titlovima
order: 3
status: done
current_iteration: 1
unit_base: 1ccb89849dc3ed363f2c9931573bda64d0d541e5
git_base: 1ccb89849dc3ed363f2c9931573bda64d0d541e5
acceptance:
  - '`promo-video` ima korak Fonts sa proverom u EffectCraftu i FilmCraftu'
  - >-
    Tekst preko snimka ima pravila za debljinu i panel, obris ili senku, sa
    vezom ka `typography`
  - >-
    Titlovi posle `captions.import` dobijaju stil (font, veličina, boja,
    pozadina), isti u celom snimku
  - '`voice-over` titlovi koriste isti font i stil'
  - >-
    Provera posle rendera traži zamenski font na zumiranim kadrovima; test
    skillova prolazi
priority: high
tags:
  - fonts
  - skills
  - video
estimate: null
depends_on: []
checks: []
---

## Context
`skills/promo-video/SKILL.md` pravi promo snimke u EffectCraftu (tekst i animacija) i
FilmCraftu (montaža i titlovi). Za tekst danas kaže samo „at most ~7 words at a time, each
line on screen at least ~1.5 s, inside the safe zones, in the brand fonts“, a titlovi idu
preko `captions.import` iz `.srt` bez ikakvog stila. `skills/voice-over/SKILL.md` pravi
titlove iz vremena naratora (`.srt`) i pominje „Captions as text layers“ u EffectCraftu.
Tekst preko snimka bez panela ili obrisa, tanak font i podrazumevani font titlova su
najčešći razlozi zašto snimak izgleda amaterski. Pravila su u skillu `typography`
(hijerarhija za video, tekst preko snimka, titlovi, provera posle izvoza), komande po
aplikaciji su u `docs/APPS.md` › Fonts (EffectCraft `text.fonts`,
`text.sourceText.style`, `text.fontFeatures`; FilmCraft `text.captions.style.font`,
`…style.size`, `…style.color`, `…style.background`), a fontovi brenda su u `brand.json` →
`fonts.<role>.apps.<app>`, uključujući ulogu `captions`.

## What to do
1. `promo-video`:
   - korak **Fonts** pre izrade: uloge za video (headline, supporting line, CTA, titlovi), font
     iz `brand.json` ili iz `typography`, provera u EffectCraftu **i** FilmCraftu po imenu
     koje svaka aplikacija prihvata;
   - u **Text on screen**: veličine iz `typography` reference za format, debljina Regular ili
     jača preko snimka, panel ili obris ili senka preko snimka, ulazak i izlazak teksta bez
     treperenja;
   - **Captions:** posle `captions.import` postavi stil (font, veličina, boja, pozadina)
     komandama iz `docs/APPS.md` › Fonts, isti za ceo snimak, iznad donje safe zone;
     najviše 2 reda;
   - **Check:** kadrovi sa tekstom i titlovima zumirani (`app_screenshot` ili kadar iz
     rendera); nema zamenskog fonta; titlovi u istom fontu u svim formatima;
   - checklist i rezime: fontovi po ulozi i formatu.
2. `voice-over`: kada pravi titlove (FilmCraft `captions.import` ili EffectCraft text layers),
   primenjuje isti stil titlova kao `promo-video` (font `captions` iz `brand.json` ili iz
   `typography`) i upućuje na `typography`.
3. `music-for-video` ne pravi tekst; ne menjaj ga, osim ako ima tekst na ekranu. Proveri.

## Details
- Pravila iz `skills/README.md`: engleski, bez programa, samo CraftCrew MCP alati, komande
  prvo proveriti sa `app_commands` (imena za stil titlova u FilmCraftu proveri baš za
  instaliranu verziju).
- Ne kopiraj pravila iz `typography`; upućuj na njega i drži samo ono što je posebno za video.
- Test skillova (`cargo test -p craftcrew-core skills`) mora da prođe.

## Out of scope
Skillovi za slike, `brand-kit`, `ui-*`, `creative-review`. Promene koda.
