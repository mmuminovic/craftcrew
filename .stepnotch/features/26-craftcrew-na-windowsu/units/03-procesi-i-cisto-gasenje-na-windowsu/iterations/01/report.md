---
schema_version: 1
iteration: 1
intent: initial
summary: 'Windows: lista procesa (PowerShell CIM, keš 0.8 s), is_alive (tasklist), čisto gašenje taskkill bez /F (WM_CLOSE), /F samo uz --force; čiste funkcije sa testovima; SMOKE koraci'
created_at: 2026-10-19T18:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - 'Ništa nije pokrenuto na Windowsu, samo `cargo xtask check-windows` (clippy `-D warnings` za x86_64-pc-windows-gnu) i unit testovi čistih funkcija na macOS-u. Ručna provera je u `docs/SMOKE.md` › Windows: processes and the clean quit.'
  - '`ManageConfig` je dobio samo `taskkill` (u daemonu `CRAFTCREW_TASKKILL`). `powershell` i `tasklist` se zovu iz `PATH` unutar `process::list` / `is_alive`, jer se ti pozivaju preko `ScanConfig` i na mestima bez `ManageConfig`. Ako zatreba, mogu se dodati u `ScanConfig`.'
  - 'Keš liste procesa (0.8 s) je procena, jer brzina PowerShell-a na Windowsu nije merena. `is_alive` u petlji čekanja posle gašenja poziva `tasklist` na svakih 100 ms, što na Windowsu može biti sporije.'
---

## Šta je urađeno

**`crates/craft/src/process.rs`**:
- `list()` na Windowsu: `cim_command(powershell)` (`powershell -NoProfile -NonInteractive -Command
  "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }"`),
  parsira se sa `parse_cim`, a procesi bez komandne linije se preskaču. Odgovor se čuva 0.8 s
  (`LIST_CACHE`), pa skeniranje svih aplikacija pita jednom. Na Unixu je `ps` kao ranije.
- `started_from(command, form, windows)`: na Windowsu putanja izvršnog fajla može biti pod
  navodnicima i velika i mala slova nisu bitna. `find_running` ga koristi sa `cfg!(windows)`.
  `executable_forms` skida `\\?\` sa kanonske putanje.
- `is_alive` na Windowsu: `tasklist_command` (`tasklist /FI "PID eq <pid>" /NH /FO CSV`) i
  `tasklist_has`.
- `taskkill_command(taskkill, pid, force)` daje `taskkill /PID <pid>`, a `/F` samo kad je `force`.
  `terminate` na Windowsu je `taskkill /F`. `run_words` pokreće komandu zadatu kao reči.
- Pokretanje (`own_process_group`: `CREATE_NEW_PROCESS_GROUP`, log, izvršni fajl iz prenosive
  instalacije) je već radilo iz prethodnih jedinica.

**`crates/craft/src/manage.rs`**:
- `OsQuit::Taskkill` za Windows (`os_quit`). `ask_to_quit` za `Quit::Os` i aplikacije bez kanala
  poziva `cfg.taskkill /PID <pid>` bez `/F` (WM_CLOSE) i vraća `QuitHow::WindowManager`. Kad ne
  uspe, poruka je „…; close <App>'s window yourself …; `--force` ends it without asking“.
- `--force` na Windowsu je `cfg.taskkill /F /PID`; na Unixu je i dalje SIGTERM.
- `ManageConfig.taskkill` (daemon: `CRAFTCREW_TASKKILL`, podrazumevano `taskkill`).

**Testovi** (macOS):
- `process::tests::windows_process_list`: CIM linije, sistemski procesi bez komandne linije,
  pokvarene linije, oblik komande;
- `process::tests::windows_paths_in_command_lines`: navodnici, velika i mala slova, `.bak`, druga
  putanja, nezatvoren navodnik; na Unixu velika i mala slova jesu bitna; `--control` sa
  razmakom u putanji;
- `process::tests::tasklist_and_taskkill`: `tasklist` CSV, INFO red, drugi pid, i `taskkill` bez
  `/F` / sa `/F`;
- `manage::tests::closing_on_windows_through_taskkill`: ceo `ask_to_quit` za PhotoCraft na
  platformi Windows sa lažnim `taskkill` skriptom. Poziv je tačno `/PID 4242` (nikad `/F`), a bez
  `taskkill` poruka kaže šta da se uradi.
- `the_way_to_close_a_window_on_each_platform` sada očekuje `Taskkill` za Windows.

**`cargo xtask check-windows`** prolazi (clippy `-D warnings`, uključujući `craftcrew-app`).

**Dokumentacija**:
- `docs/APPS.md` › Clean quit ima napomenu „Windows“ (PowerShell lista, poređenje putanje,
  `tasklist`, `taskkill` bez i sa `/F`, pokretanje);
- `docs/ARCHITECTURE.md` › Platforms ima ažurirane redove;
- `docs/SMOKE.md` ima novu sekciju „Windows: processes and the clean quit (by hand, not run yet)“
  sa koracima: pokretanje, gašenje uz pitanje o nesačuvanim izmenama, `--force` i gašenje sa
  daemonom.
