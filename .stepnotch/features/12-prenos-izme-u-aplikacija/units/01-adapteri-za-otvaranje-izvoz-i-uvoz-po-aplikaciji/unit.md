---
schema_version: 1
id: ffb6c5d4-cad0-4d94-8bc6-c5e7f5ddc187
slug: adapteri-za-otvaranje-izvoz-i-uvoz-po-aplikaciji
title: 'Adapteri za otvaranje, izvoz i uvoz po aplikaciji'
order: 1
status: done
current_iteration: 1
unit_base: 35337e92ce0285f068a7cebab0662f7307027d35
git_base: 35337e92ce0285f068a7cebab0662f7307027d35
acceptance:
  - >-
    Za svih 6 aplikacija postoje adapteri: novi dokument, otvori fajl, izvezi
    (formati), uvezi/postavi u dokument, sačuvaj kao — sa komandama i
    parametrima iz `docs/APLIKACIJE.md`
  - >-
    Pri radu se svaka komanda proverava u `engine.commands` instalirane verzije;
    nedostajuća komanda označava radnju kao nepodržanu (bez pada)
  - Tabelarni testovi protiv `fake-craft` fixture-a za svih 6 aplikacija
priority: normal
tags:
  - faza-4
  - prenos
estimate: null
depends_on: []
checks: []
---

## Context
Deterministički prenos (bez AI) je brz i predvidiv, ali zavisi od tačnih komandi svake aplikacije.

## What to do
`orkestar-craft::adapters`: trait `CraftAdapter { new_doc, open, export(formats), import_or_place, save_as }`; implementacija po aplikaciji; provera prema `capabilities`.

## Details
Formati po aplikaciji iz dokumenta (npr. VectorCraft SVG/PDF/PNG, PhotoCraft PNG/JPG/TIFF/PSD).

## Out of scope
CLI i UI za prenos.
