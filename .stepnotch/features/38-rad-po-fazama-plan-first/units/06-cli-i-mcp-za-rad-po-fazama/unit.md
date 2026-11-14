---
schema_version: 1
id: 9a396212-3e12-412b-bc99-203f97c9f3e7
slug: cli-i-mcp-za-rad-po-fazama
title: CLI i MCP za rad po fazama
order: 6
status: done
current_iteration: 1
unit_base: 9ebf1db154c8c0ef2f9326b7f2561e15ba91fafa
git_base: 9ebf1db154c8c0ef2f9326b7f2561e15ba91fafa
acceptance:
  - >-
    `craftcrew session send --plan-first [--auto-accept] [--auto-next]` radi;
    auto zastavice bez --plan-first su greška
  - >-
    `session phases`, `session decide`, `session next`, `session auto` i
    `session cancel-project` rade, s `--json` i `--wait` gdje je navedeno
  - >-
    MCP ima `session_send`, `session_phases` i `decide_phase`; GUIDE §9 ih
    navodi s primjerom
  - >-
    Testovi CLI-ja i MCP-a s fake-agent/fake daemonom prolaze; `cargo xtask ci`
    prolazi
priority: normal
tags:
  - phases
  - cli
  - mcp
estimate: null
depends_on: []
checks: []
---

## Context
Sve što desktop aplikacija radi s fazama mora moći i iz terminala i iz korisnikovog
Claudea preko `craftcrew mcp`. Daemon ima IPC metode `phases.get`, `phases.decide`,
`phases.start_next`, `phases.cancel`, `phases.set_auto` i polja
`plan_first/auto_accept/auto_next` u `sessions.send`. CLI sesija je u
`apps/craftcrew/src/session_cmd.rs` (+ `lib.rs` za argumente), MCP alati u
`apps/craftcrew/src/mcp_control.rs` (danas bez alata za sesije).

## What to do
1. `craftcrew session send [--id <id>] --plan-first [--auto-accept] [--auto-next]
   "<message>"` (zastavice bez `--plan-first` su greška s jasnom porukom).
2. `craftcrew session phases <id> [--json]`: plan (preko
   `craftcrew_proto::phases::plain_text_plan`), stanje svake faze, zadnji izvještaj
   (`plain_text_report`) s putanjama fajlova i previewa, razlog zaustavljanja.
3. `craftcrew session decide <id> plan|<n> approve|improve|decline [--comment <text>]`
   (improve bez komentara je greška), `craftcrew session next <id>`,
   `craftcrew session auto <id> [--accept on|off] [--next on|off]`,
   `craftcrew session cancel-project <id>`.
4. `--wait` na `send`, `decide` i `next`: prati dok projekat ne stane na odluci ili ne
   završi i ispiše izvještaj (kao postojeće praćenje taska).
5. MCP alati u `mcp_control.rs`: `session_send` (prompt, apps, folders, agent,
   permission, `plan_first`, `auto_accept`, `auto_next`), `session_phases`,
   `decide_phase` (opis alata: "ask the user before deciding, unless they told you to
   decide"). Ažuriraj tabelu alata u `docs/GUIDE.md` §9 i dodaj primjer.
6. Testovi: CLI argumenti i ispis (postojeći CLI testovi u `apps/craftcrew/tests/`),
   MCP lista alata i pozivi u `apps/craftcrew/tests/mcp_control.rs`, sa fake
   daemonom/fake-agentom iz testkit-a; privremeni `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`.

## Details
- Svi tekstovi i poruke na engleskom; doc komentar na vrhu `lib.rs` s novim komandama.
- `--json` vraća `ProjectInfo` iz `crates/proto/src/ipc.rs` neizmijenjen.
- Bez panike; greške daemona se ispisuju i daju exit 1.

## Out of scope
Logika faza u daemonu, UI, skillovi.
