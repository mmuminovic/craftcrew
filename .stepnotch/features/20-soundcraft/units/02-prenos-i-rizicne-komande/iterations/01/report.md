---
schema_version: 1
iteration: 1
intent: initial
summary: SoundCraft adapter (session.new/open, file.bounce_mix wav/aiff/flac, file.import_audio, session.save_as .scraft), rizične komande (mikrofon, gašenje, odbacivanje, pisanje fajlova, tuđi plug-inovi) i pravila parametara; testovi napisani bez pokretanja.
created_at: '2026-10-17T10:00:00.000Z'
criteria_met: [1, 2, 3]
follow_ups:
  - "Testovi NISU pokretani (želja korisnika); `cargo check --all-targets` prolazi. Novi redovi: crates/craft/tests/adapters.rs (SoundCraft tabela, protiv fake-craft fixture-a), crates/core/tests/policy.rs (mikrofon, plug-in, replace), capabilities test."
  - "Mikrofon je klasifikovan kao `Risk::Outside` (nema posebne vrste rizika za snimanje); pitanje za odobrenje zato glasi kao za izlazak iz aplikacije. Posebna vrsta `Record` bi bila jasnija (izmjena u proto, van ovog unita)."
  - "Da li `file.bounce_mix` piše preko postojećeg fajla nije provjereno u kodu SoundCraft-a; klasifikovan je kao Overwrite."
---

## Šta je urađeno

- `crates/craft/src/adapters.rs`: `SoundCraft` adapter i red u tabeli doc komentara.
- `crates/craft/src/capabilities.rs`: spisak rizičnih komandi za SoundCraft (+ test).
- `crates/core/src/policy.rs`: `session.save*` rizično samo sa `replace: true`;
  `mix.record_arm`/`mix.input_monitor` rizično osim sa `value: false`; `hosted_plugin` za
  `mix.insert`/`mix.instrument` sa `clap:`/`vst3:`/`au:` → `Risk::Code`.
- Testovi: tabela adaptera, redovi u `the_table` (policy), capabilities.
- `docs/APPS.md` › SoundCraft › Risky actions i prenos bez AI-ja.
