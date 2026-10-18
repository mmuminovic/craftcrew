---
schema_version: 1
id: 3cbc2379-3ffa-402a-be6c-4cf62eb43762
slug: skill-voice-over-i-promo-video-sa-naratorom
title: Skill voice-over i promo-video sa naratorom
order: 9
status: done
current_iteration: 1
unit_base: 53e974c3027ff5bb92810d360da294617a6516b4
git_base: 53e974c3027ff5bb92810d360da294617a6516b4
acceptance:
  - >-
    `skills/voice-over/SKILL.md` postoji sa ispravnim frontmatter-om, u
    `BUILTIN` je i pominje samo postojeće CraftCrew alate (`narrate`,
    `narration_voices`, `app_commands`, `app_execute`…)
  - >-
    Skill pokriva scenario za uho (tempo), izbor glasa, snimanje po redu sa
    provjerom trajanja, postavljanje u FilmCraft/EffectCraft, titlove iz `.srt`
    i stišavanje muzike
  - >-
    `promo-video` i `music-for-video` upućuju na naraciju i redoslijed glas →
    muzika
  - '`skills/README.md`, README i GUIDE (gdje postoji spisak) pominju naratora'
priority: normal
tags:
  - narrator
  - skills
estimate: null
depends_on: []
checks: []
---

## Context
Deveta, zadnja jedinica naratora. Skillovi su uputstva za agente (`skills/<name>/SKILL.md`,
frontmatter `name` + `description` u jednom redu, `skills/README.md`), ugrađeni u binarni
fajl preko `BUILTIN` u `crates/core/src/skills.rs`; test provjerava frontmatter i da skill
pominje samo CraftCrew alate koji postoje (`tool_definitions(CraftApp::ALL)`, koji sada
uključuje `narrate` i `narration_voices` iz jedinice 5). Skillovi nemaju skripti ni drugih
programa: agent radi samo kroz CraftCrew alate. `narrate {text, name?, voice?, language?,
provider?, rate?, speed?}` piše `<name>.wav` + `<name>.srt` u folder sesije i vraća trajanje;
`narration_voices {language?, provider?}` daje glasove. Postojeći skillovi `promo-video` (tabela
scenarija ima kolonu "voice/music") i `music-for-video` (muzika 12–18 dB ispod glasa) se
dopunjuju.

## What to do
1. Novi skill `skills/voice-over/SKILL.md` (+ `reference.md` ako treba), description npr.:
   "Write and record a voice-over (narration) for a promo, explainer or tutorial video with
   CraftCrew's narrator (ElevenLabs or Edge TTS) and lay it under the cut in FilmCraft or
   EffectCraft, with captions from its timing. Use it when a video needs a narrator,
   voice-over, VO or spoken script." Sadržaj:
   - **Scenario za uho**: ~2.5 riječi u sekundi (15 s ≈ 35 riječi), kratke rečenice, brojevi
     kako se izgovaraju, ime proizvoda kako se izgovara; jedan red scenarija = jedan klip.
   - **Glas**: narator sesije (vidi `## Narrator` u instrukcijama); drugi glas za klip samo kad
     scenarij to traži (citat kupca, dijalog) — `narration_voices` sa jezikom.
   - **Snimanje**: `narrate` po redu scenarija sa imenima `<campaign>_vo_<nn>`; provjeri
     `duration_s` prema vremenu reda u scenariju; predugo → skrati tekst ili (Edge) `rate:
     "+10%"`, (ElevenLabs) `speed: 1.1`, nikad brže od +20 %.
   - **FilmCraft**: `file.import` sa `paths`, `timeline.place` sa `audioTrack` (npr. `"A2"`) na
     vrijeme reda; titlovi `captions.import` sa `.srt` (ili spoji SRT-ove u jedan sa pomjerenim
     vremenima); muzika na drugoj traci, utišana 12–18 dB ispod glasa dok glas govori (provjeri
     komande sa `app_commands` filter `"gain volume duck"`).
   - **EffectCraft**: `file.import` sa `addToComp` i pomjeranje sloja na vrijeme reda.
   - **Provjera**: export i `app_screenshot` tajmlajna; glas razumljiv, nijedan klip ne prelazi u
     sljedeći, titlovi se poklapaju sa onim što se čuje.
   - **ElevenLabs troši kredite**: prvo jedan red, pa ostatak kad je glas dobar; ne snimaj isti
     tekst ponovo bez razloga.
   - Imena fajlova i šta reći na kraju (tabela: red, tekst, glas, trajanje, fajl).
2. `promo-video`: kolona "voice/music" upućuje na skill `voice-over`; u "Build" dodaj korak
   naracije prije muzike (muzika se pravi kad je glas zaključan, da se peak ne bije sa glasom);
   checklista: "Voice-over recorded with narrate, captions from its .srt".
3. `music-for-video`: kod koraka miksa — kad postoji naracija iz `narrate`, importuj WAV u
   SoundCraft (`file.import_audio`) samo kao referencu da se muzika stiša na tim mjestima, i
   utišaj je (ili ostavi glas izvan bounce-a muzike) — jasno napiši šta se bounce-uje.
4. Dodaj `voice-over` u `BUILTIN`, u `skills/README.md` i u `docs/GUIDE.md` (ako tamo postoji
   spisak skillova); README repoa: jedna stavka o naratoru (ElevenLabs ključ u Settings ›
   Narrator, Edge besplatan).

## Details
- Komande FilmCraft-a/EffectCraft-a su primjeri iz `docs/APPS.md`; skill kaže agentu da ih
  prvo provjeri sa `app_commands` za instaliranu verziju (kao postojeći skillovi).
- Skill ne pominje ffmpeg, Python ni bilo koji program, ni API ključ.
- Test skillova mora proći za `voice-over` (frontmatter, fajlovi na koje upućuje, samo postojeći
  alati).
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.

## Out of scope
Kod naratora (jedinice 1–8). Novi recept (npr. "promo sa naracijom") nije dio ovog plana.
