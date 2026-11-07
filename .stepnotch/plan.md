---
schema_version: 1
total_features: 37
total_units: 138
completed_units: 134
updated_at: '2026-11-07T19:19:42.433Z'
---

# Orkestar — plan (samo Orkestar, zvanične ArtCraft aplikacije)

Orkestar upravlja zvaničnim ArtCraft aplikacijama iz DMG-a preko njihovog kontrolnog kanala i MCP-a; kod ArtCraft aplikacija se ne menja. Arhitektura: `docs/ARHITEKTURA.md`. Skica: https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB

| Faza | Šta donosi | Taskova |
|---|---|---|
| 1 — Temelj i aplikacije (CLI) | workspace, daemon, `docs/APLIKACIJE.md`, otkrivanje i pokretanje zvaničnih aplikacija sa kontrolnim kanalom, `ork app` komande, spisak komandi po verziji, ažuriranja i instalacija | 12 |
| 2 — AI agenti | samo pretplata, režimi dozvola (uklj. Dangerously skip permissions) za agente i aplikacije, adapteri, Orkestar MCP hub, odobrenja, `ork run` | 17 |
| 3 — Desktop aplikacija (egui) | ekrani iz skice: Aplikacije, prompt bar, Zadaci, Ažuriranja, Podešavanja, Audit, Istorija | 8 |
| 4 — Prenos i kombinacije | prebacivanje fajlova između aplikacija, TOML recepti, gotovi recepti, „Oba“ preko headless sesija | 12 |
| Kasnije (backlog) | Orkestar kao .app/DMG, launchd, pregled sa telefona, panel u EffectCraft-u | 4 |
| SoundCraft | osma aplikacija (DAW), prenos i rizične komande, skill music-for-video, promo-video sa muzikom (grana `skills-marketing`, testovi na Macu) | 4 |
| UI/UX skillovi | design system, ekrani po tipu proizvoda i UX audit za FigCraft (grana `skills-marketing`) | 3 |
| Marketing skillovi | mehanizam skillova (folder sesije, izbor po sesiji) i 8 skillova za marketinški foto/video + 2 recepta (grana `skills-marketing`) | 11 |
| Nove ArtCraft aplikacije | PdfCraft, WordCraft, DeckCraft, GridCraft, CADCraft, TextureCraft, MaterialCraft, SolidCraft; UI po grupama; skillovi i recepti za isporuku (grana `new-artcraft-apps`) | 23 |

Red je fokusiran na Fazu 1 — sledeća faza se otključava sa `stepnotch plan focus <plan>`.
