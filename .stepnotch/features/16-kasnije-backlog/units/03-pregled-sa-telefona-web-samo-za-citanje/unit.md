---
schema_version: 1
id: 877a5265-3902-4e09-bdce-0d85e4b059c4
slug: pregled-sa-telefona-web-samo-za-citanje
title: Pregled sa telefona (web samo za čitanje)
order: 3
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Opcioni mali HTTP server u daemon-u (isključen podrazumevano) prikazuje
    stanje zadataka i aplikacija samo za čitanje
  - >-
    Sluša samo na 127.0.0.1 i zahteva token; pristup sa telefona preko SSH
    tunela ili Tailscale-a (opisano u README)
priority: normal
tags:
  - kasnije
  - daemon
estimate: null
depends_on: []
checks: []
---

## Context
Ponekad je dovoljno sa telefona videti da li su zadaci gotovi.

## What to do
`ork daemon --web <port>`: jedna HTML stranica (server-side) sa listom zadataka; token u `~/.orkestar/web-token`.

## Details
Samo čitanje — bez pokretanja i odobravanja preko weba.

## Out of scope
Upravljanje sa telefona.
