---
schema_version: 1
id: 025fbd94-8951-4201-931b-ae86ad5ccce2
slug: ork-daemon-unix-socket-i-protokol
title: 'ork daemon: Unix socket i protokol'
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `orkestar-proto` definiše zahteve, odgovore i događaje; `orkestar-ipc` ima
    okvir (JSON linije), klijenta i server
  - >-
    `ork daemon` drži jedan runner; socket ima prava 0600; drugi daemon odbija
    start dok prvi radi (lock fajl), a zastareli socket se čisti
  - >-
    Testovi: klijent pokreće zadatak (`fake-agent`) i prima događaje kroz
    pretplatu; tri klijenta istovremeno
  - >-
    Metode pokrivaju projekte (list/scan/set), zadatke (list/get/events/diff),
    run, merge/discard/continue/cancel/review, cancel_all, config get/set,
    doctor i audit
priority: normal
tags:
  - faza-2
  - daemon
estimate: null
depends_on: []
checks: []
---

## Context
Jedan red zadataka za sve interfejse, bez mrežnog servera.

## What to do
1. `orkestar-proto::ipc`: `Request { id, method, params }`, `Response { id, result | error { message } }`, `Push::Event { task_id, event }`, `Push::Task(TaskSummary)`, `Push::Queue(QueueStats)`; `hello` sa verzijom protokola.
2. `crates/ipc` (`orkestar-ipc`, zavisi samo od proto): `Client` (sinhroni zahtevi + `subscribe()` koji vraća `Receiver<Push>`), `Server` (nit po konekciji, trait `Handler`).
3. `crates/daemon` (`orkestar-daemon`): povezuje `Handler` sa `orkestar-core` runnerom; log u `~/.orkestar/logs/daemon.log`.
4. `ork daemon [--background] [--stop] [--status]`.

## Details
Socket se pravi sa `UnixListener` i odmah se postavljaju prava 0600; folder `~/.orkestar` 0700.

## Out of scope
Desktop aplikacija.
