---
schema_version: 1
id: 3f1c2a9e-7b0d-4e55-9a61-2d8c4e0b7a11
slug: priprema-za-nove-aplikacije
title: Priprema za nove aplikacije
order: 32
status: in_progress
plan: 13-nove-artcraft-aplikacije
---

Prije nego što CraftCrew dobije osam novih aplikacija (PdfCraft, WordCraft, DeckCraft, GridCraft,
CADCraft, TextureCraft, MaterialCraft, SolidCraft), kod mora da prestane da pretpostavlja da ih ima
tačno osam, da su sve na `github.com/storytold`, da im je bundle id `ai.storyteller.<app>` i da svi
kanali govore isti dijalekt (`engine.execute`, port iz env-a, token na jedan od dva načina). Činjenice
o novim aplikacijama su u `.stepnotch/research/<app>/facts.md` (sa izvorima `<repo>/<path>@v<ver>:<line>`),
sirovi spiskovi komandi u `.stepnotch/research/<app>/commands.json`, MCP alati u `tools.json`.
