---
schema_version: 1
id: 79ab1a6c-b941-41ae-b54b-716a30c1ae3d
slug: format-plana-i-izvjestaja-faze-u-craftcrew-proto
title: Format plana i izvještaja faze u craftcrew-proto
order: 1
status: done
current_iteration: 1
unit_base: 83ac391ae7c4d7e361b3c47b6e39cf29baf5492a
git_base: 83ac391ae7c4d7e361b3c47b6e39cf29baf5492a
acceptance:
  - >-
    `craftcrew_proto::phases` ima tipove Plan, PhaseSpec i PhaseReport s
    fence-ovima `craftcrew-plan` i `craftcrew-phase`
  - >-
    `parse_plan`/`parse_report` čitaju zadnji blok svog fence-a i vraćaju jasnu
    grešku kad ga nema ili JSON nije ispravan
  - >-
    `validate_plan` odbija: 0 ili više od 8 faza, dupli ili neispravan `id`,
    prazna obavezna polja, aplikaciju van dozvoljenih, `needs` na
    kasniju/nepostojeću fazu ili na sebe
  - >-
    `dependents` vraća tranzitivno zavisne faze, a prazan `needs` znači
    zavisnost od prethodne faze
  - >-
    `plain_text_plan` i `plain_text_report` daju čitljiv tekst za CLI; testovi
    pokrivaju ispravne i neispravne primjere
  - '`cargo xtask ci` prolazi'
priority: high
tags:
  - phases
  - proto
estimate: null
depends_on: []
checks: []
---

## Context
Rad po fazama ("Plan first") treba dva dokumenta koja pišu agenti, a čitaju daemon,
desktop aplikacija i CLI na isti način: plan cijelog posla i izvještaj jedne faze. Po
uzoru na postojeći kviz (`crates/proto/src/questions.rs`, fence `craftcrew-questions`)
oba su Markdown za čovjeka s jednim fenced JSON blokom za mašinu. Ovaj unit pravi samo
tipove, parsiranje, validaciju i tekstove — bez daemona, UI-ja i CLI-ja (oni su u
kasnijim unitima i koriste ovaj modul).

## What to do
1. Novi modul `crates/proto/src/phases.rs` (izvezen iz `lib.rs`), s modulnim doc
   komentarom koji opisuje oba bloka s primjerom, kao `questions.rs`.
2. Plan: fence `craftcrew-plan`. Tipovi:
   `Plan { brief: String, phases: Vec<PhaseSpec>, missing: Vec<String>, assumptions: Vec<String> }`,
   `PhaseSpec { id: String, title: String, deliverable: String, review: String,
   done: Vec<String>, apps: Vec<CraftApp>, needs: Vec<String>, preview: String }`.
   `needs` prazan znači "zavisi od prethodne faze" (linearno); `apps` prazan znači
   "aplikacije poruke".
3. Izvještaj faze: fence `craftcrew-phase`. Tip
   `PhaseReport { summary: String, done: Vec<String>, not_done: Vec<String>,
   files: Vec<String>, previews: Vec<String>, notes: Vec<String> }` (putanje relativne
   na folder sesije).
4. Funkcije: `parse_plan(text) -> Result<Plan, String>` i
   `parse_report(text) -> Result<PhaseReport, String>` (zadnji blok tog fence-a u
   tekstu; jasna greška kad ga nema ili JSON ne valja), `validate_plan(&Plan,
   allowed: &[CraftApp]) -> Result<(), String>`, `dependents(&Plan, id) -> Vec<String>`
   (sve faze koje tranzitivno zavise od `id`, u redoslijedu plana), `plain_text_plan`
   i `plain_text_report` za CLI (kao `questions::plain_text`).
5. Konstante: `PLAN_FENCE`, `REPORT_FENCE`, `MAX_PHASES = 8`, `MIN_PHASES = 1`.
6. Unit testovi u istom fajlu (`#[cfg(test)]`).

## Details
- Validacija: 1–8 faza; `id` jedinstven, kebab-case (`[a-z0-9-]`, ≤ 32 znaka, koristi
  se u imenu foldera `phases/NN-<id>/`); `title`, `deliverable`, `review` neprazni;
  `done` bar jedan kriterij; `apps` samo iz `allowed`; `needs` pokazuje na postojeće
  ranije faze (ne na kasnije, ne na sebe) — time nema ciklusa; poruka greške imenuje
  fazu i polje (npr. "phase `voice`: needs `music`, which comes later").
- Nepoznata polja se ignorišu (`serde(default)`), da stariji daemon čita noviji plan.
- Bez panike: nema `unwrap`/`expect` izvan testova (lint), indeksiranje sa `.get()`.
- Svi tekstovi (greške, plain text) na engleskom.
- Primjer plana u doc komentaru: promo video u 5 faza (brief, material, voice, preview,
  finals) s `needs`.

## Out of scope
Daemon (pokretanje plana i faza, baza), uputstva agentu (promptovi), UI kartice, CLI i
MCP — svaki je svoj unit. `## Phases` u skillovima je zaseban unit.
