---
schema_version: 1
iteration: 1
intent: initial
summary: 'Linux: Quit::Os i aplikacije bez kanala se gase preko wmctrl -i -c (X11/XWayland); bez wmctrl i na Waylandu jasna poruka, ništa se ne ubija; always_on samo za macOS'
created_at: 2026-10-19T15:00:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - 'Kriterijum 1 je proveren lažnim `wmctrl` skriptom (unit test `closing_through_wmctrl`), ne pravim X11 serverom. Na pravom Linuxu sa X11/XWayland i pravim `wmctrl` nije pokrenuto.'
  - 'Test `without_a_way_to_close_its_window_nothing_is_killed` se preskače kad je `DISPLAY` postavljen (npr. Linux CI sa X-om), jer bi tada išao preko `wmctrl`.'
---

## Šta je urađeno

**`crates/craft/src/manage.rs`**
- `OsQuit { AppleScript, Wmctrl, Unavailable(reason) }` i `os_quit(os, DISPLAY, XDG_SESSION_TYPE)`:
  - macOS koristi `osascript`, kao i ranije;
  - Linux sa `DISPLAY` (X11, ili XWayland pod Waylandom) koristi `wmctrl`;
  - Linux bez `DISPLAY` (Wayland ili bez displeja) i Windows daju `Unavailable` sa razlogom.
  - Funkcija je čista, a platforma i promenljive su parametri, pa se testira na macOS-u.
- `ask_to_quit` kanal i dalje ima prednost. Za `Quit::Os` i aplikacije bez kanala bira
  strategiju; `Unavailable` daje `ManageError::Quit` sa porukom „… : close <App>'s window yourself
  (it asks about unsaved changes); `--force` ends it without asking“.
- `parse_wmctrl(output)` vraća `(id, pid)` iz kolona `wmctrl -lp`, a
  `close_commands(wmctrl, windows, pid)` gradi `[wmctrl, -i, -c, id]` samo za prozore tog pid-a.
  Obe su čiste funkcije.
- `quit_with_window_manager` poziva `wmctrl -lp`, pa `wmctrl -i -c` za svaki prozor procesa i ne
  čeka odgovor aplikacije:
  - bez `wmctrl`: „install wmctrl (`sudo apt install wmctrl`) so CraftCrew can close X the regular
    way, or close X's window yourself …“;
  - proces bez X prozora: „pid N has no X11 window CraftCrew can reach (a native Wayland window?);
    …“.
- `ManageConfig.wmctrl` je podrazumevano `wmctrl` iz `PATH`, a u daemonu `CRAFTCREW_WMCTRL`.
  `osascript` i `launchctl` su dokumentovani kao samo za macOS.
- `always_on` na drugim platformama vraća `ManageError::Unsupported`: „The channel from the Dock and
  Finder (`launchctl setenv`) is for macOS only; on this platform CraftCrew starts the apps with
  their channel itself (`craftcrew apps start`)“.
- SIGTERM se i dalje šalje samo uz `--force`.

**Proto / CLI**: `QuitHow::WindowManager`, a `craftcrew apps stop` ispisuje „<App> quit (its windows
closed through the window manager)“.

**Testovi** (svi na macOS-u):
- `manage.rs`:
  - `the_way_to_close_a_window_on_each_platform`;
  - `wmctrl_windows_and_close_commands` (drugi pid-ovi, prazan izlaz, smeće);
  - `closing_through_wmctrl` (lažni `wmctrl` beleži pozive: zatvara se samo prozor aplikacije;
    poruke kad nema X prozora i kad nema `wmctrl`);
  - `always_on_is_for_macos_only`.
- `crates/craft/tests/install_portable.rs::without_a_way_to_close_its_window_nothing_is_killed`:
  PhotoCraft iz prenosive instalacije na „Linuxu“ bez `DISPLAY`. `stop` vraća poruku, a proces
  ostaje živ; tek `--force` ga gasi.

**Dokumentacija**: `docs/APPS.md` › Clean quit ima napomenu „Linux“ (wmctrl, poruke, Wayland,
bez signala bez `--force`, `always-on`, `QuitHow::WindowManager`).
