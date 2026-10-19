---
schema_version: 1
iteration: 1
intent: initial
summary: 'Workspace se kompajlira za Windows (cargo xtask check-windows: clippy -D warnings za x86_64-pc-windows-gnu, uključujući craftcrew-app); Unix delovi iza malih pomoćnih funkcija; PATHEXT; jasne poruke za funkcije samo za macOS'
created_at: 2026-10-19T17:00:00Z
criteria_met: [1, 3, 4, 5]
follow_ups:
  - 'Kriterijum 2: pun `cargo xtask ci` i `.stepnotch/ci-linux.sh` nisam pokrenuo (prema dogovoru; ci je isključen u stepnotch-u). Pokrenuti su testovi svih izmenjenih crate-ova (craft, agents, tts, core, ipc, daemon), CLI testovi `cli`, `apps`, `config`, `run` i `session_narrator`, `xtask layers`/`no-api` i clippy `-D warnings` za ceo workspace na macOS-u. Linux nije pokrenut.'
  - '`craftcrew-testkit` je izostavljen iz `check-windows`: lažne aplikacije i agenti (symlink-ovi, prava fajlova, `.app` bundle-ovi) služe samo Unix testovima.'
  - '`check-windows` koristi `-gnu` target i lažne `cc`/`ar` (za SQLite iz C izvora), jer na Macu nema Windows C kompajlera. To je samo provera; pravi build za Windows traži MSVC ili MinGW.'
  - 'Na Windowsu `is_alive` je za sada uvek `false`, a `--force` (`terminate`) vraća „not supported on Windows yet“. To rešava jedinica „Procesi i čisto gašenje na Windowsu“.'
  - 'Zaustavljanje agenta na Windowsu ide preko `taskkill /T` (`/F` za Kill), umesto stub-a koji je jedinica tražila; nije pokrenuto.'
  - 'Token na Windowsu nastaje iz `RandomState` ključeva (OS RNG preko std-a, heširano), jer nema `/dev/urandom`. Za lokalni token kanala je dovoljno, ali nije pravi CSPRNG API.'
---

## Šta je urađeno

**Pomoćne funkcije po platformi** (umesto `cfg` rasutog po logici):
- `craftcrew_craft::process`:
  - `is_alive` (Unix `kill 0`; Windows `false` za sada) i `terminate` (Unix SIGTERM; Windows
    greška „not supported on Windows yet“);
  - `own_process_group` (`setpgid` / `CREATE_NEW_PROCESS_GROUP`);
  - `create_private_dir` / `create_private_file` (0700/0600 na Unixu, obični fajlovi na Windowsu,
    sa komentarom o `%USERPROFILE%`);
  - `random_bytes` (`/dev/urandom` / `RandomState`).
  - `manage.rs` (token, pokretanje, `--force`) koristi ove funkcije, pa `rustix` i
    `std::os::unix` tu više ne trebaju.
- `craftcrew_agents::spawn`:
  - `GroupSignal { Interrupt, Terminate, Kill }`, `signal_process_group` (rustix / `taskkill /T`
    [`/F`]) i `group_exists`;
  - `AgentProcess::signal_group` sada prima `GroupSignal` umesto `rustix::Signal`;
  - `run.rs` (eskalacija INT → TERM → KILL) i `auth.rs` koriste te funkcije;
  - `exit_signal` postoji samo na Unixu;
  - `write_mcp_config` dobija 0600 samo na Unixu.
- `craftcrew_tts::private` (`create_dir`, `open_for_writing`, `restrict`) za ElevenLabs ključ i
  telo zahteva.
- `craftcrew-core`: `paths` (`~` je `$HOME` na Unixu, `std::env::home_dir()` /
  `%USERPROFILE%` na Windowsu; prava 0700 samo na Unixu), a `legacy` proverava stari Orkestar
  soket samo na Unixu.
- Daemon:
  - lock fajl ima 0600 samo na Unixu;
  - inode watchdog soketa (`socket_id`) postoji samo kad je soket fajl;
  - preview naratora ide preko `own_process_group` / `signal_process_group`.
- CLI `daemon_client` pokreće daemon u sopstvenoj grupi; na Windowsu sa
  `CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS`.
- `xtask bundle` (DMG) javlja „macOS only“.
- `rustix` je pod `[target.'cfg(unix)'.dependencies]` u craft, agents i daemon.

**PATHEXT**: `auth::program_names(name, pathext)` vraća `claude.com`, `claude.exe`, `.bat`, `.cmd`
po redu iz `PATHEXT`, pa golo ime; na Unixu samo ime. `locate_in` ih koristi, a na Windowsu je
izvršni svaki fajl. `spawn::is_codex` prepoznaje i `codex.cmd` / `codex.exe`, pa ChatGPT-only
argumenti važe i na Windowsu. Unit testovi: `program_names_follow_pathext` i
`codex_by_its_name_on_every_platform`.

**Funkcije samo za macOS na Windowsu** vraćaju jasnu grešku, bez panike:
- `always_on`: „for macOS only“ (prethodna jedinica);
- `install-cli` zip / `link_current`: „the macOS CLI zip … is not supported on Windows“;
- DMG instalacija: Windows ide kroz prenosivi paket;
- self-update `.app`: „… is for macOS: not supported on Windows“;
- `afconvert`: „needs macOS's afconvert: not supported on Windows (it stays MP3)“;
- `afplay` preview: „not supported on this platform yet“.

**`cargo xtask check-windows`** (`xtask/src/check_windows.rs`):
- proverava da je `x86_64-pc-windows-gnu` instaliran, inače kaže `rustup target add …`;
- pokreće `cargo clippy --workspace --exclude craftcrew-testkit --target x86_64-pc-windows-gnu
  -- -D warnings`, sa lažnim `cc`/`ar` (u `target/check-windows/`) za SQLite iz C izvora;
- prolazi, uključujući `craftcrew-app` (eframe i notify-rust se kompajliraju bez izmena);
- nije dodat u `ci`; pomenut je u `AGENTS.md` › Commands i u `cargo xtask help`.

**Dokumentacija**: `docs/ARCHITECTURE.md` › Platforms (tabela macOS/Linux/Windows i gde je kod po
platformi) i `AGENTS.md`.

**Provere (macOS)**: clippy `-D warnings` za ceo workspace sa svim target-ima; testovi navedeni
pod `follow_ups`; `cargo xtask check-windows`.
