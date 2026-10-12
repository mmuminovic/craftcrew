---
schema_version: 1
iteration: 1
intent: initial
summary: Cargo workspace (edition 2024, resolver 3, lints bez panic-a/unsafe), 4 crate-a, CLI ork, xtask ci/layers, README i .gitignore; cargo xtask ci prolazi
created_at: 2026-10-12T10:45:46Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "clippy.toml je doslovna kopija vectorcraft-ovog, pa njegov komentar upućuje na `AGENTS.md › Robustness`, a toga odeljka ovde nema (pravila su u `AGENTS.md › Pravila`). Ostavljeno tako jer task traži istovetan fajl."
  - "Clap-ove poruke o greškama (npr. `error: unexpected argument ...`) ostaju na engleskom; clap nema prevode. Pomoć (`--help`) je na srpskom."
  - "`override_usage = \"ork [OPCIJE]\"` u apps/ork/src/main.rs treba dopuniti (npr. `ork [OPCIJE] <KOMANDA>`) kad se dodaju prve podkomande."
---

## Šta je urađeno

- **Root `Cargo.toml`**: `resolver = "3"`, `members = ["crates/*", "apps/*", "xtask"]`,
  `[workspace.package]` sa `version = "0.1.0"`, `edition = "2024"`, `rust-version = "1.95"`.
  `[workspace.dependencies]`: interni crate-ovi (`orkestar-proto/craft/core/testkit` po
  putanji) i spoljni: `serde` (derive), `serde_json`, `thiserror 2`, `log`, `env_logger 0.11`,
  `clap 4.6` (derive), `toml 1.1`, `toml_edit 0.25`, `rusqlite 0.40` (`bundled`), `rustix 1.1`
  (`process`, `fs`), `plist 1.10`, `tempfile 3`, `escargot 0.5`, `proptest 1`. Verzije su
  najnovije sa crates.io (`cargo info`), sve sa MSRV ≤ 1.95.
- **`[workspace.lints]`** kao u vectorcraft-u: `unsafe_code = "deny"`, clippy
  `dbg_macro = "warn"`, `unwrap_used`/`expect_used`/`panic`/`todo`/`unimplemented`/
  `unreachable` = `"deny"`. `clippy.toml` i `rustfmt.toml` kopirani doslovno iz vectorcraft-a
  (`allow-*-in-tests`, `max_width = 150`, `use_small_heuristics = "Max"`).
  Provereno: privremena funkcija u `orkestar-core` sa `unwrap`, `expect`, `panic!`, `todo!`,
  `unimplemented!`, `unreachable!`, `dbg!` i `unsafe` blokom → `cargo clippy -D warnings`
  prijavljuje svih 8 grešaka (vraćeno posle provere).
- **Crate-ovi** `crates/proto`, `crates/craft`, `crates/core`, `crates/testkit`: svaki ima
  `[lints] workspace = true`, nasleđuje `version`/`edition`/`rust-version`, `publish = false`
  i `lib.rs` sa doc komentarom o ulozi (sloj iz arhitekture). Ostali crate-ovi iz arhitekture
  nisu dodati.
- **`apps/ork`**: binar `ork` (clap derive). Pomoć je na srpskom: opis, `Upotreba:`,
  `Opcije:`, „Prikaži pomoć“ / „Prikaži verziju“ (sopstveni `-h/--help` i `-V/--version`
  umesto clap-ovih engleskih, preko `help_template`). `ork --version` → `ork 0.1.0`; `ork`
  bez argumenata ispisuje pomoć i vraća 0 (još nema komandi).
- **`xtask`** (`[lints] workspace = true`, bez `unwrap`/`expect`, samo `serde_json`) +
  `.cargo/config.toml` alias `xtask = "run --package xtask --"`:
  - `cargo xtask ci`: `cargo fmt --all --check` → `cargo clippy --workspace --all-targets
    -- -D warnings` → `cargo test --workspace` → `layers`; staje na prvoj grešci.
  - `cargo xtask layers`: čita `cargo metadata --format-version 1` (sa `resolve` grafom) i
    proverava **tranzitivno** (najkraći lanac se ispisuje u poruci) da do `egui`/`eframe`
    stižu samo `orkestar-ui-egui` i `orkestar`, i da `orkestar-ui-egui` ne dostiže
    `orkestar-core`. Računaju se normalne, build i sopstvene dev zavisnosti člana; dev
    zavisnosti zavisnosti se ne grade pa se ne računaju. Pravila rade i dok ti crate-ovi ne
    postoje. Ispis i poruke na srpskom.
  - 11 unit testova pravila (čist graf iz arhitekture, direktna/tranzitivna zavisnost,
    `ork` → `orkestar-ui-egui`, dev/build, ciklusi, parsiranje metadata, metadata bez
    `resolve`). End-to-end provereno sa privremenom lažnom `egui` path zavisnošću u
    scratchpad-u: `orkestar-craft → plotter → egui` je prijavljen, exit 1 (vraćeno).
- **Integracioni test** `apps/ork/tests/cli.rs` (počinje sa
  `#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]`): `--version` daje
  `ork <CARGO_PKG_VERSION>`, `--help` sadrži srpski opis i naslove, nepoznat argument pada.
- **`README.md`**: pasus o projektu + „Razvoj“ (`cargo xtask ci`, `cargo xtask layers`,
  `cargo run -p ork -- --help`, `cargo install --path apps/ork`).
- **`.gitignore`**: `/target`, `*.db`, `.DS_Store`. `Cargo.lock` se čuva u repou (binari).

## Provera

`cargo xtask ci` prolazi (fmt, clippy bez upozorenja, 14 testova, layers: „OK: 6 crate-ova,
nema prekršaja slojeva.“). `cargo run -p ork -- --help` i `--version` rade kako je opisano.

## Odluke

- Bez tokio/async; nijedan ArtCraft repo nije menjan (vectorcraft samo čitan).
- `no-api` provera nije deo ovog taska (dolazi u fazi 2), pa je `ci` nema.
