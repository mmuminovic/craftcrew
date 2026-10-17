---
schema_version: 1
id: 81aae764-b379-40c1-b27d-9e8263f4d1d0
slug: prenos-i-rizicne-komande
title: 'SoundCraft: prenos bez AI-ja i rizične komande'
order: 2
status: done
current_iteration: 1
unit_base: 2316cc5a6613aa62bf62822fd5e9d2791d556cb5
git_base: 2316cc5a6613aa62bf62822fd5e9d2791d556cb5
acceptance:
  - >-
    Adapter: new `session.new {name}`, open `session.open {path}`, export
    `file.bounce_mix {path, format}` za wav/aiff/flac (bit_depth 24), import
    `file.import_audio {path}`, save as `session.save_as` / `session.save
    {path}` u `.scraft`; tabela u doc komentaru `adapters.rs`
  - >-
    Rizične komande u `capabilities.rs` (`docs/APPS.md` › SoundCraft › Risky
    actions): `mix.record_arm`, `mix.input_monitor`, `transport.record`
    (mikrofon), `app.quit`, `session.close`/`session.revert` (odbacivanje),
    `session.save*` sa `replace`,
    `file.bounce_mix`/`file.bounce_stems`/`file.export_*` (pisanje),
    `track.save_preset`, učitavanje tuđih plug-inova (`clap:`/`vst3:`/`au:` u
    `mix.insert`/`mix.instrument`); pravila parametara u
    `crates/core/src/policy.rs` gdje zavisi od parametra
  - >-
    Testovi adaptera i klasifikacije napisani (bez pokretanja); `docs/APPS.md` ›
    SoundCraft › Document commands i Risky actions
priority: normal
tags:
  - soundcraft
estimate: null
depends_on:
  - 6f4c8ee4-d49c-4cb3-aa51-9535c4a7c3ee
checks:
  - bash .stepnotch/ci-linux.sh skip
---

## Context
Transfer bez AI-ja i politika dozvola za SoundCraft, kao za ostale aplikacije.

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
1. `crates/craft/src/adapters.rs`: `struct SoundCraft` umjesto privremenog.
2. `crates/craft/src/capabilities.rs` i `crates/core/src/policy.rs`.
3. Testovi (`crates/craft/tests/adapters.rs` ako postoji tabela po aplikaciji, `capabilities` testovi).
4. Dokumentacija.

## Details
- Snimanje i ulaz mikrofona su rizik privatnosti: uvijek traže odobrenje (osim dangerous).
- Pravila iz `AGENTS.md` (kod ArtCraft aplikacija se ne mijenja; nema API-ja; bez `unwrap`/`panic!`
  u isporučenom kodu; sve na engleskom).
- Po želji korisnika: **testovi se ne pokreću** (provjera je `bash .stepnotch/ci-linux.sh skip`);
  napisati/ažurirati testove gdje treba, ali ih ne pokretati. Smije se `cargo check` za greške
  kompajliranja.
- Grana `skills-marketing`; commit, bez pusha.

## Out of scope
Skillovi.
