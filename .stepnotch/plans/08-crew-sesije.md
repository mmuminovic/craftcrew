---
schema_version: 1
id: 062fce8d-cb5f-4aef-901a-0597d44ca81b
slug: crew-sesije
title: Crew sesije
order: 8
status: active
created_at: '2026-10-16T20:22:44.451Z'
goal: >-
  Polazište je analiza sesije b3lq5m (14. 10.): 16,4M ulaznih tokena, od toga
  95% čitanja iz keša; kontekst je rastao od ~46K do ~324K tokena po koraku, a
  dva puta se keš potpuno izgubio (ponovni upis 106K i 294K tokena, oko
  četvrtine troška po API cijeni). Zato redoslijed: prvo mjerenje (keš i
  veličina konteksta odvojeno), pa dnevnik sesije `crew.md`, pa svjež start kad
  kontekst preraste granicu — ta tri donose uštedu i sa jednim agentom. Agenti
  po aplikaciji i koordinator su veći zahvat i dolaze poslije. Odluke koje sam
  donio sam, a možeš ih promijeniti: (1) globalni kontekst je fajl koji piše
  daemon (jedan pisac, bez trke), ne razgovor između agenata; (2) koordinator
  nema alate aplikacija — vraća JSON plan koji daemon izvršava, pa se radi kao
  kratak poziv bez screenshotova; (3) koordinator se pokreće samo za poruke koje
  traže više aplikacija, poruka za jednu aplikaciju ide pravo njenom agentu; (4)
  granica za svjež start je 150K tokena konteksta (procjena, nije mjerena —
  config `sessions.fresh_after_tokens`). Nesigurno: Codex ne javlja veličinu
  konteksta po zahtjevu nego zbir po pokretanju, pa granica za Codex radi samo
  približno (unit 1 to ostavlja kao `None` ako se ne može izračunati pošteno);
  brojevi migracija (009, 010, 011) pretpostavljaju da ništa drugo ne doda
  migraciju prije — unit uzima sljedeći slobodan broj. Uzrok dva promašaja keša
  u b3lq5m nije utvrđen i nije dio ovog plana (unit 1 samo čini promašaje
  vidljivim). Rad ide direktno na `main` (memorija: bez sporednih grana), commit
  bez pusha.
---

Polazište je analiza sesije b3lq5m (14. 10.): 16,4M ulaznih tokena, od toga 95% čitanja iz keša; kontekst je rastao od ~46K do ~324K tokena po koraku, a dva puta se keš potpuno izgubio (ponovni upis 106K i 294K tokena, oko četvrtine troška po API cijeni). Zato redoslijed: prvo mjerenje (keš i veličina konteksta odvojeno), pa dnevnik sesije `crew.md`, pa svjež start kad kontekst preraste granicu — ta tri donose uštedu i sa jednim agentom. Agenti po aplikaciji i koordinator su veći zahvat i dolaze poslije. Odluke koje sam donio sam, a možeš ih promijeniti: (1) globalni kontekst je fajl koji piše daemon (jedan pisac, bez trke), ne razgovor između agenata; (2) koordinator nema alate aplikacija — vraća JSON plan koji daemon izvršava, pa se radi kao kratak poziv bez screenshotova; (3) koordinator se pokreće samo za poruke koje traže više aplikacija, poruka za jednu aplikaciju ide pravo njenom agentu; (4) granica za svjež start je 150K tokena konteksta (procjena, nije mjerena — config `sessions.fresh_after_tokens`). Nesigurno: Codex ne javlja veličinu konteksta po zahtjevu nego zbir po pokretanju, pa granica za Codex radi samo približno (unit 1 to ostavlja kao `None` ako se ne može izračunati pošteno); brojevi migracija (009, 010, 011) pretpostavljaju da ništa drugo ne doda migraciju prije — unit uzima sljedeći slobodan broj. Uzrok dva promašaja keša u b3lq5m nije utvrđen i nije dio ovog plana (unit 1 samo čini promašaje vidljivim). Rad ide direktno na `main` (memorija: bez sporednih grana), commit bez pusha.
