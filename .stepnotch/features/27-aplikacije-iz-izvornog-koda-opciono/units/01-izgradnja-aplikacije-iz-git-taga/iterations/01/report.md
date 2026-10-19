---
schema_version: 1
iteration: 1
intent: initial
summary: 'Izgradnja iz git taga: apps.<app>.source/repo/git_ref, craft::source (klon u ~/.craftcrew/src, checkout taga, cargo build --release --locked, <v>-src u prenosivom rasporedu, current tek na kraju), craftcrew build, install/update sa source=git; testovi sa lokalnim git repoom i lažnim cargo-om'
created_at: 2026-10-19T19:00:00Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - 'Vraćanje verzije i ekran Ažuriranja za izgradnje iz izvornog koda su sledeća jedinica. `prepare_portable` Rollback poredi imena foldera sa verzijom (`0.9.0` naspram `0.9.0-src`), pa to tamo treba popraviti.'
  - 'Pravi `cargo build` neke ArtCraft aplikacije nije pokrenut (testovi ga ne smeju pokretati). Imena paketa `<app>` i `<app>-cli` sam proverio samo čitanjem `default-members` u Cargo.toml za vectorcraft i photocraft.'
  - 'Za izgradnju je dodat `InstallAction::Build` (`build`) i `InstallPlan.build` (`SourceBuild { repo, git_ref }`). Daemon `updates.prepare` prima `git_ref`; ref (iz `--ref`, `apps.<app>.git_ref` ili poslednjeg izdanja) se prenosi kao `Release` čiji je `tag` ref, i čuva se za `apply` kao kod instalacije.'
---

## Šta je urađeno

**Konfiguracija** (`AppConfig`, `DEFAULT_TOML` sa primerom i komentarima): `source = "release" |
"git"` (`AppSource` u proto, a nepoznata vrednost je greška „allowed values: release, git“),
`repo` i `git_ref`. `config set apps.<app>.source|repo|git_ref` radi. `AppSettings` u craft-u
nosi `source`, `repo` i `git_ref`. Sa `source = "git"`, `ScanConfig::find` traži aplikaciju u
prenosivom rasporedu, i na macOS-u.

**`crates/craft/src/source.rs`**:
- `prepare_build`:
  - proverava `git --version` i `cargo --version`; bez cargo-a poruka je „cargo was not found:
    install Rust from https://rustup.rs, then try again“;
  - ref je `release.tag`, a verzija je ref bez `v`;
  - koraci: clone ili fetch, checkout, `cargo build --release --locked -p <app> -p <app>-cli`
    (sa putanjom loga), kopiranje u `apps/<app>/<v>-src`, čišćenje starih verzija i
    gašenje/ponovno pokretanje;
  - `InstallPlan.build = Some(SourceBuild { repo, git_ref })`.
- `execute_build`:
  - `git clone --filter=blob:none <repo> ~/.craftcrew/src/<app>` ili
    `git fetch --tags --force origin`;
  - `git checkout --detach <tag>`; ako taga nema, poruka navodi „newest tags“;
  - `git rev-parse HEAD`, pa cargo sa `CARGO_TARGET_DIR=src/<app>/target`;
  - kopiranje u `.staging-<v>-src`, manifest (`source: "git"`, `repo`, `git_ref`, `commit`),
    `rename`, i tek tada `current = <v>-src`, pa čišćenje starih verzija;
  - izlaz git-a i cargo-a ide u `~/.craftcrew/logs/build/<app>-<v>.log`, a koraci kroz
    `Reporter`.
  - Kad build pukne, javlja se `InstallError::BuildFailed` sa poslednjih 20 linija loga i putanjom
    do njega (na Linuxu i napomena o sistemskim bibliotekama), a ništa se ne menja.

**Install tok** (`install.rs`):
- `prepare` šalje `Build`, kao i `Install`/`Update` sa `source = "git"`, u `prepare_build`;
- `change` šalje plan sa `build` u `execute_build`;
- `Setup` je dobio `src_dir` i `build_logs`, a `Tools` je dobio `git` i `cargo` (daemon:
  `CRAFTCREW_GIT` / `CRAFTCREW_CARGO`).
- Paths ima `Dir::Src` (`src`).

**CLI**: `craftcrew build <app> [--ref <TAG>] [--yes]` (pomoć opisuje šta radi i šta treba). Plan i
rezultat glase „<App>: build <v> from source“ / „<App> <v> is built from source: <put>“.
`craftcrew install|update` sa `source = "git"` grade isto. UI ima naslove za `Build` („Build <App>
<v> from source?“, „Confirm build“).

**Testovi** (lokalni `git init` repo i lažni `cargo` iz testkit-a: `make_fake_git_repo`,
`fake_cargo`; bez mreže, bez pravog build-a):
- `crates/craft/tests/source_build.rs`:
  - `a_build_from_a_tag`: plan, klon na tagu (detached), `1.0.0-src` sa oba programa, manifest
    (commit taga), `current`, log, status i pokretanje (fake-craft igra verziju 1.0.0), pa drugi
    build (fetch) dok aplikacija radi, sa `old_path` i čuvanjem prethodne verzije;
  - `a_failed_build_changes_nothing`: pokvaren cargo daje kraj loga (linije 11–30), putanju, isti
    `current` i nikakve ostatke; tag kog nema daje spisak najnovijih tagova; bez cargo-a poruka
    upućuje na rustup.
- `apps/craftcrew/tests/build.rs::craftcrew_build_from_a_tag`: `config set …source svn` je
  greška, a `craftcrew build vectorcraft --ref v1.0.0 --yes` preko daemona pravi `1.0.0-src` sa
  manifestom, `current` i logom, i `apps status` pokazuje 1.0.0.
- `source::tests::names_and_helpers`, test ključeva konfiguracije i test foldera.

**Dokumentacija**: `docs/APPS.md` › Building from source (nova sekcija) i `docs/ARCHITECTURE.md`
(`apps/<app>/<v>-src`, `src/`, `logs/build/`, modul `source`).
