---
schema_version: 1
iteration: 1
intent: initial
summary: SoundCraft kao osma aplikacija - enum, katalog (port 7801, SOUNDCRAFT_CONFIG_DIR, MCP --connect, headless roots, gašenje kroz macOS), fake-craft i release fixture-i, UI/CLI/MCP/config/recepti, docs/APPS.md poglavlje i spiskovi; testovi koji broje aplikacije ažurirani bez pokretanja.
created_at: '2026-10-17T09:40:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Testovi NISU pokretani (želja korisnika); samo `cargo check --all-targets` je prošao. Na Macu pokrenuti `cargo xtask ci`. Najvjerovatnija mjesta za ispravke: apps/craftcrew/tests/updates.rs (indeksi redova i broj zahtjeva), apps.rs (poravnanje kolone), ui-egui/tests/apps_screen.rs (broj dugmadi Install / Not installed)."
  - "Adapter je privremen (`Plan::Unsupported`); pravi prenos je u sljedećem unitu."
  - "Da li metoda kanala `app.quit` pita za čuvanje nije provjereno; CraftCrew gasi SoundCraft kroz macOS (Quit::Os)."
---

## Šta je urađeno

- `CraftApp::SoundCraft` (`soundcraft`, „SoundCraft“), katalog (`SoundCraft.app`,
  `ai.storyteller.soundcraft`, `soundcraft-cli`, `SOUNDCRAFT_CONTROL_PORT`, 7801, bez tokena,
  `SOUNDCRAFT_CONFIG_DIR`, `McpMode::Connect`, `Quit::Os`), `headless_args` sa automation
  rootovima, privremeni adapter i prazan spisak rizičnih komandi.
- fake-craft fixture `soundcraft/commands.json` (+ README), podrazumijevana verzija 0.7.0, release
  fixture iz stvarnog `v0.7.0`.
- Oznaka „Sd“ na Apps ekranu, demo, CLI pomoć, CraftCrew MCP `APPS`, tekst huba, šablon
  konfiguracije, recepti i `recipes/schema.json`, „eight apps“ u komentarima.
- `docs/APPS.md`: redovi u svim tabelama i poglavlje SoundCraft (paket, kanal, komande,
  instrumenti, MCP, izdanja); README, GUIDE, ARCHITECTURE.
- Testovi ažurirani na 8 aplikacija (doctor, apps, updates, scan, daemon, recipes, catalog, demo,
  apps_screen) — nisu pokretani.
