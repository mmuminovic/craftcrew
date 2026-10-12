---
schema_version: 1
total_features: 16
total_units: 56
completed_units: 0
updated_at: '2026-10-12T08:52:51.310Z'
---

# Orkestar — plan

Detaljna arhitektura i tvrda pravila: `docs/ARHITEKTURA.md`.

| Faza | Šta donosi | Taskova |
|---|---|---|
| 1 — Jezgro (CLI) | registar projekata, samo pretplata, režimi dozvola (uklj. Dangerously skip permissions), adapteri za Claude i Codex, worktree izolacija, `ork run` broadcast | 23 |
| 2 — Kontrolna tabla | `ork serve`, web UI sa uživo streamom, prompt bar sa izborom dozvola, diff i spajanje | 9 |
| 3 — Prenos koda i MCP hub | `ork copy/port/sync/search`, Orkestar MCP server, upravljanje aplikacijama preko MCP-a | 12 |
| 4 — Recepti i kombinacije | YAML recepti, unakrsni pregled, bolji od dva, prenos u sve, audit dupliranja, pipeline kroz aplikacije | 10 |
| Kasnije (backlog) | Tauri desktop, launchd | 2 |

Red je fokusiran na Fazu 1 — sledeća faza se otključava sa `stepnotch plan focus <plan>`.
