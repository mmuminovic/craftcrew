---
schema_version: 1
id: 6b0e2f8a-4c1d-4f3e-8a57-9d2c1e7b3a40
slug: nove-artcraft-aplikacije
title: Nove ArtCraft aplikacije i skillovi za isporuku
order: 13
status: active
created_at: '2026-11-07T13:30:00.000Z'
goal: >-
  Osam ArtCraft aplikacija koje CraftCrew još nema (PdfCraft, WordCraft,
  DeckCraft, GridCraft, CADCraft, TextureCraft, MaterialCraft i SolidCraft iz
  zajednice) kao punopravne aplikacije CraftCrew-a, UI za 16 aplikacija u
  grupama, i skillovi i recepti za isporuku prezentacija, dokumenata,
  izvještaja, PDF-a, 3D prikaza proizvoda, tehničkih crteža i završnog paketa za
  klijenta.
---

## Nove ArtCraft aplikacije

Grana `new-artcraft-apps`; StepNotch sa AutoAccept, AutoNext, AutoCommit i AutoPush. Provjera svakog unita je
`cargo xtask ci` (Mac).

Spisak je iz ArtCraft Launchera (`storytold/craft-launcher` `crates/core/src/catalog.rs`, 18 aplikacija) i izdanja na
GitHubu (2026-11-07). Ne integrišu se: **ArtCraft Studio** (`storytold/artcraft`, AI app bez macOS paketa u izdanju i bez
kontrolnog kanala), **Craft Anything** (alat za razumijevanje softvera, ne za izradu materijala), **AniCraft** (još bez
izdanja).

Činjenice o novim aplikacijama skupljene su čitanjem repoa na tagu izdanja i headless pokretanjem zvaničnog CLI-ja
(GUI nije pokretan): `.stepnotch/research/<app>/facts.md`, `commands.json`, `tools.json`.

Šta se razlikuje od postojećih osam (zato feature 32 ide prvi):
- SolidCraft je na `github.com/tangency-labs`, bundle id `io.tangencylabs.solidcraft`, CLI i u `.app`-u.
- Tokeni: GridCraft/TextureCraft/MaterialCraft auth-first iz env-a; CADCraft i WordCraft — token/ključ koji aplikacija sama
  napiše u fajl; SolidCraft u svakom zahtjevu (kao FilmCraft).
- TextureCraft i MaterialCraft govore `command.run`/`command.list` i nemaju env za port ni `app.quit`.
- PdfCraft: desktop kanal je JSON-RPC sa kontrolnim fajlom i samo `ui.*`; sav rad sa PDF-om ide kroz headless
  `pdfcraft-cli mcp` u folderu zadatka.
- Portovi CraftCrew-a: CADCraft 7983, DeckCraft 7984, GridCraft 7985, WordCraft 7986, TextureCraft 7987,
  MaterialCraft 7988, SolidCraft 7989 (dokumentovani portovi se sudaraju sa VectorCraft 7979, PhotoCraft 7878,
  DesignCraft 7981 i CraftCrew 7990).

| Feature | Šta donosi | Unitova |
|---|---|---|
| 32 Priprema | vlasnik izdanja i grupe, brojanje bez osmice, novi tokeni/portovi/gašenje, dijalekt `command.run`, headless aplikacije | 4 |
| 33 Kancelarijske | DeckCraft, GridCraft, WordCraft, PdfCraft | 4 |
| 34 3D i CAD | CADCraft, SolidCraft, TextureCraft, MaterialCraft | 4 |
| 35 UI | Aplikacije po grupama, izbor aplikacija, headless kartica | 1 |
| 36 Skillovi | craftcrew-basics, pitch-deck, business-documents, data-report, pdf-delivery, product-3d, technical-drawing, delivery-handoff + creative-review, 4 recepta | 9 |
| 37 Provjera | SMOKE.md, headless probe instaliranih CLI-jeva, ci + check-windows | 1 |
