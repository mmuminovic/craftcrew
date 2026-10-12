---
schema_version: 1
id: 8bdd3a3d-2ae3-4218-ab4a-98c8aa0c7c16
slug: eframe-skelet-craft-ui-tema-kontrolni-kanal-i-veza-sa-daemon
title: 'eframe skelet, craft-ui tema, kontrolni kanal i veza sa daemon-om'
order: 1
status: done
current_iteration: 1
unit_base: 1e4e5b5b854a880adaea305eac4217580d5b80e0
git_base: 1e4e5b5b854a880adaea305eac4217580d5b80e0
acceptance:
  - >-
    `cargo run -p orkestar` otvara prozor u craft-ui temi: gornja traka
    (Orkestar, bedževi pretplata Claude/Codex, mesto za „Zaustavi sve“), levi
    meni (Aplikacije, Zadaci, Prenos, Recepti, Ažuriranja, Podešavanja, Audit);
    ako daemon ne radi, aplikacija ga pokreće
  - >-
    `--control 7990` sluša JSON linije na 127.0.0.1 sa `ui.screenshot` (PNG) i
    `ui.state`, po uzoru na vectorcraft `crates/ui-egui/src/control.rs`
  - >-
    `cargo xtask layers` potvrđuje da `orkestar-ui-egui` zavisi samo od proto +
    ipc
  - '`egui_kittest` test renderuje glavni prozor bez daemon-a (stanje sa porukom)'
priority: normal
tags:
  - faza-3
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Osnova za sve ekrane aplikacije.

## What to do
1. `crates/ui-egui` i `apps/orkestar`; `eframe` sa istim feature-ima kao `apps/vectorcraft/Cargo.toml` u vectorcraft-u; `craft-ui` kao git zavisnost sa istim `rev` (samo čitaj te fajlove).
2. IPC klijent u pozadinskoj niti → kanal → stanje aplikacije; `ctx.request_repaint()` na svaki push.
3. Kontrolni kanal samo uz `--control`, samo 127.0.0.1.

## Details
Prouči `vectorcraft/crates/ui-egui/src/control.rs` (samo čitanje) i prati isti format.

## Out of scope
Sadržaj ekrana.
