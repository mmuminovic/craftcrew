---
schema_version: 1
total_features: 16
total_units: 57
completed_units: 0
updated_at: '2026-10-12T09:48:21.297Z'
---

# Orkestar — plan (Rust)

Detaljna arhitektura i tvrda pravila: `docs/ARHITEKTURA.md`. Pravila za agente: `AGENTS.md`.

| Faza | Šta donosi | Taskova |
|---|---|---|
| 1 — Jezgro (CLI) | Cargo workspace po ArtCraft konvencijama, registar projekata, samo pretplata, režimi dozvola (uklj. Dangerously skip permissions), adapteri za Claude i Codex, AGENTS.md za Claude bez diranja repoa, worktree izolacija, `ork run` | 23 |
| 2 — Desktop aplikacija (egui) | `ork daemon` + Unix socket, egui/craft-ui aplikacija sa uživo tokom, prompt bar sa izborom dozvola, diff i spajanje | 9 |
| 3 — Prenos koda i MCP hub | `ork copy/port/sync/search`, Orkestar MCP server, upravljanje instaliranim aplikacijama (DMG) preko kontrolnog kanala | 12 |
| 4 — Recepti i kombinacije | TOML recepti, unakrsni pregled, bolji od dva, prenos u sve, audit dupliranja, pipeline kroz aplikacije | 10 |
| Kasnije (backlog) | macOS .app, launchd, pregled sa telefona | 3 |

Red je fokusiran na Fazu 1 — sledeća faza se otključava sa `stepnotch plan focus <plan>`.
