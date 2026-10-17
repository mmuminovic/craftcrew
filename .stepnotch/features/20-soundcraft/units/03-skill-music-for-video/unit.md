---
schema_version: 1
id: 81f1449c-059d-4aa2-9a91-a6c400adcc1e
slug: skill-music-for-video
title: Skill music-for-video
order: 3
status: done
current_iteration: 1
unit_base: b8aa53e10920191a4f98377781654e8ee2242d07
git_base: b8aa53e10920191a4f98377781654e8ee2242d07
acceptance:
  - >-
    `skills/music-for-video/SKILL.md` + `reference.md`: propratna muzika uz
    video u SoundCraft-u — brief (dužina, rezovi, raspoloženje, platforma), uvoz
    videa (`file.import_video`) ili samo dužine, tempo i markeri na rezove,
    struktura (intro, gradnja, vrhunac na ključnom kadru/CTA, kraj na end
    card-u), instrument trake (`track.new`, `mix.instrument` sa
    `subtractive_synth`/`drum_synth`), MIDI (`midi.new_clip`, `midi.note_add`),
    miks (`mix.volume`, `mix.insert` za EQ/kompresor/reverb, maximizer), bounce
    `file.bounce_mix` na oko −14 LUFS i true peak ≤ −1 dBTP, stemovi
    `file.bounce_stems`, verzije 15/30/60 s, prenos u FilmCraft/EffectCraft
  - >-
    `reference.md`: recepti za 4–5 stilova (upbeat/corporate, ambient/calm,
    lo-fi, energetic/electronic, cinematic build) — tempo, tonalitet i akordi,
    ritam bubnja po GM notama drum_synth-a, podešavanja subtractive_synth-a
    (pad, bas, pluck/arp, lead), efekti; GM mapa bubnja; pravila za ducking
    ispod glasa i za kraj na tačnom kadru
  - >-
    Bez skripti, samo CraftCrew alati i zvanični `soundcraft__…` alati; komande
    uz „provjeri sa `app_commands`“; korisnikovi sample-ovi kroz `sampler`
    (`mix.sampler_load`) ako ih ima; iskreno o ograničenjima (sintetički zvuk)
  - >-
    Registrovan u `crates/core/src/skills.rs` › `BUILTIN`; red u `docs/GUIDE.md`
    6.8
priority: normal
tags:
  - soundcraft
  - skills
estimate: null
depends_on:
  - 6f4c8ee4-d49c-4cb3-aa51-9535c4a7c3ee
checks:
  - bash .stepnotch/ci-linux.sh skip
---

## Context
Korisnik želi propratnu muziku za promo video. SoundCraft nema gotove loopove; agent komponuje
sintetizovanim instrumentima kroz MIDI. Format skillova: `skills/README.md`; test
`every_built_in_skill_is_valid` provjerava frontmatter, upućene fajlove i CraftCrew alate.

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
1. `skills/music-for-video/SKILL.md` i `reference.md` prema acceptance.
2. Registracija i GUIDE.

## Details
- Pravila iz `AGENTS.md` (kod ArtCraft aplikacija se ne mijenja; nema API-ja; bez `unwrap`/`panic!`
  u isporučenom kodu; sve na engleskom).
- Po želji korisnika: **testovi se ne pokreću** (provjera je `bash .stepnotch/ci-linux.sh skip`);
  napisati/ažurirati testove gdje treba, ali ih ne pokretati. Smije se `cargo check` za greške
  kompajliranja.
- Grana `skills-marketing`; commit, bez pusha.

## Out of scope
Izmjena `promo-video` (unit 4).
