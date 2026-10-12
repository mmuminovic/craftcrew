---
schema_version: 1
iteration: 1
intent: initial
summary: orkestar-agents::limits — detect_limit sa tabelom obrazaca (Claude/Codex), čitanje vremena resetovanja (epoch, trajanje, sat sa zonom), LimitTracker i 20 fixture-a
created_at: 2026-10-12T14:15:54Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "detect_limit i LimitTracker još nigde nisu povezani (adapteri i red zadataka su van ovog unit-a). Adapter treba da proverava samo izlaz greške (stderr, error događaj, tekst neuspelog rezultata), nikad tekst asistenta, jer agent može da piše o limitima."
  - "Obrasci i fixture-i su napravljeni prema tekstovima iz binarnih fajlova Claude Code 2.1.296 i codex-cli 0.162.1 i prema starijim poznatim formatima. Pravi limit nisam izazvao (trošio bi pretplatu). Kad se pojavi stvarni izlaz, treba ga dodati kao fixture."
  - "Nova zavisnost jiff 0.2 (već je bila u Cargo.lock preko env_logger-a). Treba za vremena kao „3pm (Europe/Belgrade)“ i za lokalno vreme koje Codex piše bez zone. Upisano je u docs/ARHITEKTURA.md › Stack."
---

## Šta je urađeno

### `orkestar-agents::limits`
- `detect_limit(agent, text) -> Option<LimitInfo>` (i `detect_limit_at(agent, text, now_ms, local_tz)` za testove). `LimitInfo { agent, resets_at_ms, raw, pattern }`, a `LimitInfo::event()` daje `AgentEvent::LimitReached { resets_at_ms, raw }`.
- **Obrasci su na jednom mestu** (`PATTERNS`): svaki ima ime, agenta i reči koje sve moraju biti u istom redu (mala slova, `’` se čita kao `'`, JSON escape `\u00b7` kao `·`). Novi tekst se dodaje kao jedan red tabele.
  - Claude: `usage limit reached|<epoch>`, „You've hit your … limit“ (session, weekly, Opus, Sonnet, usage), „usage limit reached“, „5-hour limit reached“, „limit reached … resets“, „limit will reset at“, „reached your weekly usage limit“.
  - Codex: „You've hit your usage limit“ (i „… for <model>“), `usage_limit_reached`, „rate limit“ + „try again in“, `rate_limit` + `resets_at`.
- **Vreme resetovanja** (`reset_time`) se čita redom: `…|<unix s>`; `resets_at`/`resetsAt` (sekunde ili ms); trajanje posle „try again in“/„resets in“ („2 days 4 hours 13 minutes“, „20m 30s“, „1.5s“); sat posle „try again at“/„will reset at“/„resets“, sa datumom („Oct 15, 9am“, „Oct 14th, 2026 3:05 PM“) ili bez njega, i sa zonom „(Europe/Belgrade)“ ili „UTC“, a bez zone u lokalnoj zoni Mac-a. Sat bez datuma je sledeće takvo vreme; datum bez godine je sledeći takav datum. Vreme se traži i u sledećem redu („5-hour limit reached\n∙ resets 3pm“).
- Nepoznat tekst nije limit. Obične greške ne odgovaraju nijednom obrascu: greška alata, `error_max_turns`/„Reached max turns“, API 500, „Subagent nesting limit reached“, upozorenje „You've used 92% of your session limit“, prekid toka, pun context window.
- `LimitTracker` (`Mutex<HashMap<AgentKind, i64>>`): `record(_at)` beleži vreme resetovanja, ili sada + 30 min (`UNKNOWN_RESET_WAIT_MS`) kad vreme nije poznato ili je već prošlo. Ima i `is_limited(_at)`, `limited_until(_at)` i `clear`. Agenti su nezavisni: kad jedan stoji, drugi radi.

### Fixture-i: `crates/testkit/fixtures/limits/` (20 fajlova + `cases.json`)
- 12 sa limitom (Claude stream-json rezultati, escape-ovan JSON, nedeljni limit, 5-hour, will reset, bez vremena; Codex tekstualni izlaz exec-a, `--json` događaji, telo greške servera, rate limit, limit za model) i 8 običnih grešaka.
- `cases.json` za svaki fajl daje očekivani rezultat pri `now_ms` = 2026-10-12 10:00 UTC i lokalnoj zoni Europe/Belgrade. `orkestar_testkit::limit_fixtures_dir()` vraća putanju do foldera.

## Testovi
- `crates/agents/tests/limits.rs` proverava da je svaki fajl naveden u `cases.json` i daje očekivani rezultat: limit ili ne, tačan `resets_at_ms` i `LimitReached` događaj. Testira i Claude epoch slučaj posebno, i da tracker važi do resetovanja (ili 30 min), dok drugi agent ostaje slobodan.
- Unit testovi u `limits.rs`: trajanja, satna vremena (prelazak na sutra, ponoć, letnje/zimsko vreme u Beogradu, prelazak na sledeću godinu, neispravno „13pm“), unix vremena, obrasci po agentu, vreme u sledećem redu, tracker.
- `cargo xtask ci` prolazi ceo.
