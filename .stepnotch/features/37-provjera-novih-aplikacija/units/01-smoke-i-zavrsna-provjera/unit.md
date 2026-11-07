---
schema_version: 1
id: 2405bfdf-5834-4710-ba87-e0fc10be37dc
slug: smoke-i-zavrsna-provjera
title: SMOKE.md za nove aplikacije i završna provjera
order: 1
status: done
current_iteration: 1
unit_base: 5a0fb06b9152a3380d53f9527c3b6b46cede4f21
git_base: 5a0fb06b9152a3380d53f9527c3b6b46cede4f21
acceptance:
  - >-
    `docs/SMOKE.md` ima korake za svaku od osam novih aplikacija (instalacija iz
    izdanja, pokretanje sa kanalom, token, `app_commands`, jedan prenos bez
    AI-ja, gašenje koje pita) i za PdfCraft headless; koraci su ručni i ne
    pokreću se u ovom unitu
  - >-
    `cargo xtask smoke` (ako nabraja aplikacije) zna za nove aplikacije, ali se
    ovdje ne pokreće sa pravim aplikacijama
  - >-
    Headless provjera instaliranih CLI-jeva na ovom Macu (TextureCraft 0.4.0 iz
    `/Applications` nema CLI u paketu — preuzeti zip; SolidCraft 0.30.1
    `Contents/MacOS/solidcraft-cli`): CraftCrew-ov headless probe
    (`crates/daemon/src/probe.rs`) pročita listu komandi i alata za njih sa
    `HOME` u privremenom folderu; rezultat (broj komandi/alata) u izvještaju;
    GUI se ne pokreće
  - >-
    `cargo xtask ci` i `cargo xtask check-windows` prolaze (ako MinGW target
    nije instaliran, zapisati u follow_ups)
  - >-
    `docs/APPS.md` › Verification opisuje kako su nove aplikacije provjerene
    (samo čitanje repoa na tagu, headless CLI, nijedna aplikacija nije
    pokrenuta)
priority: normal
tags:
  - verification
  - docs
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
Posljednji unit plana „Nove ArtCraft aplikacije“. Featurei 32–36 su dodali osam aplikacija, UI i skillove; ovdje se
provjerava da sve radi zajedno i zapisuje kako korisnik može ručno da provjeri prave aplikacije.

## What to do
1. `docs/SMOKE.md`: sekcija po novoj aplikaciji (oblik kao postojeće).
2. `xtask` smoke: ako ima spisak aplikacija, dodati nove (ne pokretati).
3. Headless probe za TextureCraft i SolidCraft kroz CraftCrew (npr. `craftcrew` komanda koja čita capabilities posle
   instalacije, ili test koji to radi sa pravim CLI-jem samo kad se pokrene ručno) — ne pokretati GUI, ne mijenjati korisnikove
   dokumente.
4. `cargo xtask ci`, `cargo xtask check-windows`.
5. `docs/APPS.md` › Verification.

## Details
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; bez API-ja; bez `unwrap`/`expect`/
  `panic!`/`unreachable!` u isporučenom kodu (`?`, `let … else`, `.get()`); `unsafe` zabranjen; sav kod,
  komentari, UI i CLI tekst na engleskom; UI (`craftcrew-ui-egui`) zavisi samo od `craftcrew-proto` i
  `craftcrew-ipc`; `mv`/`cp` su interaktivni aliasi — `/bin/mv -f`, `/bin/cp -f`.
- Testovi ne koriste pretplatu i ne diraju prave aplikacije: `fake-agent`, `fake-craft` iz
  `craftcrew-testkit`, `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE` u privremenim folderima. GUI aplikacije iz
  `/Applications` se u ovom unitu **ne pokreću**; smije se pokrenuti samo zvanični `<app>-cli` headless sa
  `HOME` i profilom u privremenom folderu.
- Repoi aplikacija se samo čitaju (plitki klon na tagu izdanja u privremeni folder, npr.
  `git clone --depth 1 --branch v<ver> https://github.com/<owner>/<app>`); nikad `cargo` u njima.
- Na kraju `cargo xtask ci` mora proći (ovaj Mac). Grana `new-artcraft-apps`; commit i push radi
  StepNotch (autoCommit/autoPush).

## Out of scope
Instalacija novih aplikacija u `/Applications` (traži potvrdu korisnika; ne radi se ovdje).
