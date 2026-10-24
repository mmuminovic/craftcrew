---
schema_version: 1
id: c068dd81-69aa-4c86-98d9-8d163b7aa839
slug: typography-ide-uz-vizuelne-skillove
title: typography ide uz vizuelne skillove
order: 3
status: done
current_iteration: 1
unit_base: 4a8a7b549f0e97add6f40107255aad1e5dd8ddad
git_base: 4a8a7b549f0e97add6f40107255aad1e5dd8ddad
acceptance:
  - >-
    Izbor bilo kog vizuelnog skilla u sesiji dodaje i `typography` u radni
    folder agenta (test)
  - '`typography` u `[skills] disabled` se ne dodaje automatski (test)'
  - Codex spisak skillova (`index_text`) sadrži dodatog pratioca
  - '`skills/README.md` i `docs/ARCHITECTURE.md` opisuju pratioce'
priority: normal
tags:
  - fonts
  - skills
estimate: null
depends_on: []
checks: []
---

## Context
Skillovi se biraju po sesiji (`sessions.set_skills`, Podešavanja › Skills, `[skills] disabled`
u `config.toml`), a CraftCrew pre starta agenta kopira izabrane u
`<radni folder>/.claude/skills/<ime>/` (`crates/core/src/skills.rs`, `BUILTIN`, `install`).
Ugrađeni skill `typography` (`skills/typography/`) drži pravila za fontove, a vizuelni
skillovi se na njega pozivaju („follow the skill `typography`“). Ako korisnik u sesiji izabere
npr. `promo-video`, a ne izabere `typography`, agent dobija uputstvo koje pokazuje na skill
koji nema.

## What to do
1. U `crates/core/src/skills.rs` dodaj tabelu pratilaca, npr.
   `const COMPANIONS: &[(&str, &[&str])]`, u kojoj `social-formats`, `ad-variants`,
   `app-store-assets`, `product-photo`, `promo-video`, `campaign-pack`, `brand-kit`,
   `ui-design-system`, `ui-screens`, `ux-review` i `creative-review` imaju pratioca
   `typography`.
2. Pri izboru skillova za rad (funkcija koja od izbora sesije i konfiguracije pravi spisak za
   `install`, a za Codex `index_text`) dodaj pratioce izabranih skillova, osim ako je pratilac
   u `[skills] disabled`. Onemogućen pratilac ostaje onemogućen, jer korisnik odlučuje.
3. Prompt bar ili Sessions ekran: ako je pratilac dodat automatski, prikaži ga kao uključen
   sa napomenom „added for promo-video“. Ako to nije jednostavno, dovoljno je da se pojavi u
   spisku skillova koje agent dobija; UI ostaje tanak (samo proto i ipc).
4. Ako `typography` ne postoji (npr. korisnik ga je zamenio svojim skillom istog imena),
   koristi korisnikov. Ako ga nema uopšte, ništa se ne dodaje i nema greške.

## Details
- Testovi u `crates/core/src/skills.rs`: izbor `["promo-video"]` daje `promo-video` i
  `typography`; `typography` u `disabled` se ne dodaje; nema duplikata ako je već izabran.
- Ažuriraj `skills/README.md` jednom rečenicom o pratiocima i `docs/ARCHITECTURE.md` › Skills.
- Bez panike, `.get()` na spoljnim podacima.

## Out of scope
Sadržaj skilla `typography` i izmene ostalih skillova.
