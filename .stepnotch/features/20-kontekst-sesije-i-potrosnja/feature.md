---
schema_version: 1
id: 3d57fab5-1420-45b5-8619-f02e047cdc5c
slug: kontekst-sesije-i-potrosnja
title: Kontekst sesije i potrošnja
order: 20
status: in_progress
plan: 08-crew-sesije
---

Sesija danas nastavlja isti Claude razgovor (`--resume`) za svaku poruku, pa kontekst stalno raste i svaki korak je skuplji; CraftCrew ne zna koliki je kontekst niti da li je keš pogođen jer `input_tokens` sabira sve. Ova tri unita daju mjerenje, zajednički dnevnik sesije i automatski svjež start agenta kad kontekst postane prevelik.
