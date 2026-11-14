---
schema_version: 1
id: f1a2d826-3aeb-4a7a-a32e-5253acd9e5af
slug: odjeljak-phases-u-vecim-skillovima
title: Odjeljak Phases u većim skillovima
order: 2
status: done
current_iteration: 1
unit_base: 53edbef4641261e2f45d15c3cd6ef02c63772e56
git_base: 53edbef4641261e2f45d15c3cd6ef02c63772e56
acceptance:
  - >-
    `skills/README.md` opisuje `## Phases` (kolone, 3–6 faza, prva bez skupog
    rada, zadnja finali)
  - >-
    Navedenih 15 skillova ima `## Phases` tabelu; video skillovi predaju jeftin
    preview prije finala
  - >-
    Test skillova provjerava zaglavlje i broj redova tabele u svakom skillu koji
    ima `## Phases`
  - '`docs/GUIDE.md` pominje odjeljak; `cargo xtask ci` prolazi'
priority: normal
tags:
  - phases
  - skills
estimate: null
depends_on: []
checks: []
---

## Context
Kad agent pravi plan za rad po fazama, faze treba da dođu iz znanja skilla, ne iz glave
agenta. Skillovi već opisuju korake (npr. `promo-video`: brief → hooks → prve 3 s →
tijelo → montaža → provjera), ali ne kao faze s jasnim "šta se predaje" i "šta korisnik
pregleda". Ovaj unit dodaje standardni odjeljak `## Phases` u veće built-in skillove.
Nezavisan je od koda faza i može ići prvi.

## What to do
1. U `skills/README.md` opiši novi odjeljak: skill koji pravi veći rezultat ima
   `## Phases` — tabela s kolonama `Phase` (kratki kebab-case id), `Deliverable`,
   `The user reviews` (šta se gleda: contact sheet, preview u pola rezolucije, PNG po
   slajdu…), `Done when`. 3–6 faza; prva je uvijek brief/plan bez rada u
   aplikacijama ili s minimalnim, zadnja finali i isporuka. Jedna rečenica: kad sesija
   radi po fazama, agent gradi `plan.md` iz ove tabele.
2. Dodaj `## Phases` u: `promo-video`, `music-for-video`, `voice-over` (kratko: script →
   one line → all lines → placed), `brand-kit`, `campaign-plan`, `campaign-pack`,
   `pitch-deck`, `ui-screens`, `ui-design-system`, `product-photo`, `product-3d`,
   `carousel`, `ad-creative`, `business-documents`, `data-report`.
3. Za video skillove faze moraju predavati jeftine preglede prije skupih finala (npr.
   promo-video: `brief` (script.md, hooks i scoring) → `material` → `voice` (ako je
   tražen) → `preview` (render u pola rezolucije + kadrovi 0.0/0.5/1.0/1.5/2.0/3.0 s) →
   `fixes` → `finals` (svi formati, poster, projekti)).
4. U test `every_built_in_skill_is_valid` (`crates/core/src/skills.rs`) dodaj
   provjeru: ako `SKILL.md` ima `## Phases`, iza njega slijedi Markdown tabela s
   zaglavljem `| Phase | Deliverable | The user reviews | Done when |` i 3–6 redova.

## Details
- Sve na engleskom, kratko i operativno, u stilu postojećih skillova (bez skripti i
  programa; samo CraftCrew alati i komande aplikacija).
- Odjeljak ide poslije `## Plan`/`## Steps`, prije `## Check before you deliver`.
- Ne mijenjaj `description` frontmattera (limit 1024 znaka).
- Ažuriraj `docs/GUIDE.md` (6.8 Skills) jednom rečenicom o `## Phases`.

## Out of scope
Kod koji čita plan (`craftcrew_proto::phases`) i uputstva agentu za planiranje — drugi
unitovi. Novi skillovi se ne prave.
