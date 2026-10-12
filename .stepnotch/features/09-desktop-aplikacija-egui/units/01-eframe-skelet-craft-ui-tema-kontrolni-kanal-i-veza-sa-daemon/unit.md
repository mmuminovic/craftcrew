---
schema_version: 1
id: 18da10ef-0a0d-443b-b15a-8ede1e0cbccb
slug: eframe-skelet-craft-ui-tema-kontrolni-kanal-i-veza-sa-daemon
title: 'eframe skelet, craft-ui tema, kontrolni kanal i veza sa daemonom'
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `cargo run -p orkestar` otvara prozor u craft-ui temi sa indikatorom veze;
    ako daemon ne radi, aplikacija ga pokreće
  - >-
    `--control 7990` sluša JSON linije na 127.0.0.1 sa metodama `ui.screenshot`
    (PNG) i `ui.state`, po uzoru na vectorcraft `crates/ui-egui/src/control.rs`
  - >-
    `cargo xtask layers` potvrđuje da `orkestar-ui-egui` zavisi samo od proto +
    ipc
  - >-
    `egui_kittest` test renderuje glavni prozor bez daemona (prazno stanje sa
    porukom)
priority: normal
tags:
  - faza-2
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Osnova za sve ekrane aplikacije.

## What to do
1. `crates/ui-egui` (`orkestar-ui-egui`) i `apps/orkestar` (eframe). `eframe` sa istim feature-ima kao `apps/vectorcraft/Cargo.toml` u vectorcraft-u; `craft-ui` kao git zavisnost sa istim `rev` kao u vectorcraft-u (samo čitaj te fajlove).
2. Raspored: gornja traka (Orkestar, bedževi pretplata Claude/Codex, mesto za „Zaustavi sve“), levi meni (Projekti, Zadaci, Prenos, Recepti, Aplikacije, Podešavanja, Audit) preko `craft-ui` kontrola (tabs/docking/buttons/theme).
3. IPC klijent u pozadinskoj niti → kanal → stanje aplikacije; `ctx.request_repaint()` na svaki push.
4. Kontrolni kanal (samo uz `--control`, samo 127.0.0.1).

## Details
Prouči `vectorcraft/crates/ui-egui/src/control.rs` (samo čitanje) i prati isti format JSON linija.

## Out of scope
Sadržaj ekrana (sledeći taskovi).
