---
schema_version: 1
id: 21f2b8c9-e2f2-4af5-bd01-1c005adea020
slug: creative-review-ocenjuje-tipografiju
title: creative-review ocenjuje tipografiju
order: 5
status: done
current_iteration: 1
unit_base: 848cf7b359e67867fce97932adcaaa042bc55797
git_base: 848cf7b359e67867fce97932adcaaa042bc55797
acceptance:
  - '`reference.md` ima kriterijum Typography sa opisom ocene 5 i gde se gleda'
  - Fontovi se više ne ocenjuju i u Brand i u Typography
  - Template i primer koriste 10 kriterijuma
  - >-
    `SKILL.md` proverava zamenski font komandom aplikacije kad može, a inače
    kaže da je to procena
  - >-
    `recipes/creative-audit.toml` je usklađen, a testovi skillova i recepata
    prolaze
priority: normal
tags:
  - fonts
  - skills
estimate: null
depends_on: []
checks: []
---

## Context
`skills/creative-review/SKILL.md` i `reference.md` ocenjuju kreativu sa 9 kriterijuma (1–5):
Hook, Message, Readability, Safe zones and format, Pacing, Sound off, Brand, Call to action,
Technical. Fontovi se pominju samo u „Brand“ („colors and fonts from brand.json“), a
čitljivost u „Readability“. Pogrešan ili zamenski font, loša hijerarhija, previše porodica,
tanak font preko snimka i titlovi u različitim fontovima ne snižavaju ocenu jasno. Pravila
su u skillu `typography`, a komande za proveru fontova po aplikaciji u `docs/APPS.md` › Fonts.

## What to do
1. U `reference.md` dodaj kriterijum **Typography** (posle Readability):
   - 5 znači: planirani fontovi bez zamene; najviše dve porodice; jasna hijerarhija (jedan
     dominantan nivo); debljina i obris ili panel nose tekst preko snimka; titlovi u jednom
     stilu; verzal sa razmakom; nema udovica i siročića u naslovu;
   - Look at: zumirani kadrovi ili screenshot teksta, komanda za fontove koji nedostaju, ako
     je fajl otvoren u aplikaciji, i `brand.json`.
2. Iz „Brand“ ukloni deo o fontovima ili ga svedi na „fonts as in Typography“, da se ista stvar
   ne ocenjuje dva puta.
3. Ukupna ocena ostaje prosek, sada od 10 kriterijuma; ažuriraj template i primer.
4. U `SKILL.md` dodaj korak: ako je fajl CraftCrew-ov i može da se otvori u aplikaciji,
   proveri fontove koji nedostaju komandom iz `docs/APPS.md` › Fonts; inače oceni samo po
   izgledu (oblik slova) i reci da je to procena.
5. Predlozi popravki za tipografiju su konkretni: koji font, koja debljina, koja veličina,
   gde ide panel.

## Details
- Pravila iz `skills/README.md`: engleski, bez programa, samo CraftCrew MCP alati.
- Recept `recipes/creative-audit.toml` koristi ovaj skill. Proveri da li negde pominje broj
  kriterijuma (9) ili njihove nazive i uskladi ga; `cargo test` za recepte mora da prođe.
- Test skillova (`cargo test -p craftcrew-core skills`) mora da prođe.

## Out of scope
Ostali skillovi. Promene koda osim eventualnog usklađivanja recepta.
