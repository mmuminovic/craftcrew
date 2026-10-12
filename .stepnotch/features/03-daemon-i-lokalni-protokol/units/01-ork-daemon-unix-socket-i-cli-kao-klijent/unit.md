---
schema_version: 1
id: 3faa6c51-88f7-4d6b-84cc-56878b5fc1cd
slug: ork-daemon-unix-socket-i-cli-kao-klijent
title: 'ork daemon, Unix socket i CLI kao klijent'
order: 1
status: done
current_iteration: 1
unit_base: 187370cf4413c7959996514630bfbaaaf8335d95
git_base: 187370cf4413c7959996514630bfbaaaf8335d95
acceptance:
  - >-
    `orkestar-proto` definiše zahteve, odgovore i push poruke; `orkestar-ipc`
    ima okvir (JSON linije), klijenta i server
  - >-
    Prvi `ork` poziv pokreće daemon u pozadini; sledeći pozivi koriste isti
    daemon; drugi daemon odbija start (lock fajl), a zastareli socket se čisti
  - >-
    Socket ima prava 0600, `~/.orkestar` 0700; tri klijenta istovremeno rade bez
    greške (test)
  - '`ork daemon --status`, `ork daemon --stop` i `ork daemon --foreground` rade'
priority: high
tags:
  - faza-1
  - daemon
estimate: null
depends_on: []
checks: []
---

## Context
Daemon mora da postoji od početka: veze sa aplikacijama (portovi, PhotoCraft token, ponovno povezivanje) drži jedan proces, a kasnije i `ork mcp` (koji pokreće agent, ne `ork`) mora da stigne do njih.

## What to do
1. `orkestar-proto::ipc`: `Request { id, method, params }`, `Response { id, result | error { message } }`, `Push` (`Event { task_id, event }`, `Task(TaskSummary)`, `App(AppStatus)`, `Approval(ApprovalRequest)`), `hello` sa verzijom protokola.
2. `crates/ipc` (`orkestar-ipc`, zavisi samo od proto): `Client` (sinhroni zahtevi + `subscribe()` → `Receiver<Push>`), `Server` (nit po konekciji, trait `Handler`).
3. `crates/daemon` (`orkestar-daemon`): registar metoda; log u `~/.orkestar/logs/daemon.log`.
4. `ork daemon [--foreground] [--stop] [--status]`; svaka druga komanda: poveži se ili pokreni daemon (`--foreground` u novoj grupi procesa) i sačekaj `hello` (timeout 5 s).

## Details
Metode dodaju kasniji taskovi; ovde samo `hello`, `status`, `config.get/set` (da `ork config` ide kroz daemon).

## Out of scope
Desktop aplikacija.
