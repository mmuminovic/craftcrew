---
schema_version: 1
id: ead2cd8b-f6fa-474b-acd1-742f5bec6ab2
slug: narator-po-sesiji
title: Narator po sesiji
order: 6
status: done
current_iteration: 1
unit_base: 6ca0977a424e1b2fa2ba0ed13eac4cb156d16cfb
git_base: 6ca0977a424e1b2fa2ba0ed13eac4cb156d16cfb
acceptance:
  - >-
    Migracija 12 dodaje `sessions.narrator_json`; stare sesije imaju `narrator:
    None`
  - >-
    `sessions.set_narrator` i `narrator` u `sessions.send` čuvaju izbor i šalju
    `Push::Session`; ElevenLabs bez ključa je odbijen sa objašnjenjem
  - >-
    Poruke sesije (i koraci crew-a) prenose narator u `HubTask.narrator`, pa
    `narrate` koristi glas sesije
  - Instrukcije poruke sa izabranim naratorom imaju sekciju `## Narrator`
  - CLI `craftcrew session narrator …` i `session send --narrator …` rade
priority: normal
tags:
  - narrator
estimate: null
depends_on: []
checks: []
---

## Context
Šesta jedinica naratora. Korisnik bira glas i jezik po sesiji (u prompt baru, jedinica 8), a
ne samo u Podešavanjima. Sesije su u tabeli `sessions` (`crates/core/src/migrations/`, zadnja
je `011_crew_roles.sql`), `SessionSummary` u `crates/proto/src/ipc.rs`, logika u
`crates/daemon/src/sessions.rs` (`SendParams`, `send`), po uzoru na izbor skillova po sesiji
(`sessions.skills_json`, migracija 8, `sessions.set_skills`). Hub već ima
`HubTask.narrator: Option<Narrator>` (jedinica 5) i alate `narrate`/`narration_voices` koji ga
koriste; `Narrator { provider, voice: Option<String>, language: Option<String> }` je u proto.

## What to do
1. Migracija `012_session_narrator.sql`: `ALTER TABLE sessions ADD COLUMN narrator_json TEXT`
   (NULL = podrazumijevano iz podešavanja). Dodaj je u spisak migracija kao ostale.
2. `SessionSummary.narrator: Option<Narrator>` (`serde(default, skip_serializing_if =
   "Option::is_none")`), čita se u `sessions.list/get`.
3. `sessions.set_narrator {id, narrator: Narrator | null}` i `narrator` u `sessions.send`
   (nova sesija ga dobija, postojeća ga mijenja od te poruke). Validacija: za ElevenLabs bez
   ključa vrati grešku "ElevenLabs has no key: add it in Settings › Narrator"; `voice` se ne
   provjerava mrežom (mogao bi biti offline), samo da nije prazan string. `Push::Session` nakon
   promjene.
4. Runner (`crates/core/src/runner.rs` i dio daemona koji pravi `HubTask`): poruka sesije
   dobija `HubTask.narrator` iz sesije. Instrukcije agenta za poruku sesije sa izabranim
   naratorom dobijaju kratku sekciju `## Narrator`: "The session's narrator is <Provider>,
   voice <voice name/id>, language <language>. Use narrate for voice-overs; pass voice only to
   use a different voice for one clip." Bez izbora sesije sekcija kaže podrazumijevanog
   naratora iz podešavanja samo kad je skill `voice-over` ili `promo-video` među skillovima
   sesije (inače bez sekcije, da instrukcije ostanu kratke).
5. Crew (koordinator + koraci, `crates/daemon/src/crew.rs`): koraci dobijaju narator sesije
   kao i obične poruke; koordinator ne (nema alate).
6. CLI: `craftcrew session narrator <id> edge|elevenlabs|default [--voice V] [--language L]`
   i `craftcrew session send … --narrator edge|elevenlabs [--voice V] [--language L]`;
   `craftcrew session list --json` pokazuje `narrator`.

## Details
- Sesije prije migracije čitaju `narrator: None` i rade kao prije.
- Testovi: migracija na postojećoj bazi, `set_narrator` + `get`, `send` sa naratorom za novu
  sesiju, da `HubTask` poruke nosi narator (fake-agent + lažni hub poziv), sekcija `## Narrator`
  u instrukcijama (snapshot ili `contains`).
- `docs/ARCHITECTURE.md` § Sessions: jedna stavka o `sessions.narrator_json` (migracija 12).
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.

## Out of scope
UI izbora u prompt baru (jedinica 8), Podešavanja (jedinica 7). `craftcrew run` i recepti
koriste podrazumijevanog naratora iz podešavanja; izbor po tasku/receptu nije dio ovog plana.
