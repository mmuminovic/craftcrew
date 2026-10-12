---
schema_version: 1
id: c2ec5adf-48b6-4a68-845f-d722ce84c432
slug: prompt-bar-aplikacije-nacin-rada-agent-i-dozvole
title: 'Prompt bar: aplikacije, način rada, agent i dozvole'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Čipovi aplikacija (samo instalirane; neinstalirane sa „instaliraj“), način
    rada (Jedan agent za sve / Agent po aplikaciji), agent (Claude / Codex;
    „Oba“ onemogućeno sa objašnjenjem do Faze 4)
  - >-
    Režimi: „Samo čitanje“, „Standardno“, „Automatski“ i „Dangerously skip
    permissions“; izbor dangerous pravi zadatke sa `permission = dangerous`
  - >-
    Dok je dangerous izabran, traka je crveno uokvirena; ako je
    `confirm_dangerous` uključen, potvrda (`egui::Modal`) sa opcijom „Ne pitaj
    ponovo“
  - Cmd+Enter šalje; prazan prompt ili nijedna aplikacija → poruka o grešci
priority: high
tags:
  - faza-3
  - ui
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Jedno polje za prompt koje ide u izabrane aplikacije. Korisnik eksplicitno želi da ovde može da izabere „Dangerously skip permissions“.

## What to do
1. Kontrola `PromptBar` i zajednička `PermissionSelect` (koristi se i u Prenosu i Receptima).
2. Tooltip za dangerous: „Claude: `--dangerously-skip-permissions`, Codex: `--dangerously-bypass-approvals-and-sandbox`; u aplikacijama se ništa ne pita.“
3. Slanje → `run` preko IPC-a → obaveštenje i otvaranje zadatka.

## Details
`PermissionSelect` koristi `PermissionMode::label_sr()`.

## Out of scope
Podešavanja.
