---
schema_version: 1
id: 7022cc9b-d827-496f-8e4b-363cea8eb95e
slug: alati-huba-narrate-i-narration-voices
title: Alati huba narrate i narration_voices
order: 5
status: done
current_iteration: 1
unit_base: dc4f3ff087dcb1d287270b5934a34250d7a6f870
git_base: dc4f3ff087dcb1d287270b5934a34250d7a6f870
acceptance:
  - >-
    `narrate` i `narration_voices` su u `tool_definitions` za taskove sa
    aplikacijama i headless taskove, ne za koordinatora (test)
  - >-
    `narrate` piše `<name>.wav` i `<name>.srt` u folder taska/sesije, nikad
    preko postojećeg fajla, i vraća trajanje, glas i provajdera
  - 'Glas iz poziva ima prednost nad narratorom taska, a on nad podešavanjima'
  - >-
    U `read` režimu `narrate` je odbijen sa objašnjenjem; nevažeći
    `name`/`text`/`speed` daju jasnu grešku bez sinteze
  - >-
    Svaki `narrate` ide u audit i daje `FileWritten` događaje; ključ se nigdje
    ne pojavljuje
  - >-
    Greške provajdera agentu kažu šta da poruči korisniku (dodaj ključ, koristi
    edge…)
priority: normal
tags:
  - narrator
estimate: null
depends_on: []
checks: []
---

## Context
Peta jedinica naratora. Agenti (Claude Code / Codex) rade samo kroz CraftCrew MCP hub
(`crates/core/src/hub.rs`: `all_tool_definitions`, `Hub::parse` → `HubCall`, `Hub::run`;
`HubBackend` trait koji implementira daemon u `crates/daemon/src/hub.rs`). Daemon već ima
`narration::synthesize_to(d, req, out_dir, name) -> Result<Said, String>` (jedinica 4) koji
izgovori tekst preko Edge TTS-a ili ElevenLabs-a i zapiše `<name>.wav` + `<name>.srt` bez
pisanja preko postojećih fajlova. Sada agent dobija alat da napravi naraciju za video, a
onda je sam stavi u FilmCraft (`file.import {paths}` + `timeline.place` sa `audioTrack`) ili
EffectCraft (`file.import` sa `addToComp`). Ključ ElevenLabs-a agent nikad ne vidi.

## What to do
1. U `all_tool_definitions` dodaj (opisi na engleskom, za model):
   - `narrate`: "Speak a narration (voice-over) with the session's narrator and save it as a
     WAV in the task folder, with an .srt of its timing. Returns the files, the duration and
     the voice. Put the WAV under the video yourself (FilmCraft: file.import, then
     timeline.place with audioTrack; EffectCraft: file.import with addToComp)." Parametri:
     `text` (obavezno, ≤ `narration.max_chars`), `name` (ime fajla bez ekstenzije, slova/
     cifre/`-`/`_`, podrazumijevano `narration`), `voice` (opciono: Edge ShortName ili
     ElevenLabs voice_id ili tačno ime glasa), `language` (opciono), `provider` (opciono, `edge`
     | `elevenlabs`), `rate` (opciono, Edge `+10%`), `speed` (opciono, ElevenLabs 0.7–1.2).
   - `narration_voices`: "The voices of the session's narrator (or of provider), optionally for
     one language: id, name, language, gender, description. Use it to pick a different voice
     for a clip." Parametri `language?`, `provider?`; najviše 60 glasova.
   Oba su `readOnlyHint: false`/`true` po smislu i dostupna su u svakom tasku sa aplikacijama i u
   headless taskovima; koordinator (`apps` prazan) ih ne dobija (proširi filter u
   `tool_definitions` ako treba — sada propušta samo `apps_list`/`workspace_info`).
2. `HubCall::Narrate(NarrateArgs)` i `HubCall::NarrationVoices { … }`; `call.app()` je `None`
   (ne pokreće nijednu aplikaciju). Validacija u `parse`: prazan tekst, predug tekst, `name`
   sa `/`, `..` ili razmakom, nepoznat provider, `speed` van opsega → jasna greška.
3. `HubBackend` dobija `fn narrate(&mut self, req: &NarrateArgs, out_dir: &Path) ->
   Result<Said, String>` i `fn narration_voices(&mut self, provider: Option<TtsProvider>,
   language: Option<&str>) -> Result<Vec<TtsVoice>, String>`; daemon ih implementira preko
   `narration.rs`, koristeći **narratora taska** (`HubTask.narrator: Option<Narrator>` — novo
   polje; postavlja ga runner iz sesije u jedinici 6, do tada `None` = podrazumijevano iz
   podešavanja). Fajlovi idu u `HubTask.workdir` (za poruku sesije to je folder sesije).
4. Rezultat alata (JSON tekst): `{"audio", "srt", "duration_s", "provider", "voice",
   "language", "chars", "note"?}`. Hub šalje `AgentEvent::FileWritten` za oba fajla i audit
   `narrate` sa `{task, provider, voice, chars, file}`.
5. Dozvole: u `read` režimu `narrate` je odbijen ("Narration writes a file; this task is
   read only"), `narration_voices` je dozvoljen. U ostalim režimima je dozvoljen. Greške
   provajdera (nema ključa, krediti potrošeni, Edge odbio) idu agentu kao tekst koji kaže šta
   da kaže korisniku ("ElevenLabs has no key: ask the user to add it in Settings › Narrator, or
   use provider edge").
6. `INSTRUCTIONS` u hubu dobija rečenicu o `narrate`. Agent instrukcije runnera
   (`crates/core/src/runner.rs`) ne trebaju još ništa (jedinica 6 dodaje `## Narrator`).

## Details
- Test skillova (`crates/core/src/skills.rs`, koristi `tool_definitions(CraftApp::ALL)`) će
  tako automatski prihvatiti `narrate` u skillovima.
- Testovi: hub testovi u `crates/core/src/hub.rs` sa lažnim backend-om (parsiranje, read režim,
  koordinator ne vidi alate, rezultat), daemon test sa `FakeEdge` + lažnim `afconvert`-om da
  WAV i SRT nastanu u folderu taska i da drugi poziv sa istim `name` daje `-2`.
- `docs/ARCHITECTURE.md` § Narration i spisak alata u § "CraftCrew as an MCP server"/hub dopuni
  sa `narrate` i `narration_voices`; `docs/APPS.md` nije potrebno mijenjati.
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.

## Out of scope
Izbor naratora po sesiji i `## Narrator` u instrukcijama (jedinica 6), UI (jedinice 7–8),
skill `voice-over` i izmjene `promo-video` (jedinica 9). Odobravanje potrošnje ElevenLabs
kredita kroz approvals nije dio ovog plana.
