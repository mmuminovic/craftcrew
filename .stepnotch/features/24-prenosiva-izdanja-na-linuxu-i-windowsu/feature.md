---
schema_version: 1
id: b42afefa-d962-49ca-b3cc-b5b488b51137
slug: prenosiva-izdanja-na-linuxu-i-windowsu
title: Prenosiva izdanja na Linuxu i Windowsu
order: 24
status: in_progress
plan: 11-linux-i-windows
---

Na Linuxu i Windowsu CraftCrew ne instalira aplikacije klasično (deb/rpm/msi). Iz zvaničnog GitHub izdanja uzima prenosivi paket (Linux `.tar.gz` sa `bin/` i `share/`, Windows `-portable.zip`), proverava ga prema `SHA256SUMS.txt` i raspakuje u `~/.craftcrew/apps/<app>/<v>/`. Ažuriranje i vraćanje verzije menjaju samo pokazivač `current`. macOS i dalje radi sa `.app` iz DMG-a, kao do sada.
