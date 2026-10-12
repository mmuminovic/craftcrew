---
schema_version: 1
id: dc63daed-87f5-41ea-ad90-52a92b383621
slug: zvanicne-aplikacije-otkrivanje-i-upravljanje
title: 'Zvanične aplikacije: otkrivanje i upravljanje'
order: 4
status: in_progress
plan: 01-faza-1-temelj-i-aplikacije-cli
---

## Zvanične aplikacije: otkrivanje i upravljanje

Orkestar pronalazi ArtCraft aplikacije instalirane iz DMG-a (na ovoj mašini `/Applications/VectorCraft.app` 0.9.0 i `/Applications/PhotoCraft.app` 0.7.0), pokreće ih sa kontrolnim kanalom na jedinstvenim portovima i šalje im komande. Ne koristi `cargo` ni repoe. Aplikacija otvorena iz Dock-a nema kanal, pa je Orkestar ponovo pokreće sa kanalom tek uz potvrdu korisnika.
