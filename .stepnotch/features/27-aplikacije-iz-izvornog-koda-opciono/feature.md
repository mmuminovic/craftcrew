---
schema_version: 1
id: 295ce72e-0d91-4631-815d-3a3c631cda89
slug: aplikacije-iz-izvornog-koda-opciono
title: Aplikacije iz izvornog koda (opciono)
order: 27
status: in_progress
plan: 11-linux-i-windows
---

Za developera: umesto zvaničnog paketa, CraftCrew klonira repo aplikacije u svoj folder, prebaci se na tag izdanja, izgradi ga sa `cargo build --release --locked` i rezultat stavi u isti raspored kao prenosivu instalaciju (`~/.craftcrew/apps/<app>/<v>-src/`). Posle toga pokretanje, gašenje, ažuriranje i vraćanje verzije rade isto. Uključuje se po aplikaciji sa `apps.<app>.source = "git"`. Nikad ne dira repoe u `~/Desktop/experiments/*craft`.
