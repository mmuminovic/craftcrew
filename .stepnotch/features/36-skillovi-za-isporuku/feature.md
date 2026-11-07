---
schema_version: 1
id: 49d6da8d-614e-4e36-a965-998aaa48fc5c
slug: skillovi-za-isporuku
title: Skillovi za isporuku sa svim aplikacijama
order: 36
status: in_progress
plan: 13-nove-artcraft-aplikacije
---

Skillovi koji agentu kažu kako da sa 16 aplikacija napravi i preda gotov posao: koja aplikacija za šta, prezentacije,
poslovni dokumenti, izvještaji sa podacima, PDF za predaju, 3D proizvod, tehnički crteži, paket za predaju klijentu, i
recepti koji ih kombinuju. Skillovi su `skills/<ime>/SKILL.md` (+ `reference.md`), na engleskom, kratki i operativni, koriste
samo CraftCrew MCP alate i zvanične `<app>__…` alate (`skills/README.md`); svaki je u `crates/core/src/skills.rs` `BUILTIN`, a
vizuelni u `COMPANIONS` sa `typography`. Komande u skillovima su primjeri iz `docs/APPS.md` (agent ih prvo provjeri sa
`app_commands`).
