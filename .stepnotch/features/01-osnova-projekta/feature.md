---
schema_version: 1
id: 662b8dd4-4f73-4f84-8a33-34f29f2e96ef
slug: osnova-projekta
title: Osnova projekta
order: 1
status: pending
plan: 01-faza-1-jezgro-cli
---

## Osnova projekta

Temelj repoa: Rust Cargo workspace po konvencijama ArtCraft repoa (edition 2024, resolver 3, zabrana panic-a i `unsafe` lint-ovima, `cargo xtask ci`), konfiguracija u `~/.orkestar/config.toml` i SQLite skladište. Arhitektura i tvrda pravila su u `docs/ARHITEKTURA.md` (samo pretplate, bez API-ja; ciljni repoi se ne diraju; testovi ne troše pretplatu; nikad panic u isporučenom kodu).
