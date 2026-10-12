---
schema_version: 1
id: 1b212181-260f-4395-9a57-16b6779fbf66
slug: osnova-projekta
title: Osnova projekta
order: 1
status: in_progress
plan: 01-faza-1-temelj-i-aplikacije-cli
---

## Osnova projekta

Temelj repoa: Rust Cargo workspace po konvencijama ArtCraft repoa (edition 2024, resolver 3, zabrana panic-a i `unsafe` lint-ovima, `cargo xtask ci`), konfiguracija u `~/.orkestar/config.toml`, radni prostor `~/Orkestar/` i SQLite skladište. Orkestar upravlja ZVANIČNIM ArtCraft aplikacijama iz DMG-a i nikad ne menja njihov kod; arhitektura i tvrda pravila su u `docs/ARHITEKTURA.md`.
