---
schema_version: 1
id: 1ecbfcee-7a93-4c20-872d-c0225dd8588e
slug: nove-verzije-aplikacija-bez-rucnog-dopisivanja
title: Nove verzije ArtCraft aplikacija bez ručnog dopisivanja komandi
order: 29
status: in_progress
plan: null
---

Korisnik je 24. 10. 2026. kroz CraftCrew ažurirao svih osam aplikacija (VectorCraft 0.14.0 → 0.16.0,
PhotoCraft 0.12.0 → 0.15.1, LightCraft 0.11.0 → 0.13.0, DesignCraft 0.11.0 → 0.12.0, EffectCraft
0.14.0 → 0.16.0, FilmCraft 0.10.0 → 0.12.0, FigCraft 0.9.0 → 0.10.0, SoundCraft 0.11.0 → 0.12.1).
Ručna provjera je pokazala da ništa nije pokvareno: nijedna komanda nije uklonjena, MCP alati i
flagovi kanala su isti. Ali do toga se došlo ručno, a lista komandi nove verzije stiže u bazu tek
kad se aplikacija prvi put pokrene s kanalom.

Cilj: kad god se instalira nova verzija, CraftCrew sam odmah povuče komande i MCP alate te verzije,
sam pokaže šta je novo u odnosu na prethodnu, i na nove komande sumnjivih imena (koje pravila po imenu
ne prepoznaju kao rizične) traži odobrenje dok ih korisnik ne pregleda. Klijent kanala postaje otporan
na aplikacije koje zatvaraju neaktivne konekcije, bez dopisivanja `catalog.rs`. Usput se popravljaju
dvije stvari koje je provjera našla (LightCraft konekcija, PhotoCraft konture) i osvježava
`docs/APPS.md`.
