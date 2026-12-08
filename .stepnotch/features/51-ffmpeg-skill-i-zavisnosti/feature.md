---
schema_version: 1
id: c76aac05-e75c-44b6-bd2d-95c259d2a255
slug: ffmpeg-skill-i-zavisnosti
title: ffmpeg-skill u CraftCrewu i instalacija zavisnosti
order: 51
status: in_progress
plan: 15-audit-i-kompletan-medijski-studio
---

Korisnik traži `ffmpeg-skill` u CraftCrewu i da CraftCrew sam instalira zavisnosti koje nedostaju (`ffmpeg-full` i druge). Odluke menadžera po auditu: registar zavisnosti s provjerom mogućnosti; skill ulazi kao zakačeno preuzimanje s SHA-256 u `~/.craftcrew/tools/`; agenti ga koriste kroz njegov vlastiti MCP server iza dva hub alata, `media_tools` i `media_run`, isto za Claude, Codex i Antigravity u sva četiri režima. Radi agent koji je radio taj audit.

Izvještaj audita ove oblasti: `.stepnotch/features/40-audit-po-oblastima/units/11-audit-ffmpeg-deps/iterations/01/report.md`.
