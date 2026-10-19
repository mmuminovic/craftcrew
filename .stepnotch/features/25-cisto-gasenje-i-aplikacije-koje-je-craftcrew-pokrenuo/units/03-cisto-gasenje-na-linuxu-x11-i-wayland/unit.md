---
schema_version: 1
id: f083b5a4-0ad5-46c2-b032-25f450260a03
slug: cisto-gasenje-na-linuxu-x11-i-wayland
title: Čisto gašenje na Linuxu (X11 i Wayland)
order: 3
status: done
current_iteration: 1
unit_base: 8829ff5e38e37eff53a4c215529f071db81b38cc
git_base: 8829ff5e38e37eff53a4c215529f071db81b38cc
acceptance:
  - >-
    Na Linuxu sa X11 `Quit::Os` i aplikacija bez kanala se gase preko `wmctrl -i
    -c` za prozore tog pid-a
  - >-
    Bez `wmctrl` i na čistom Waylandu poruka objašnjava šta korisnik može da
    uradi; ništa se ne ubija
  - >-
    Parsiranje `wmctrl -lp` i građenje komandi imaju unit testove koji prolaze i
    na macOS-u
  - '`always_on` na Linuxu daje jasnu poruku umesto greške `launchctl`'
  - '`docs/APPS.md` › Clean quit opisuje Linux'
priority: normal
tags:
  - linux
  - lifecycle
estimate: null
depends_on: []
checks: []
---

## Context
`crates/craft/src/manage.rs::ask_to_quit` gasi preko kanala (`Quit::Method`,
`Quit::Command`, `Quit::MethodIfClean`), a za `Quit::Os` (PhotoCraft, FigCraft, SoundCraft)
i za aplikacije bez kanala koristi macOS `osascript … quit`, jer prolazi kroz zatvaranje
prozora koje pita za nesačuvane izmene (`docs/APPS.md` › Clean quit). Na Linuxu nema
`osascript`. SIGTERM bi winit/egui aplikaciju ugasio bez pitanja, pa se šalje samo uz
`--force`.

## What to do
1. Uvedi `OsQuit` strategiju po platformi u `manage.rs`. macOS ostaje na `quit_with_osascript`,
   a Linux dobija `quit_with_window_manager`.
2. Linux X11 (`DISPLAY` postavljen i `XDG_SESSION_TYPE != "wayland"`, ili aplikacija radi
   preko XWayland-a): `wmctrl -lp` daje prozore sa pid-om, a za svaki prozor tog pid-a se
   zove `wmctrl -i -c <window id>`. To šalje `_NET_CLOSE_WINDOW`, kao klik na X, i aplikacija
   pita za izmene. Ne čeka se na odgovor.
3. Ako `wmctrl` nije instaliran, javi grešku za ljude: „install wmctrl (`sudo apt install
   wmctrl`) so CraftCrew can close <App> the regular way, or close its window yourself; `--force`
   ends it without asking“.
4. Wayland bez XWayland prozora: nema univerzalnog načina, pa vrati istu vrstu greške bez
   `wmctrl` predloga. `ManageError::Quit` sa porukom je dovoljan; ne uvodi novu varijantu ako
   nije potrebna.
5. `ManageConfig` dobija `wmctrl: PathBuf` (podrazumevano `wmctrl` iz `PATH`), a `osascript`
   i `launchctl` se koriste samo na macOS-u.
6. `always_on` (`launchctl setenv`) na Linuxu vraća „not supported on this platform“. Na
   Linuxu se kanal ionako pali kroz CraftCrew-ovo pokretanje.

## Details
- Parsiranje izlaza `wmctrl -lp` (kolone: id, desktop, pid, host, naslov) je čista funkcija
  sa unit testovima. Testiraju se i prozori drugih pid-ova i prazan izlaz.
- Komande se grade kao `Vec<String>` (kao `quit_script`), da bi se testirale bez pokretanja.
- Za kod pod `cfg(target_os = "linux")` napravi da se bar parsiranje i izbor strategije
  testiraju na macOS-u (strategija kao parametar).
- Nikad SIGTERM/SIGKILL bez `--force`.
- Ažuriraj tabelu u `docs/APPS.md` › Clean quit kolonom ili napomenom „Linux“.

## Out of scope
Windows gašenje (celina „CraftCrew na Windowsu“). Evidencija pokrenutih aplikacija.
