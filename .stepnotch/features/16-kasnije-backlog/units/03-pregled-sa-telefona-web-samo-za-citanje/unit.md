---
schema_version: 1
id: bba3dc80-17ff-4ef0-9330-7fe82aefb138
slug: pregled-sa-telefona-web-samo-za-citanje
title: Pregled sa telefona (web samo za čitanje)
order: 3
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Opcioni mali HTTP server u daemonu (isključen podrazumevano) prikazuje
    stanje zadataka samo za čitanje
  - >-
    Sluša samo na 127.0.0.1 i zahteva token; pristup sa telefona ide preko SSH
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
Desktop aplikacija ne može da se otvori sa telefona; ponekad je dovoljno samo videti da li su zadaci gotovi.

## What to do
1. `ork daemon --web <port>`: jedna HTML stranica (server-side render, bez JS frameworka) sa listom zadataka i stanjima; osvežavanje na 10 s.
2. Token u `~/.orkestar/web-token`, prosleđuje se kao `?token=`.

## Details
Samo čitanje — nema pokretanja, spajanja ni odbacivanja preko weba.

## Out of scope
Upravljanje zadacima sa telefona.
