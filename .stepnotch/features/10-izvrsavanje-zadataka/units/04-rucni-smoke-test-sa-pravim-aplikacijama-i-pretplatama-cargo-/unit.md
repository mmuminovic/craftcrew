---
schema_version: 1
id: f92ffd9d-e8ff-4513-904a-2f5a571d0fc6
slug: rucni-smoke-test-sa-pravim-aplikacijama-i-pretplatama-cargo-
title: Ručni smoke test sa pravim aplikacijama i pretplatama (cargo xtask smoke)
order: 4
status: done
current_iteration: 1
unit_base: 50ba23d87425270b6dbdb80d263db69b1815a600
git_base: 50ba23d87425270b6dbdb80d263db69b1815a600
acceptance:
  - >-
    `cargo xtask smoke`: doctor → VectorCraft i PhotoCraft sa kanalom →
    read-only prompt za obe aplikacije sa Claude-om i sa Codex-om → standard
    zadatak u NOVOM VectorCraft dokumentu (pravougaonik + izvoz PNG u folder
    zadatka) → isto sa `--dangerously-skip-permissions`
  - >-
    Snimci, izvezeni fajlovi i audit zapisi postoje; korisnikovi postojeći
    dokumenti nisu dirani
  - >-
    Ako je neka aplikacija otvorena bez kanala, smoke staje sa porukom (ne
    restartuje korisnikovu aplikaciju); rezultati su u `docs/SMOKE.md`
priority: low
tags:
  - faza-2
  - izvrsavanje
estimate: null
depends_on: []
checks: []
---

## Context
Jedini test koji koristi prave aplikacije i pretplatu (troši malo). Potvrđuje ceo lanac sa VectorCraft 0.9.0, PhotoCraft 0.7.0, Claude Code 2.1.x i Codex 0.162.x.

## What to do
`cargo xtask smoke` po kriterijumima. Ako aplikacija ne radi, pokreni je sa izolovanim profilom (env iz `docs/APLIKACIJE.md`, npr. `VECTORCRAFT_CONFIG_DIR` na privremeni folder), da se ne diraju korisnikova podešavanja i oporavak.

## Details
Pokreće se ručno, nikad iz `cargo xtask ci`.

## Out of scope
Automatski CI.
