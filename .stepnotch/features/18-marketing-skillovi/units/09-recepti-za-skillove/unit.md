---
schema_version: 1
id: 8dfbc83f-6285-4879-9d50-3a8b0abaa68b
slug: recepti-za-skillove
title: 'Recepti: formati za sve mreže i audit kreativa'
order: 9
status: done
current_iteration: 1
unit_base: 71abd76f3f37df81d48ada321e4d19cd21748896
git_base: 71abd76f3f37df81d48ada321e4d19cd21748896
acceptance:
  - >-
    `recipes/resize-for-platforms.toml`: promjenljive `source` (fajl),
    `platforms` (lista) i `campaign`; korak sa agentom u FigCraft/PhotoCraft
    koji koristi skill `social-formats` i izvozi svaki format u folder zadatka
  - >-
    `recipes/creative-audit.toml`: promjenljiva `file` (slika ili video); korak
    sa agentom koji koristi skill `creative-review` i piše `review-<fajl>.md`;
    režim `read` gdje je moguće (samo izvoz kadrova traži pisanje u folder
    zadatka)
  - >-
    Oba recepta prolaze `recipes.validate` i dry run u testovima
    (`crates/recipes/tests/`), `recipes/schema.json` po potrebi (`cargo xtask
    recipe-schema`); `docs/GUIDE.md` (Recipes)
priority: normal
tags:
  - recipes
  - marketing
estimate: null
depends_on:
  - b0c83f27-cc05-4b9b-9eba-de8fe8c5b608
  - f2d55b54-5062-40ad-9d46-1e84c67d2b86
checks:
  - bash .stepnotch/ci-linux.sh lint
  - bash .stepnotch/ci-linux.sh test
---

## Context
Skillovi objašnjavaju *kako*, recepti izvršavaju ponovljive korake. Dva recepta prate najčešće
poslove: isti materijal za sve mreže i audit gotovog kreativa. Format recepata: `recipes/*.toml`,
`docs/ARCHITECTURE.md` › Recipes, primjeri `recipes/logo-everywhere.toml`,
`recipes/same-prompt-everywhere.toml`.

## What to do
1. Napisati oba recepta po uzoru na postojeće (promjenljive, koraci, režim dozvola po koraku).
2. Prompt koraka imenuje skill („Use the `social-formats` skill …“) i kaže gdje su fajlovi.
3. Testovi validacije i dry runa kao za postojeće ugrađene recepte.

## Details
- Recept radi i bez skilla (prompt nosi najvažnije: formati, imena fajlova), jer korisnik može
  isključiti skill.
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; nema API-ja (samo `claude`/`codex` CLI);
  testovi koriste `fake-agent`/`fake-craft` i privremene `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`;
  nema `unwrap`/`expect`/`panic!` u isporučenom kodu; sav kod, tekst UI-ja i CLI-ja na engleskom.
- `cargo xtask ci` mora proći (na Linuxu `craftcrew-app` ne može da se izgradi: tamo
  `cargo test --workspace --exclude craftcrew-app`, clippy, `cargo xtask layers`, `cargo xtask no-api`).
- Rad je na grani `skills-marketing`; commit, bez pusha.

## Out of scope
Sadržaj skillova (prethodni uniti).
