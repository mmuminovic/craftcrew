---
schema_version: 1
id: fb3d6bad-1f50-4b27-8af7-8c0f65d5abfb
slug: kes-i-velicina-konteksta-u-potrosnji-taska
title: Keš i veličina konteksta u potrošnji taska
order: 1
status: done
current_iteration: 1
unit_base: a7509223459234a4e7c33e3c6ce4a258dd4d1712
git_base: a7509223459234a4e7c33e3c6ce4a258dd4d1712
acceptance:
  - >-
    `AgentEvent::Usage` i `TaskUsage` imaju `cache_read_tokens`,
    `cache_write_tokens`, `context_tokens` (Option, serde default); stari zapisi
    bez njih se i dalje čitaju (test)
  - >-
    Claude parser: keš iz `result` događaja, `context_tokens` = ulaz zadnjeg
    `assistant` zahtjeva (bez sabiranja duplikata istog `message.id`); test nad
    `fixtures/real/claude.jsonl`
  - >-
    Codex parser: `cached_input_tokens` → `cache_read_tokens`,
    `cache_write_input_tokens` → `cache_write_tokens`, `context_tokens` je
    `None`; test nad `fixtures/real/codex.jsonl`
  - >-
    `usage_json` taska sadrži nova polja kad ih agent javi; `input_tokens`
    zadržava današnje značenje
  - >-
    Sessions i Tasks ekran pokazuju `context …` i `cache …%` uz postojeći red
    (vrijeme, tokeni, turnovi) sa tooltipom; kittest za oba slučaja (sa i bez
    podataka)
  - >-
    `docs/ARCHITECTURE.md` i `docs/GUIDE.md` opisuju nova polja; `cargo xtask
    ci` prolazi
priority: high
tags:
  - sessions
  - usage
estimate: null
depends_on: []
checks: []
---

## Context
Analiza sesije b3lq5m je pokazala da je 95% ulaza bilo čitanje iz keša i da je
kontekst po koraku rastao od ~46K do ~324K tokena, a dva puta se keš potpuno izgubio.
CraftCrew to danas ne vidi: `crates/agents/src/claude.rs` (oko linije 246) sabira
`input_tokens + cache_creation_input_tokens + cache_read_input_tokens` u jedan broj
`input_tokens`, a veličina konteksta zadnjeg zahtjeva se nigdje ne bilježi. Kasniji
unit (svjež start kad kontekst preraste granicu) treba upravo taj broj.

## What to do
1. `crates/proto/src/lib.rs`: `AgentEvent::Usage` dobija tri nova polja, sva
   `Option<u64>` sa `#[serde(default)]` (stari zapisi u `events.payload_json` moraju
   se i dalje čitati): `cache_read_tokens`, `cache_write_tokens`, `context_tokens`.
   `input_tokens` zadržava današnje značenje (sve pročitano, keširano ili ne), da se
   stari redovi i UI ne pokvare.
2. Claude parser (`crates/agents/src/claude.rs`): iz `result` događaja
   `cache_read_tokens = usage.cache_read_input_tokens`,
   `cache_write_tokens = usage.cache_creation_input_tokens`. `context_tokens` = veličina
   zadnjeg zahtjeva: parser pamti `message.usage` zadnjeg `assistant` događaja
   (`input_tokens + cache_creation_input_tokens + cache_read_input_tokens`) i šalje ga
   u `Usage`. Claude Code piše više `assistant` linija sa istim `message.id` i istim
   usage — uzima se zadnja vrijednost, ne zbir.
3. Codex parser (`crates/agents/src/codex.rs`, `turn.completed`): `usage` ima
   `input_tokens` (uključuje keširane), `cached_input_tokens`, `cache_write_input_tokens`
   (vidi `crates/testkit/fixtures/real/codex.jsonl`). `cache_read_tokens =
   cached_input_tokens`, `cache_write_tokens = cache_write_input_tokens`.
   `context_tokens` za Codex ostaje `None` jer Codex ne javlja veličinu pojedinačnog
   zahtjeva (ne izmišljati broj).
4. `crates/daemon/src/runner.rs` (oko linije 504, gdje se pravi
   `json!({"input_tokens", "output_tokens", "turns"})`): dodati nova tri ključa u
   `usage_json` (samo kad postoje).
5. `crates/proto/src/ipc.rs` `TaskUsage`: ista tri polja, `Option<u64>`,
   `#[serde(default, skip_serializing_if = "Option::is_none")]`.
6. UI (`crates/ui-egui`): red ispod završene poruke na Sessions ekranu i ispod taska na
   Tasks ekranu (dodat u commitu fc903ef, "Show what a finished task took") dobija, kad
   postoje: `context 281K` i `cache 95%` (= cache_read / input_tokens, zaokruženo).
   Tooltip objašnjava: "Context: what the agent read in its last step. Cache: the share
   of all it read that came from the prompt cache."
7. Testovi: parser testovi nad `crates/testkit/fixtures/real/claude.jsonl` i
   `codex.jsonl` (stvarne vrijednosti iz fixturea); test da se stari `Usage` JSON bez
   novih polja deserijalizuje; kittest da se `context`/`cache` prikazuju i da izostaju
   kad ih nema.
8. `docs/ARCHITECTURE.md` (gdje se opisuje usage) i `docs/GUIDE.md` (gdje je opisan red
   "time, tokens and turns"): dopisati nova polja.

## Details
- Ništa se ne računa u novcu (komentar na `TaskUsage`: na pretplati nema iznosa).
- Brojevi u UI-ju skraćeno: `950`, `46K`, `1.2M`; postoji li već helper za tokene u
  `tasks_screen.rs`, koristiti njega.
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; nema API-ja (samo
  `claude`/`codex` CLI); testovi koriste `fake-agent`/`fake-craft` i privremene
  `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`; nema `unwrap`/`expect`/`panic!` u isporučenom
  kodu; sav kod, tekst UI-ja i CLI-ja na engleskom; UI zavisi samo od `craftcrew-proto`
  i `craftcrew-ipc`.
- `cargo xtask ci` mora proći (na Linuxu `craftcrew-app` ne može da se izgradi: tamo
  `cargo test --workspace --exclude craftcrew-app`, clippy, `cargo xtask layers`,
  `cargo xtask no-api`).
- Commit na `main`, bez pusha.

## Out of scope
Granica i svjež start (zaseban unit), istraživanje zašto je keš promašio u b3lq5m,
bilo kakva procjena cijene.
