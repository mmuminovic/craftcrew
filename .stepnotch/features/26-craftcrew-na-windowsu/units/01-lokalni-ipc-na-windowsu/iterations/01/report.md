---
schema_version: 1
iteration: 1
intent: initial
summary: 'craftcrew-ipc: transport iza interfejsa (Unix socket / Windows named pipe preko interprocess), ime pipe-a iz CRAFTCREW_HOME, lock daemona na std file locks; cargo check za windows-msvc i -gnu prolazi'
created_at: 2026-10-19T16:00:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - 'Windows transport je samo kompajliran (`cargo check` i `clippy` za `x86_64-pc-windows-msvc` / `-gnu`), nije pokrenut. Na Windows mašini treba proveriti povezivanje, push-eve, `shutdown` i ponašanje `flush` (FlushFileBuffers čeka da druga strana pročita).'
  - 'Windows pipe-ovi u `interprocess` nemaju timeout-e ni `shutdown`, pa stream radi neblokirajuće i sam čeka do 20 ms između provera. To je mala latencija i malo CPU-a po konekciji u praznom hodu. Ako se pokaže skupo, može se preći na overlapped I/O.'
  - 'Testovi servera (`server::tests`) rade samo na Unixu, jer koriste prava fajla soketa i sirov `UnixStream`. Na Windowsu se za sada izvršava samo `pipe_names_follow_the_home`.'
---

## Šta je urađeno

**`crates/ipc/src/transport.rs`** (novo):
- `Stream` (`Read + Write`, `connect`, `try_clone`, `shutdown`, `set_write_timeout`) i `Listener`
  (`bind`, neblokirajući `accept`) imaju isti interfejs na obe platforme.
  - Unix: tanak omotač oko `UnixStream` / `UnixListener`, sa pravima 0600 i neblokirajućim
    accept-om. Ponašanje je isto kao ranije.
  - Windows: `interprocess::local_socket` (named pipe `\\.\pipe\craftcrew-<hash>`, bez našeg
    `unsafe`). Stream je neblokirajući: čitanje čeka sa pauzom koja raste od 1 do 20 ms, posle
    `shutdown` na bilo kom klonu vraća EOF, a `BrokenPipe` se čita kao EOF. Pisanje čeka do
    write timeout-a (`TimedOut`), a posle `shutdown` daje `BrokenPipe`.
- `pipe_name(socket_path)` daje `craftcrew-<FNV-1a 64 putanje soketa>`. Isti je u svakom build-u,
  a razlikuje se po `CRAFTCREW_HOME`. Test je pokriven objavljenim FNV test vektorima.

**`client.rs` / `server.rs`** koriste `transport::Stream` / `Listener` umesto `UnixStream` /
`UnixListener`. Protokol, `frame.rs`, `Handler`, `Server` i `Client` API su isti. Provera dužine
putanje soketa važi samo na Unixu.

**Daemon lock** (`crates/daemon/src/lib.rs`): `rustix::fs::flock` je zamenjen sa
`std::fs::File::try_lock` / `try_lock_shared` (Rust 1.89+, workspace traži 1.95). To je `flock`
na Unixu i `LockFileEx` na Windowsu, pa je ponašanje isto.

**Zavisnosti**:
- `interprocess = "2.4"` je u `[workspace.dependencies]`, a u `craftcrew-ipc` samo pod
  `[target.'cfg(windows)'.dependencies]`;
- `cargo xtask no-api` (OK, 514 paketa) i `cargo xtask layers` (OK, 14 crate-ova) prolaze.

**Provere**:
- `cargo test -p craftcrew-ipc`: 10 testova, svi postojeći IPC testovi i novi test imena pipe-a;
- `cargo check -p craftcrew-ipc --target x86_64-pc-windows-msvc` i `--target x86_64-pc-windows-gnu`
  prolaze, a clippy `-D warnings` za `-gnu` je čist;
- clippy `-D warnings` za ceo workspace (macOS) je čist;
- testovi daemona, UI veze i CLI-ja (`cli`, `apps`) su pokrenuti, jer zavise od IPC-a i lock-a.

**Dokumentacija**: `docs/ARCHITECTURE.md` (dijagram, red za `craftcrew-ipc` i IPC po platformi:
socket, pipe, ime, čekanje, lock).
