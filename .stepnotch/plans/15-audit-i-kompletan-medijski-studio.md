---
schema_version: 1
id: 7b97446f-7fc5-4599-871c-6781e04e1059
slug: audit-i-kompletan-medijski-studio
title: Audit i kompletan medijski studio
order: 15
status: done
created_at: '2026-12-07T23:40:27.000Z'
goal: >-
  CraftCrew kao kompletna aplikacija za editovanje slika, editovanje videa i
  kreiranje slika i videa uz pomoć AI-a (Claude, Codex, Antigravity), samo kroz
  pretplate
---

Dva kruga. **Prvi:** detaljan audit aplikacije po oblastima, svaku oblast radi zaseban agent, svi u isto vrijeme; svaki agent piše izvještaj u svoj task i označava ga završenim. **Drugi:** menadžer čita izvještaje, bira poboljšanja i pravi nove taskove u ovom planu; isti agenti koji su radili audit oblasti rade i njene taskove, paralelno, svaki u svom git worktree-u, a menadžer spaja grane i pušta `cargo xtask ci`.

Cilj: CraftCrew kao kompletna aplikacija za editovanje slika, editovanje videa i kreiranje slika i videa uz pomoć AI-a (Claude, Codex, Antigravity), samo kroz pretplate. Uključuje pregled svih Claude skillova i pluginova na ovom računaru (šta od njih ide u CraftCrew), `ffmpeg-skill` i instalaciju zavisnosti koje nedostaju (`ffmpeg-full` i druge) iz samog CraftCrew-a.

Napomena o StepNotchu: alat vodi jedan task odjednom, a ovdje ih radi više agenata paralelno. Zato statuse taskova agenti postavljaju sami (pomoćna skripta koristi module samog alata), a menadžerov task ostaje `in_progress` do kraja da Auto-next u vieweru ne bi ubacivao promptove u terminal. `changes.md` i `review.md` se ne pišu.
