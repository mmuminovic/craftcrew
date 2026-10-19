---
schema_version: 1
id: 7e6790f0-b936-4f06-9fd0-c0f7235fffa6
slug: lokalni-ipc-na-windowsu
title: Lokalni IPC na Windowsu
order: 1
status: done
current_iteration: 1
unit_base: 11d558ec5d5a807964dae8c78888b416a3d142e4
git_base: 11d558ec5d5a807964dae8c78888b416a3d142e4
acceptance:
  - >-
    IPC transport je iza interfejsa; na Unixu se ponaša isto i svi postojeći IPC
    testovi prolaze
  - >-
    `cargo check -p craftcrew-ipc --target x86_64-pc-windows-msvc` (ili `-gnu`)
    prolazi
  - Ime named pipe-a zavisi od `CRAFTCREW_HOME`
  - '`cargo xtask no-api` i `cargo xtask layers` prolaze sa novim crate-om'
  - '`docs/ARCHITECTURE.md` opisuje transport po platformi'
priority: normal
tags:
  - windows
estimate: null
depends_on: []
checks: []
---

## Context
`crates/ipc` (server `server.rs`, klijent `client.rs`) koristi Unix domain socket
`~/.craftcrew/craftcrew.sock` (`MAX_SOCKET_PATH = 103`). Daemon, CLI, desktop aplikacija i
MCP hub pričaju preko njega uokvirenim JSON porukama (`frame.rs`). Na Windowsu `std` nema
`UnixStream`/`UnixListener`. Ovo je prvi preduslov da CraftCrew uopšte radi na Windowsu.

## What to do
1. Uvedi transport iza malog interfejsa u `craftcrew-ipc` (`Listener`/`Stream`, koji
   implementiraju `Read + Write`). Na Unixu ostaje Unix socket. Na Windowsu je named pipe
   `\\.\pipe\craftcrew-<hash od CRAFTCREW_HOME>`, preko crate-a `interprocess`
   (`local_socket`), koji pokriva named pipes bez našeg `unsafe`.
2. `frame.rs`, `Server`, `Client` i `Handler` rade nad tim interfejsom, a protokol se ne menja.
3. Provera „daemon već radi“ (`craftcrew.lock` u `crates/daemon/src/lib.rs`) mora da radi i na
   Windowsu. Ako trenutni lock koristi `rustix::fs::flock`, uvedi `cfg` granu sa
   `std::fs::File::try_lock` (stabilno u Rust 1.89+; proveri `rust-version` u workspace-u) ili
   sa ekvivalentom iz `interprocess`/`fs4`.
4. Ime pipe-a je deterministično iz `CRAFTCREW_HOME`, tako da testovi sa privremenim home-om ne
   smetaju jedni drugima.

## Details
- Dodavanje crate-a je dozvoljeno, ali to ne sme biti API klijent. `cargo xtask no-api` i
  `cargo xtask layers` moraju da prođu. `interprocess` dodaj u `[workspace.dependencies]`.
- `unsafe` je zabranjen u našem kodu; crate-ovi ga smeju imati.
- Postojeći IPC testovi moraju da prođu na macOS-u i Linuxu. Za Windows je cilj da
  `cargo check -p craftcrew-ipc --target x86_64-pc-windows-msvc` prođe (instaliraj target sa
  `rustup target add`). Ako msvc check traži linker, koristi `x86_64-pc-windows-gnu`.
- Ažuriraj `docs/ARCHITECTURE.md` (IPC: transport po platformi).

## Out of scope
Ostali Unix-specifični delovi (sledeća jedinica). Lista procesa i gašenje na Windowsu.
Pakovanje CraftCrew-a za Windows (installer, potpis).
