---
schema_version: 1
id: 6f4c8ee4-d49c-4cb3-aa51-9535c4a7c3ee
slug: soundcraft-kao-osma-aplikacija
title: SoundCraft kao osma aplikacija
order: 1
status: done
current_iteration: 1
unit_base: b96d904118c4349dcaa226f385bedb482c2a073d
git_base: b96d904118c4349dcaa226f385bedb482c2a073d
acceptance:
  - >-
    `CraftApp::SoundCraft` (`soundcraft`, „SoundCraft“) u proto i svuda gdje se
    aplikacije nabrajaju (UI oznaka „Sd“, demo, CLI pomoć, CraftCrew MCP `APPS`,
    tekst huba, šablon konfiguracije, recepti i `recipes/schema.json`, tekstovi
    „seven apps“ → „eight apps“)
  - >-
    Katalog: `SoundCraft.app`, `ai.storyteller.soundcraft`, `SoundCraft`,
    `soundcraft-cli`, `SOUNDCRAFT_CONTROL_PORT`, podrazumijevani port 7801, bez
    tokena, `SOUNDCRAFT_CONFIG_DIR`, MCP `--connect`, headless sa
    `--automation-read-root/--write-root`, gašenje kroz macOS
  - >-
    fake-craft: fixture `crates/testkit/fixtures/craft/soundcraft/commands.json`
    (+ README tabela), podrazumijevana verzija 0.7.0; release fixture
    `crates/testkit/fixtures/releases/soundcraft.json` iz stvarnog izdanja
    v0.7.0
  - >-
    `docs/APPS.md` poglavlje SoundCraft i redovi u tabelama; README,
    `docs/GUIDE.md`, `docs/ARCHITECTURE.md`; testovi koji broje aplikacije
    ažurirani (bez pokretanja)
priority: normal
tags:
  - soundcraft
estimate: null
depends_on: []
checks:
  - bash .stepnotch/ci-linux.sh skip
---

## Context
Isto kao dodavanje FigCraft-a (commit „FigCraft: the seventh app“ i „Tests: count FigCraft as the
seventh app“): nova aplikacija u enumu, katalogu, MCP-u, fixture-ima, UI-ju i dokumentaciji.

Činjenice iz repoa `storytold/soundcraft` (HEAD `f3a1948`, izdanje v0.7.0, 2026-10-14):
- `SoundCraft.app` → `Contents/MacOS/SoundCraft`, bundle id `ai.storyteller.soundcraft`, CLI
  `soundcraft-cli` (zasebni zip `soundcraft-cli-<v>-macos-universal.zip`), DMG
  `soundcraft-<v>-macos-universal.dmg`, `SHA256SUMS.txt`.
- Kontrolni kanal: `--control <port>` ili `SOUNDCRAFT_CONTROL_PORT`; dokumentacija koristi 7801;
  bez tokena; NDJSON `{id, method, params}` → `{id, ok, result|error}`; metode `engine.execute`
  (alias `command`), `engine.commands {filter?}`, `session.inspect {detail?}`, `ui.inspect`,
  `ui.set`, `ui.menu.list`, `ui.menu.invoke`, `ui.click`, `ui.drag`, `ui.scroll`, `ui.zoom`,
  `ui.move`, `ui.key`, `ui.text`, `ui.screenshot {path?}`, `app.quit`.
- Izolovan profil: `SOUNDCRAFT_CONFIG_DIR`; `SOUNDCRAFT_NO_PREFS`; `--no-audio` za automatske
  UI provjere.
- MCP: `soundcraft-cli mcp` (headless), `--connect <port|host:port>` (aplikacija),
  `--automation-read-root` / `--automation-write-root` samo za headless (sa `--connect` greška).
  Alati: `list_commands`, `execute`, `batch`, `inspect_session`, `new_session`, `open_session`,
  `save_session`, `import_audio`, `bounce_mix`, `parity`, `screenshot`, `ui_inspect`, `ui_set`,
  `menu_invoke`, `click`, `drag`, `key`.
- Komande: `session.new {name?, sample_rate?, bit_depth?, template?: blank|demo}`,
  `session.open {path}`, `session.save {path?, replace?: false}` (ne piše preko bez `replace`),
  `session.save_as`, `file.import_audio {path|paths, track?, at?, new_tracks?}`,
  `file.import_midi`, `file.import_video`, `file.bounce_mix {path, format?: wav|aiff|flac,
  bit_depth?, start?, end?, normalize?, dither?}` (vraća peak i LUFS), `file.bounce_stems {dir,
  …}`, `track.new {count, format, …}`, `mix.instrument {track, plugin, params}`,
  `mix.instrument_param`, `mix.insert`, `mix.volume`, `mix.pan`, `mix.send`, `midi.new_clip`,
  `midi.note_add`, `midi.notes`, tempo/marker komande; `mix.record_arm`, `mix.input_monitor`,
  `transport.record` (mikrofon/snimanje).
- Instrumenti: `subtractive_synth` (2 oscilatora: sine/square/saw/triangle/white/pink noise,
  filter, ADSR, glide; 19 parametara), `drum_synth` (GM raspored: 35/36 kick, 37/39 clap, 38/40
  snare, 42/44 closed hat, 46 open hat, 41/43/45/47/48/50 tomovi, 49/57 crash, 51/59 ride;
  tune/decay parametri), `sampler` (`mix.sampler_load`, korisnikovi fajlovi). Gotovih loopova i
  sample paketa nema. CLAP/VST3/AU plug-inovi sa sistema se učitavaju.
- `app.quit` (metoda) i `session.new/open/close/revert` pitaju za čuvanje u aplikaciji
  (`ask_to_save`), ali to nije provjereno na pravoj aplikaciji.

## What to do
1. `crates/proto/src/lib.rs`: varijanta, `display_name`, test round-trip.
2. `crates/craft/src/catalog.rs`: unos (niz postaje 8), McpMode::Connect, Quit::Os.
3. `crates/daemon/src/official.rs` (`headless_args`: roots kao PhotoCraft/EffectCraft),
   `crates/craft/src/adapters.rs` (privremeno `Plan::Unsupported` — pravi adapter je sljedeći
   unit), `crates/craft/src/capabilities.rs` (prazan spisak), testkit.
4. Sva mjesta koja nabrajaju aplikacije (`grep -ri figcraft` kao vodič).
5. Dokumentacija i testovi koji broje 7 aplikacija.

## Details
- Pravila iz `AGENTS.md` (kod ArtCraft aplikacija se ne mijenja; nema API-ja; bez `unwrap`/`panic!`
  u isporučenom kodu; sve na engleskom).
- Po želji korisnika: **testovi se ne pokreću** (provjera je `bash .stepnotch/ci-linux.sh skip`);
  napisati/ažurirati testove gdje treba, ali ih ne pokretati. Smije se `cargo check` za greške
  kompajliranja.
- Grana `skills-marketing`; commit, bez pusha.

## Out of scope
Prenos bez AI-ja i rizične komande (unit 2), skillovi (unit 3–4).
