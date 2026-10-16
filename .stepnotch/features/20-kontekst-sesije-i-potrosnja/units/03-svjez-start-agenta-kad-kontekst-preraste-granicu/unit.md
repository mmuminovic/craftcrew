---
schema_version: 1
id: f0b12fdd-2be0-41a7-9b97-e9d8342f23a2
slug: svjez-start-agenta-kad-kontekst-preraste-granicu
title: Svjež start agenta kad kontekst preraste granicu
order: 3
status: done
current_iteration: 1
unit_base: 65ddfcd0d1fbd5f0fc77a51de9f54e7f238ec6db
git_base: 65ddfcd0d1fbd5f0fc77a51de9f54e7f238ec6db
acceptance:
  - >-
    Config `sessions.fresh_after_tokens` (podrazumijevano 150000, 0 = nikad) u
    `DEFAULT_TOML`, `craftcrew config set` i Settings ekranu
  - >-
    Poruka čiji prethodni task istog agenta ima `context_tokens` iznad granice
    ne dobija `--resume` i task ima `fresh_reason = context`; ispod granice
    nastavlja kao danas (integracioni testovi sa `fake-agent`)
  - >-
    `sessions.send {fresh: true}`, `craftcrew session send --fresh` i "Fresh
    start" u prompt baru počinju novi razgovor sa `fresh_reason = user`
  - >-
    Agent u svježem razgovoru dobija dnevnik sesije i rečenicu da je počeo
    iznova radi manjeg konteksta
  - >-
    Sessions ekran: linija iznad poruke koja je počela iznova i hint iznad bara
    kad će sljedeća poruka početi iznova; kittest
  - >-
    Migracija za `tasks.fresh_reason` registrovana i pokrivena testom;
    dokumentacija ažurirana; `cargo xtask ci` prolazi
priority: high
tags:
  - sessions
  - context
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Svaka poruka sesije nastavlja razgovor prethodne poruke istog agenta
(`crates/daemon/src/sessions.rs::send`, oko linije 238: `previous` → `resume`), pa
kontekst raste bez granice: u sesiji b3lq5m zadnji koraci su čitali ~300K tokena
umjesto ~46K na početku. Prethodni unit (`context_tokens` u usage) mjeri veličinu
konteksta, a dnevnik `crew.md` nosi ono što agent treba znati. Ovaj unit koristi oboje:
kad je zadnji kontekst veći od granice, nova poruka počinje novi agentski razgovor sa
dnevnikom i pregledom umjesto `--resume`. Korisnik to može tražiti i ručno.

## What to do
1. Config (`crates/core/src/config.rs`): nova sekcija `[sessions]` sa
   `fresh_after_tokens: u64`, podrazumijevano `150000`; `0` = nikad. Dodati u
   `DEFAULT_TOML` sa objašnjenjem i u spisak ključeva za `craftcrew config set`
   (`sessions.fresh_after_tokens`).
2. Migracija (sljedeći slobodan broj, očekivano `009_fresh_start.sql`, registrovati u
   `db.rs` i u testu spiska kolona): `tasks.fresh_reason TEXT` (NULL | `context` |
   `user`). `Task` u `repo/tasks.rs` nosi `fresh_reason: Option<String>`; setter
   `set_task_fresh_reason`.
3. `sessions::send`: `SendParams` dobija `fresh: bool` (`#[serde(default)]`). Odluka:
   ako postoji `previous` za nastavak i (`p.fresh` ili
   `previous.usage.context_tokens > fresh_after_tokens` uz `fresh_after_tokens > 0`),
   onda se NE nastavlja (`resume = None`) i taskovi dobija `fresh_reason`
   (`user`/`context`). Log: `session {id}: message {n} → task {t} (a fresh {agent}
   session: context {N} tokens)`.
4. Task bez nastavka već dobija `session_context(..., resumed = false)`, a sa dnevnikom
   iz prethodnog unita to je dovoljno; dodati rečenicu kad je `fresh_reason` postavljen:
   "You start a fresh conversation in this session to keep the context small; the
   journal and the files in the folder are what was done so far."
5. IPC: `TaskInfo`/`TaskSummary` (gdje UI čita poruku) dobija `fresh_reason`
   (`Option<String>`, serde default/skip). `sessions.send` prima `fresh`.
6. CLI (`apps/craftcrew/src/`): `craftcrew session send --fresh …`.
7. UI (Sessions ekran, `crates/ui-egui/src/sessions_screen.rs`):
   - iznad poruke sa `fresh_reason`: sitna linija "New agent conversation — the last one
     had 281K tokens of context" (`context`) ili "New agent conversation, as you asked"
     (`user`);
   - u prompt baru opcija "Fresh start" (checkbox ili toggle) koja šalje `fresh: true`
     za sljedeću poruku i vraća se na isključeno poslije slanja;
   - kad je zadnji `context_tokens` sesije iznad granice, iznad bara hint: "The next
     message starts a fresh agent conversation (context 281K > 150K)". Granicu UI dobija
     iz konfiguracije koju već čita (ako je ne čita, dodati je u odgovor koji Settings
     već koristi; UI ne čita fajlove sam).
8. Settings ekran: polje "Fresh start after (tokens)" za `sessions.fresh_after_tokens`.
9. Testovi: integracioni sa `fake-agent` — (a) prethodni task ima `context_tokens`
   iznad granice → sljedeći `argv` nema `--resume` i task ima `fresh_reason=context`;
   (b) ispod granice → ima `--resume`; (c) `fresh: true` → bez `--resume`,
   `fresh_reason=user`; (d) `fresh_after_tokens = 0` → uvijek nastavlja. Fixture sa
   velikim `context_tokens` napraviti kao novi JSONL u `crates/testkit/fixtures/claude/`
   ili preko postojećeg mehanizma `FAKE_FIXTURE`. Kittest za liniju iznad poruke,
   toggle i hint. `FAKE_ARGS_OUT` daje `argv` za provjeru.
10. `docs/GUIDE.md` 6.7 i tabela config ključeva, `docs/ARCHITECTURE.md` (sesije).

## Details
- Codex nema `context_tokens` (prethodni unit ga ostavlja `None`): tada se automatski
  svjež start ne dešava, ručni (`fresh`) radi.
- Model i `max_turns` se i dalje prenose sa prethodne poruke kao danas.
- Pravila iz `AGENTS.md` (ArtCraft kod se ne mijenja, nema API-ja, testovi sa
  `fake-agent`/`fake-craft` i privremenim `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`, bez
  panike u isporučenom kodu, sve na engleskom, UI samo preko `craftcrew-proto` i
  `craftcrew-ipc`); `cargo xtask ci` mora proći; za UI pogledati rezultat (aplikacija
  sa `--control 7990`, `ui.screenshot`); commit na `main`, bez pusha.

## Out of scope
Mjerenje konteksta (prvi unit), sadržaj dnevnika (drugi unit), agenti po aplikaciji —
oni će ovu istu odluku primijeniti po aplikaciji u svom unitu.
