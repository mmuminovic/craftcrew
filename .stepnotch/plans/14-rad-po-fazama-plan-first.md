---
schema_version: 1
id: 0f97a37c-b7dd-42fe-8224-3046134181bb
slug: rad-po-fazama-plan-first
title: Rad po fazama (Plan first)
order: 14
status: active
created_at: '2026-11-14T13:52:51.230Z'
goal: >-
  Ideja i format su preuzeti iz AI-StepNotcha (plan → jedinica → izvještaj →
  Approve / Improve / Decline, auto-accept i auto-next), ali se ne koristi sam
  StepNotch alat: on je vezan za git, diffove i ugrađeni terminal, a CraftCrew
  već sam pokreće agente i ima sesije, verzijske foldere (`<app>/v<K>/`),
  dnevnik `crew.md`, kviz i koordinatora. Zato je "faza" ovdje jedna poruka
  sesije (njeni verzijski folderi su njeni fajlovi), a "diff" je vizuelni
  pregled (contact sheet, preview, screenshotovi). Plan i izvještaji su Markdown
  u folderu sesije s jednim fenced JSON blokom za mašinu, po uzoru na postojeći
  `craftcrew-questions`. Pretpostavke koje treba provjeriti: (1) tačna značenja
  auto modova uzeta su iz StepNotcha — Auto-accept sam odobrava plan i faze,
  Auto-next sam pokreće sljedeću fazu nakon odobrenja; oba zajedno vode do kraja
  bez zaustavljanja; (2) "zaključavanje" odobrenih faza provodi se uputom agentu
  i provjerom heševa nakon svake faze, ne zabranom pisanja u hubu (to bi bilo
  mnogo veće); (3) odbijeni verzijski folderi ostavljaju rupu u brojevima
  verzija, što `layout::tidy` danas ne očekuje — unit 3 to rješava eksplicitno;
  (4) MCP danas nema alate za sesije, pa unit 6 dodaje samo tri alata za faze.
  Prijedlog za velike zahtjeve ("Plan first?") je namjerno jednostavna
  heuristika u UI-ju. Unit 2 (`## Phases` u skillovima) je nezavisan i može ići
  prvi ili paralelno.
---

Ideja i format su preuzeti iz AI-StepNotcha (plan → jedinica → izvještaj → Approve / Improve / Decline, auto-accept i auto-next), ali se ne koristi sam StepNotch alat: on je vezan za git, diffove i ugrađeni terminal, a CraftCrew već sam pokreće agente i ima sesije, verzijske foldere (`<app>/v<K>/`), dnevnik `crew.md`, kviz i koordinatora. Zato je "faza" ovdje jedna poruka sesije (njeni verzijski folderi su njeni fajlovi), a "diff" je vizuelni pregled (contact sheet, preview, screenshotovi). Plan i izvještaji su Markdown u folderu sesije s jednim fenced JSON blokom za mašinu, po uzoru na postojeći `craftcrew-questions`. Pretpostavke koje treba provjeriti: (1) tačna značenja auto modova uzeta su iz StepNotcha — Auto-accept sam odobrava plan i faze, Auto-next sam pokreće sljedeću fazu nakon odobrenja; oba zajedno vode do kraja bez zaustavljanja; (2) "zaključavanje" odobrenih faza provodi se uputom agentu i provjerom heševa nakon svake faze, ne zabranom pisanja u hubu (to bi bilo mnogo veće); (3) odbijeni verzijski folderi ostavljaju rupu u brojevima verzija, što `layout::tidy` danas ne očekuje — unit 3 to rješava eksplicitno; (4) MCP danas nema alate za sesije, pa unit 6 dodaje samo tri alata za faze. Prijedlog za velike zahtjeve ("Plan first?") je namjerno jednostavna heuristika u UI-ju. Unit 2 (`## Phases` u skillovima) je nezavisan i može ići prvi ili paralelno.
