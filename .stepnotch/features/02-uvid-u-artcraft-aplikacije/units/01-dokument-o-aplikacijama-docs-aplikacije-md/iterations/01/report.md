---
schema_version: 1
iteration: 1
intent: initial
summary: docs/APLIKACIJE.md za svih 6 ArtCraft aplikacija (zbirne tabele, protokol, rizične radnje, MCP, izdanja) sa izvorom za svaku tvrdnju; svih 6 repoa ostalo netaknuto
created_at: 2026-10-12T11:25:58Z
criteria_met: [1, 2, 3]
follow_ups:
  - "`docs/ARHITEKTURA.md` ima pretpostavke koje kod ne potvrđuje: podrazumevane portove (nijedna aplikacija nema ugrađen podrazumevani port), zatvaranje neaktivne veze posle 30 s (samo PhotoCraft) i `<app>-cli mcp --connect`/`--bridge` za sve (zavisi od aplikacije). Razlike su navedene u `docs/APLIKACIJE.md` § Gde se kod razlikuje od `ARHITEKTURA.md`; samu arhitekturu nisam menjao jer to nije deo ovog taska."
  - "Imena release asset-a za PhotoCraft, DesignCraft, EffectCraft i FilmCraft potvrđena su samo iz `releasing.md`, README-a i `package.sh`, jer njihov release workflow poziva spoljni `storytold/craft-common-actions` (nije u repou). Za DesignCraft iz repoa se ne vidi ni tag ni draft izdanje."
  - "Instalirane su samo VectorCraft 0.9.0 i PhotoCraft 0.7.0 (iste verzije kao HEAD). Ponašanje ostale četiri aplikacije opisano je samo iz koda, bez provere na pravoj instalaciji."
---

## Šta je urađeno

Napisan je `docs/APLIKACIJE.md` (oko 1 500 redova, srpski) za VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft i FilmCraft, po stanju repoa na HEAD-u.

**Kako je rađeno**
- Šest istraživačkih agenata, po jedan za svaku aplikaciju, istovremeno je čitalo repo, uz izričitu zabranu bilo kakvog pisanja, `cargo`-a i git komandi koje menjaju stanje.
- Pročitano je ono što unit traži: `docs/control-protocol.md`, `docs/mcp.md`, `AGENTS.md`/`docs/agents.md`, `apps/<app>/src/main.rs` i fajl kontrolnog servera, `apps/<app>-cli/src`, `packaging/macos/Info.plist.in` i `package.sh`, `docs/releasing.md` i workflow-i, kao i registri komandi u engine-u.
- Rezultate sam spojio, ujednačio i preveo. Skraćene putanje sam razrešio u pune (preko `git ls-files` i `git grep`).

**Sadržaj dokumenta**
- **Na vrhu:**
  - kako se čitaju izvori;
  - HEAD i verzija svakog repoa, uz instalirane verzije (pročitano iz `Info.plist` u `/Applications` preko `plutil -p`, bez pokretanja);
  - **zbirna tabela** sa kolonama aplikacija, kanal (flag/env), port, token, automation roots, izolovan profil, režimi `<app>-cli mcp` i izvori;
  - tabele paketa i izdanja i ograničenja veze;
  - zajednički protokol i matrica metoda;
  - zbir rizičnih radnji po aplikaciji;
  - lista razlika u odnosu na `ARHITEKTURA.md`.
- **Odeljak po aplikaciji:**
  - paket: `.app`, izvršni fajl, bundle id, `-cli`;
  - kontrolni kanal: uključivanje, token, automation roots, izolovan profil, format, ograničenja veze i metode po grupama (čitanje / izmena / UI / poslovi);
  - komande za otvaranje, novi dokument, izvoz (formati), uvoz/place, čuvanje, zatvaranje i gašenje;
  - rizične radnje (gašenje, zatvaranje bez čuvanja, prepisivanje, brisanje, plug-in-ovi, ostalo);
  - `<app>-cli mcp` (režimi, podkomande, alati);
  - izdanja i napomene, uključujući razlike između dokumentacije i koda.

## Najvažniji nalazi
- **Nijedna aplikacija nema ugrađen podrazumevani port.** Brojevi 7979, 7878, 7980, 9877 i 9876 su konvencije iz dokumentacije ili podrazumevane vrednosti MCP klijenta. DesignCraft i VectorCraft dele 7979.
- **PhotoCraft je jedini koji traži token i zatvara neaktivnu vezu (30 s).** Ostalih pet neaktivne veze drže otvorene, a primaju najviše 16 veza.
- **Ograničavanje fajlova (automation roots) postoji samo na kanalu VectorCraft-a i PhotoCraft-a**, plus u EffectCraft `mcp`. LightCraft, DesignCraft i FilmCraft ga nemaju.
- **MCP režimi se razlikuju**: `--connect` (VectorCraft, LightCraft, DesignCraft) protiv `--bridge` (PhotoCraft, EffectCraft, FilmCraft).
- **Gašenje bez pitanja za nesačuvano**: PhotoCraft, DesignCraft i FilmCraft (metoda `app.quit`).
- **Zatvaranje bez pitanja kroz `engine.execute`**: PhotoCraft, DesignCraft i EffectCraft. VectorCraft isto radi u headless režimu i u `command.batch`.
- **Dijalozi**: komande bez `path` otvaraju dijaloge za fajlove; kod DesignCraft-a i FilmCraft-a oni blokiraju UI nit.
- **Neuspeo bind ne zaustavlja aplikaciju**, nego ona radi bez kanala i to javlja samo na stderr.

## Provera (AC 2 i 3)
- Skripta u scratchpad-u (samo čita) proverila je svih **1 119** citata sa putanjom: svih 248 fajlova postoji i nijedan citirani red nije veći od dužine fajla. Proverila je i 7 citata odeljaka (`§`), kao i 529 skraćenih `:N` citata u odnosu na fajl na koji se odnose. Dvosmislene skraćenice sam zamenio punim putanjama.
- Ručno sam proverio sadržaj 17 ključnih citata (portovi, timeout-i, `app.quit`, `file.close`, `library.delete`, `media.makeOffline`, bridge adrese, bind). Svi kažu ono što dokument tvrdi.
- Svih šest repoa (vectorcraft `2ac3ba2b`, photocraft `308ef632`, lightcraft `76b53778`, designcraft `835edae`, effectcraft `0b2d85b8`, filmcraft `0800a8b0`) ima prazan `git status --porcelain` i pre i posle rada, na istom HEAD-u.
- Jedan agent je napravio pomoćni fajl u scratchpad-u ove sesije, van svih repoa.
- `cargo xtask ci` prolazi; menjan je samo `docs/APLIKACIJE.md`.
