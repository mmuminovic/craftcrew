---
schema_version: 1
id: cd9bb800-d1df-40cf-b8ce-b48a6e0ef906
slug: politika-dozvola-za-aplikacije
title: Politika dozvola za aplikacije
order: 2
status: done
current_iteration: 1
unit_base: 4ebb42c30a27d260f2999a6e8a16cedd29b1dfca
git_base: 4ebb42c30a27d260f2999a6e8a16cedd29b1dfca
acceptance:
  - >-
    `decide(mode, app, poziv, razvrstavanje)` vraća `Allow`, `NeedsApproval {
    razlog }` ili `Deny { razlog }` po tabeli iz `docs/ARHITEKTURA.md`,
    pokriveno tabelarnim testovima za sva 4 režima
  - >-
    U `read` režimu prolaze samo metode i komande za čitanje; nepoznata komanda
    se odbija
  - >-
    U `standard` režimu rizične radnje (gašenje, zatvaranje bez čuvanja,
    snimanje preko postojećeg fajla van `~/Orkestar`, brisanje, instalacija
    plug-in-a) traže odobrenje; u `auto` se odbijaju; u `dangerous` sve prolazi
  - >-
    Putanje u parametrima se proveravaju (postojeći fajl van `~/Orkestar` =
    rizično snimanje preko fajla)
priority: high
tags:
  - faza-2
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Agent ne treba da može da, na primer, zatvori korisnikov dokument bez čuvanja, osim ako korisnik to dozvoli ili je izabrao „Dangerously skip permissions“.

## What to do
1. `orkestar-core::policy`: ulaz je režim, aplikacija, metoda kontrolnog kanala ili komanda (`engine.execute` + id) sa parametrima i razvrstavanje iz `capabilities`; izlaz je odluka sa razlogom na srpskom.
2. Prepoznavanje parametara-putanja (ključevi tipa `path`, `file`, `out`, `dest` — liste iz `docs/APLIKACIJE.md`).
3. Režim po aplikaciji: eksplicitni režim zadatka važi za sve aplikacije; bez njega svaka aplikacija koristi svoj `default_permission`, pa globalni.

## Details
Odluke se ne keširaju između zadataka; `Always for task` iz odobrenja (kasniji task) pamti se samo za taj zadatak.

## Out of scope
Sam MCP hub i UI za odobravanje.
