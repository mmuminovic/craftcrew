---
schema_version: 1
id: bda2018e-093a-44e6-bd8a-2b5bb6589e41
slug: agenti-po-aplikaciji-i-koordinator
title: Agenti po aplikaciji i koordinator
order: 21
status: in_progress
plan: 08-crew-sesije
---

Umjesto jednog agenta za sve aplikacije sesije, sesija može imati po jednog agenta za svaku aplikaciju: svaki sa svojim razgovorom (nastavlja se iz poruke u poruku) i samo alatima svoje aplikacije, a zajednički kontekst je dnevnik `crew.md`. Poruke koje traže više aplikacija idu preko koordinatora: on napravi plan, daemon ga izvrši preko agenata aplikacija, koordinator složi odgovor. Zavisi od feature-a "Kontekst sesije i potrošnja" (dnevnik, `context_tokens`, svjež start).
