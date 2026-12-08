---
schema_version: 1
id: 4f52a747-669e-45e8-9834-acc38dec916e
slug: audit-video
title: 'Audit: editovanje videa i zvuka od početka do kraja'
order: 6
status: done
current_iteration: 1
unit_base: b5652079f4eca08b15c9a569a2c4b54622ac5a69
git_base: b5652079f4eca08b15c9a569a2c4b54622ac5a69
acceptance:
  - >-
    Izvještaj `iterations/01/report.md` postoji i ima odjeljke Summary, What
    works well, Findings, Gaps toward the goal, Proposed tasks, Not verified
  - >-
    Svaki nalaz ima ID, težinu (critical/high/medium/low), tip i dokaz
    (`fajl:linija`, komanda i njen izlaz, ili screenshot)
  - >-
    Svaki predloženi task je samostalan: naslov, zašto, šta, fajlovi, kriteriji
    prihvatanja, veličina (S/M/L), zavisnosti
  - U repou nije mijenjano ništa osim izvještaja i statusa ovog taska
  - >-
    Izvještaj ima matricu video poslova: posao × kako danas × šta fali × rješava
    li ffmpeg
priority: high
tags:
  - audit
  - video
estimate: null
depends_on: []
checks: []
---

## Context
Cilj plana je da CraftCrew bude kompletna aplikacija za editovanje videa. Danas: FilmCraft (montaža, titlovi), EffectCraft
(motion grafika), SoundCraft (muzika, miks), narator (`craftcrew-tts`: Edge TTS i ElevenLabs) i video skillovi i template.
Na računaru je instaliran `ffmpeg-full`, ali ga CraftCrew danas ne koristi.

## What to do
1. Matrica: tipični video poslovi (rez i skraćivanje, spajanje, uklanjanje tišine, titlovi iz transkripta, promjena formata
   16:9 → 9:16 / 1:1 / 4:5, brzina, korekcija boja i HDR → SDR, čišćenje zvuka, glasnoća po platformi, muzika ispod govora,
   natpisi i lower thirds, B-roll, prelazi, logo i vodeni žig, izvoz po platformama, provjera prije isporuke, proxy i jeftin
   pregled, GIF) × kako danas (aplikacija, komanda, skill) × šta fali. U koloni "ffmpeg" označi poslove koje bi ffmpeg
   riješio brže ili pouzdanije (detalje o ffmpeg-skillu radi drugi task).
2. Pročitaj dijelove `docs/APPS.md` za FilmCraft, EffectCraft i SoundCraft i `~/Desktop/experiments/<app>/docs/` (samo
   čitanje): šta kontrolni kanal nudi, šta je nepouzdano (render, dugi poslovi, dijalozi).
3. Skillovi `promo-video`, `ugc-video`, `ai-commercial`, `spec-ad`, `broll-cutaways`, `storyboard`, `video-prompts`,
   `voice-over`, `music-for-video` i template `01`–`07`, `10`, `11`: tačnost, rupe, koraci koje agent ne može izvršiti.
4. Narator: pregled koda `crates/tts/src/*.rs` i `crates/daemon/src/narration.rs` (greške, mreža, timeouti, format, SRT,
   platforme: `afconvert` postoji samo na macOS-u).
5. Transkripcija (govor u tekst) danas ne postoji: na računaru je `whisper.cpp`. Predloži kako je dodati.
6. Šta korisniku treba u prozoru aplikacije za video: pregled, vremenska linija ili barem lista kadrova, napredak rendera.

## Details
- `crates/tts/src/`, `crates/daemon/src/narration.rs`, `crates/craft/src/{capabilities,adapters,catalog}.rs`, `skills/`,
  `templates/`, `docs/APPS.md`, `docs/ARCHITECTURE.md` › Narration.
- Prave aplikacije se ne pokreću i ne gase. `cargo` ne pokreći.

## Out of scope
Detalji `ffmpeg-skill`-a i instalacije zavisnosti; AI generisanje videa; editovanje slika.

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`VID-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.
