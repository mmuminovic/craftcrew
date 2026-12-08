---
schema_version: 1
id: 78c9bb55-44c3-4f4f-9603-bd1cd19ca2ac
slug: koordinacija-audita-i-poboljsanja
title: 'Menadžer: koordinacija audita i poboljšanja'
order: 1
status: done
current_iteration: 1
unit_base: b5652079f4eca08b15c9a569a2c4b54622ac5a69
git_base: b5652079f4eca08b15c9a569a2c4b54622ac5a69
acceptance:
  - Svih 13 audit izvještaja je napisano i pročitano
  - 'Taskovi za poboljšanja su u StepNotchu, svaki sa samostalnim briefom'
  - >-
    Svi taskovi za poboljšanja su `done` ili su navedeni kao neurađeni u
    završnom izvještaju
  - '`cargo xtask ci` prolazi na grani `media-studio`'
  - 'Završni izvještaj kaže šta je urađeno, šta nije i šta ostaje korisniku'
priority: high
tags:
  - manager
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik traži detaljan audit desktop aplikacije CraftCrew, pregled svih Claude skillova i pluginova na računaru, dodavanje
`ffmpeg-skill`-a s instalacijom zavisnosti, i zatim poboljšanja koja od CraftCrew-a prave kompletnu aplikaciju za editovanje
slika i videa i za kreiranje slika i videa uz pomoć AI-a (Claude, Codex, Antigravity). Audit rade zasebni agenti, po jedan
za svaku oblast; nad njima je menadžer (glavna Claude sesija).

## What to do
1. Postaviti audit taskove (feature `40-audit-po-oblastima`) i pokrenuti po jednog agenta za svaki, sve odjednom.
2. Kad svi završe: pročitati svih 13 izvještaja, spojiti nalaze, odlučiti šta se radi (i šta ne), i napisati taskove za
   poboljšanja kao nove feature-e ovog plana.
3. Iste agente poslati na taskove njihove oblasti, paralelno, svakog u svoj git worktree; spajati grane, rješavati
   konflikte, pustiti `cargo xtask ci` nakon svakog spajanja.
4. Na kraju napisati završni izvještaj: šta je urađeno, šta nije, šta ostaje korisniku.

## Details
- Statusi taskova: `node <scratchpad>/sn.js start|done <unit-dir>`; ovaj task ostaje `in_progress` do samog kraja.
- Grana `media-studio`; ništa se ne gura na remote.
- Pravila iz `AGENTS.md` važe za svakog agenta: kod ArtCraft aplikacija se ne mijenja, nema API-ja, testovi ne troše
  pretplatu i ne diraju prave aplikacije, nema panike u kodu, UI ostaje tanak.

## Out of scope
Sam rad na oblastima: to su taskovi agenata.
