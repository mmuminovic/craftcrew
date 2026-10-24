---
schema_version: 1
id: b656771c-de2b-439a-bb44-f8b4773510cc
slug: konture-photocrafta-kao-rizicne
title: 'Politika: brisanje i zamjena PhotoCraft kontura su rizični'
order: 2
status: done
current_iteration: 1
unit_base: 5707b6fd355c1e6d3d95d36b9282d71bf584852b
git_base: 5707b6fd355c1e6d3d95d36b9282d71bf584852b
acceptance:
  - >-
    `classify(PhotoCraft, "layer.layerStyle.contours.delete")` je `Risky` s
    `Risk::Files` (ili `Risk::Profile` ako se pokaže da su konture u
    podešavanjima — odluka i razlog zapisani u komentaru i izvještaju)
  - >-
    `contours.load` je rizičan samo s `mode: "replace"`: politika
    (`crates/core/src/policy.rs`) daje odobrenje u režimu Standard za
    `{"mode":"replace"}`, a bez `mode` ili s `"append"` je izmjena; test za oba
    slučaja
  - >-
    `contours.new`, `contours.list` i `contours.save` ostaju kako ih pravila već
    razvrstavaju (izmjena, čitanje, rizično pisanje); test to provjerava
  - >-
    Ako je pravilo dodato preko `STORED` (`"contour"`), test potvrđuje da ne
    mijenja razvrstavanje postojećih komandi koje u imenu imaju „contour“ u
    sačuvanim listama VectorCraft 0.16.0 i PhotoCraft 0.15.1 osim namjeravanih
    (pregled kroz `crates/testkit/fixtures/craft/` ili popis u testu)
  - >-
    `docs/APPS.md` › PhotoCraft › Risky actions i zbirna tabela § Risky actions
    navode obje komande s uslovom; test „svaka dokumentovana komanda je u svojoj
    sekciji“ prolazi
  - Režim „Dangerously skip permissions“ i dalje sve dozvoljava
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - policy
  - photocraft
estimate: null
depends_on: []
checks: []
---

## Context
PhotoCraft 0.15.1 (instaliran 24. 10. 2026) ima nove komande za korisničku biblioteku kontura
(Layer Style › Contour Editor). Iz sačuvane liste (`capabilities`, PhotoCraft 0.15.1):

| id | params |
|---|---|
| `layer.layerStyle.contours.list` | `{} → {count, contours:[{name, contour}]}` |
| `layer.layerStyle.contours.new` | `{"contour": name \| {name, points, corners}, "name"?} → {name, contour, count}` |
| `layer.layerStyle.contours.delete` | `{"name": str} → {deleted, count}` |
| `layer.layerStyle.contours.load` | `{"path": ".shc file"?, "data": base64?, "mode": "append"\|"replace" = "append"} → {loaded, count, skipped}` |
| `layer.layerStyle.contours.save` | `{"path"?, "names"?} → {count, bytes, path \| data}` |

CraftCrew ih razvrstava po imenu (`crates/craft/src/capabilities.rs`, `by_name`): `delete` je
rizičan samo kad neki raniji segment sadrži riječ iz `STORED` (`librar`, `preset`, `template`,
`model`, `profile`, `cache`, `recovery`, `script`, `lut`, `transcript`, `font`, `workspace`, oko
reda 122). „contours“ nije tu, pa je `contours.delete` danas **izmjena** — agent u režimu Standard
može obrisati korisnikove sačuvane konture bez odobrenja. `contours.load {mode:"replace"}` zamjenjuje
cijelu biblioteku, takođe bez odobrenja. `contours.save` je već rizičan (pravilo `*.save*`).

## What to do
1. Provjeri gdje PhotoCraft čuva korisničke konture: pročitaj izvorni kod v0.15.1 na GitHub-u
   (`https://raw.githubusercontent.com/storytold/photocraft/v0.15.1/…`, potraži `contours` u
   `crates/`) — lokalni `~/Desktop/experiments/photocraft` je star (0.7.0) i **ne smije se mijenjati
   ni pull-ovati**. Ako su u fajlu presets/podešavanja koji preživljava restart → trajno; zapiši
   izvor (putanja:red) u komentar.
2. Izaberi najuži ispravan način:
   - dodati `"contour"` u `STORED` (onda svaki `*.contour*.delete|remove` postaje rizičan za sve
     aplikacije — provjeri šta to pogađa u VectorCraft/EffectCraft/FilmCraft listama), **ili**
   - dokumentovana komanda u PhotoCraft listi „Risky actions“ (`documented(app)` /
     `Documented { pattern, risk, note }` u `capabilities.rs`), uz red u `docs/APPS.md`.
   Preporuka: dokumentovana komanda za `delete` i uslovni slučaj za `load`, jer je `load` rizičan
   samo s parametrom.
3. Uslov za `load`: politika već ima uslovne slučajeve „risky only with a parameter“
   (`crates/core/src/policy.rs`, npr. VectorCraft `file.revert {confirmed:true}`, FilmCraft
   `file.import {replace:true}`; `docs/APPS.md` § How the permission policy looks at parameters).
   Dodaj PhotoCraft `layer.layerStyle.contours.load {mode:"replace"}` na isti način; bez `mode` ili
   s `"append"` ostaje izmjena (dodaje konture, ne briše).
4. Testovi u `capabilities.rs` i `policy.rs` (Standard: `NeedsApproval`; Dangerous: `Allow`;
   Read only: kako postojeća pravila kažu za izmjene/rizične).
5. `docs/APPS.md`: PhotoCraft › Risky actions (s izvorom iz koraka 1) i kolona „deleting files“ /
   odgovarajuća u zbirnoj tabeli § Risky actions; § How the permission policy looks at parameters
   dobija PhotoCraft `contours.load {mode:"replace"}`.

## Details
- Test u `capabilities.rs` provjerava da je svaka dokumentovana komanda navedena u sekciji svoje
  aplikacije u `docs/APPS.md` — dopuni dokument u istom commit-u.
- Ne mijenjaj `Risk` enum (`crates/proto/src/lib.rs:260`) osim ako je zaista potrebno.
- Bez `unwrap`/`expect` izvan testova.

## Out of scope
- Opšti mehanizam za nove, nepregledane komande sumnjivih imena (jedinica 04).
- `layer.xmpMetadata` (mijenja dokument, može se poništiti) — ostaje izmjena.
- Ostale izmjene `docs/APPS.md` za nove verzije (jedinica 05).
