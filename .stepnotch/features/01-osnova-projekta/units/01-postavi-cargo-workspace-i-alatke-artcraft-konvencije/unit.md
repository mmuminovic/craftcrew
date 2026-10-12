---
schema_version: 1
id: 8845b64d-367e-4f58-b8be-41e4db3e0264
slug: postavi-cargo-workspace-i-alatke-artcraft-konvencije
title: Postavi Cargo workspace i alatke (ArtCraft konvencije)
order: 1
status: done
current_iteration: 1
unit_base: 06a3e0fb37d138039fdcd603e108f6502a8cba86
git_base: 06a3e0fb37d138039fdcd603e108f6502a8cba86
acceptance:
  - '`cargo xtask ci` prolazi (fmt --check, clippy -D warnings, testovi, layers)'
  - >-
    `cargo run -p ork -- --help` prikazuje pomoć sa opisom na srpskom, a
    `--version` vraća verziju
  - >-
    Workspace lints zabranjuju
    `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!`/`unreachable!` van
    testova i `unsafe_code`, isto kao u vectorcraft-u
  - >-
    Postoje crates/proto, crates/craft, crates/core, crates/testkit, apps/ork i
    xtask; ostali crate-ovi iz arhitekture se dodaju tek kad ih neki task treba
priority: high
tags:
  - faza-1
  - osnova
estimate: null
depends_on: []
checks: []
---

## Context
Orkestar je Rust program iz kog korisnik upravlja zvaničnim ArtCraft aplikacijama preko Claude Code-a i Codex-a (vidi `docs/ARHITEKTURA.md`). Treba da izgleda i radi kao ostale Craft aplikacije. Ovo je prvi task: prazan repo postaje ispravan Cargo workspace.

## What to do
1. Root `Cargo.toml`: `[workspace]` sa `resolver = "3"`, `members = ["crates/*", "apps/*", "xtask"]`; `[workspace.package]` sa `edition = "2024"`, `rust-version = "1.95"`; `[workspace.dependencies]` za `serde` (derive), `serde_json`, `thiserror = "2"`, `log`, `env_logger`, `clap` (derive), `toml`, `toml_edit`, `rusqlite` (feature `bundled`), `rustix` (features `process`, `fs`), `plist`, `tempfile`, `escargot`, `proptest`.
2. `[workspace.lints]` prepiši iz `~/Desktop/experiments/vectorcraft/Cargo.toml` (samo čitaj): `unsafe_code = "deny"`, clippy `dbg_macro = "warn"` i `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable` = `"deny"`. `clippy.toml` i `rustfmt.toml` istovetni kao u vectorcraft-u.
3. Crate-ovi (svaki `[lints] workspace = true`, nasleđuje `edition`/`rust-version`): `crates/proto` (`orkestar-proto`), `crates/craft` (`orkestar-craft` — sve o ArtCraft aplikacijama), `crates/core` (`orkestar-core`), `crates/testkit` (`orkestar-testkit`) — `lib.rs` sa doc komentarom o ulozi.
4. `apps/ork`: binar `ork` (clap derive), opis na srpskom, `--version`.
5. `xtask` + `.cargo/config.toml` alias `xtask = "run --package xtask --"`:
   - `cargo xtask ci`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo xtask layers`
   - `cargo xtask layers`: preko `cargo metadata --format-version 1` proveri da ništa osim `orkestar-ui-egui` i `apps/orkestar` ne zavisi od `egui`/`eframe`, i da `orkestar-ui-egui` ne zavisi od `orkestar-core` (pravilo važi i dok ti crate-ovi ne postoje)
6. `README.md`: pasus o projektu + „Razvoj“ (`cargo xtask ci`, `cargo install --path apps/ork` za globalni `ork`).
7. `.gitignore`: `/target`, `*.db`, `.DS_Store`.
8. Integracioni test u `apps/ork/tests/`: `CARGO_BIN_EXE_ork --version`.

## Details
- Testovi smeju `unwrap` (clippy.toml); integracioni test fajlovi počinju sa `#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` kao u ArtCraft repoima.
- Bez tokio i bez async-a.

## Out of scope
Konfiguracija, baza, daemon, aplikacije, UI.
