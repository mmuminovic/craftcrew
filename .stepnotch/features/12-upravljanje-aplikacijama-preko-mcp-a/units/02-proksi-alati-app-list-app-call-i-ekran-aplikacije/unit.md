---
schema_version: 1
id: 7be9ca12-3a91-4ad2-a28e-af3ad36a2acb
slug: proksi-alati-app-list-app-call-i-ekran-aplikacije
title: 'Klijent kontrolnog protokola, proksi alati i ekran Aplikacije'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`ControlClient` govori kontrolni protokol (JSON linije: `{"id","method","params"}` → `{"id","ok","result"|"error"}`), uključujući `auth` sa tokenom za PhotoCraft i ponovno povezivanje posle 30 s neaktivnosti'
  - 'Izmene se nikad ne šalju automatski ponovo posle greške u prenosu (poruka „operacija je možda izvršena“); samo metode za čitanje smeju jedan automatski pokušaj'
  - 'Orkestar MCP alati `app_list`, `app_call(app, method, params)` i `app_screenshot(app)` rade nad instaliranim aplikacijama bez `-cli`; testirano lažnim kontrolnim serverom iz testkit-a'
  - 'Ekran „Aplikacije“: instalirana verzija i verzija u repou, status kanala, start/stop/restart, forma za poziv metode sa JSON parametrima, pregled snimka ekrana'
priority: normal
tags:
  - faza-3
  - mcp
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Pošto `.app` iz DMG-a nema `-cli`, Orkestar razgovara sa aplikacijama direktno preko kontrolnog protokola — po uzoru na PhotoCraft „bridge“ (`photocraft/docs/control-protocol.md`, samo čitanje).

## What to do
1. `orkestar-core::apps::ControlClient` (sinhroni `std::net::TcpStream`, samo loopback): `auth` po potrebi, pozivi sa timeout-om 55 s, ponovno povezivanje, `call_read` (jedan retry) i `call` (bez retry-a).
2. Proksi u `orkestar-mcp`: `app_list` (aplikacije, verzije, status, metode iz `docs/APLIKACIJE.md` ili iz metode za listanje ako je protokol ima), `app_call`, `app_screenshot` (PNG kao MCP image sadržaj).
3. Ako je podešen `cli_path` (raspakovan `-cli` zip iz release-a ili PATH), ponudi i bogatije alate preko `<app>-cli mcp --connect` / `--bridge`.
4. IPC metode + ekran „Aplikacije“ u `orkestar-ui-egui` (snimak preko `egui::Image` iz bajtova).

## Details
Upozori kada se instalirana verzija razlikuje od verzije u repou — metode opisane u repou možda ne postoje u starijoj instaliranoj verziji.

## Out of scope
Recepti nad aplikacijama (Faza 4).
