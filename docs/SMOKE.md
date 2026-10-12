# Ručne provere sa pravim aplikacijama

Automatski testovi rade samo sa lažnim `.app` paketima (`orkestar-testkit`) i nikad ne pokreću
prave aplikacije (`AGENTS.md`). Ovde se beleže ručne provere sa aplikacijama instaliranim u
`/Applications`.

## Kako se proverava, a da se ne dira korisnikov rad

- Proverava se samo aplikacija koja **ne radi**. Ako korisnik radi u njoj, samo se zabeleži
  stanje; njegova aplikacija se ne zatvara i ne pokreće ponovo.
- `ORKESTAR_HOME` i `ORKESTAR_WORKSPACE` pokazuju na privremeni folder, pa se pravi
  `~/.orkestar` i `~/Orkestar` ne prave. `HOME` ostaje pravi, da bi se našao `/Applications`.
- Aplikacija dobija izolovan profil (`VECTORCRAFT_CONFIG_DIR` na privremeni folder kroz
  okruženje daemon-a, odnosno `open --env`). Tako se ne diraju korisnikova podešavanja,
  `Data Recovery` i biblioteke.
- `launchctl setenv` se odmah poništava (`ork apps always-on … --off`, `launchctl unsetenv`).
- Na kraju se proverava da aplikacija ne radi i da nema ostavljenih promenljivih.

## 2026-10-12 — VectorCraft 0.9.0: pokretanje sa kanalom, zatvaranje, `always-on`

Okruženje: macOS 27.0.1, `/Applications/VectorCraft.app` 0.9.0. Pre provere VectorCraft nije
radio, a port 7979 je bio slobodan.

```sh
S=$(mktemp -d)
ork() { env ORKESTAR_HOME=$S/h ORKESTAR_WORKSPACE=$S/w VECTORCRAFT_CONFIG_DIR=$S/vc-profile ork "$@"; }
```

### 1. Pokretanje sa kanalom, prikačinjanje, regularno zatvaranje

```
$ ork apps status vectorcraft
VectorCraft: ne radi
  verzija:  0.9.0
  putanja:  /Applications/VectorCraft.app
  kanal:    7979 (ne odgovara)
  vectorcraft-cli: nije instaliran
$ ork apps start vectorcraft
VectorCraft pokrenut sa kanalom na portu 7979 (pid 27654)
$ ps -axww -o pid=,command= | grep VectorCraft.app/Contents/MacOS
27654 /Applications/VectorCraft.app/Contents/MacOS/VectorCraft --control 7979 --automation-read-root /Users/<korisnik> --automation-write-root <S>/w
$ ork apps status vectorcraft
VectorCraft: radi sa kanalom
  …
  pid:      27654
  kanal:    7979 (odgovara)
$ ork apps start vectorcraft
VectorCraft već radi sa kanalom na portu 7979 (pid 27654); Orkestar ga koristi
$ ork apps stop vectorcraft
VectorCraft zatvoren (preko kontrolnog kanala)
```

U `~/.orkestar/logs/apps/vectorcraft.log` VectorCraft je zabeležio:
- `control server listening on 127.0.0.1:7979`;
- `control channel confined to the automation roots: read Some("/Users/<korisnik>"), write Some("<S>/w")`;
- na kraju `quitting`.

### 2. Aplikacija otvorena bez kanala (kao iz Dock-a) i potvrđeno ponovno pokretanje

`open -a` pokreće aplikaciju preko LaunchServices, kao Dock i Finder: bez argumenata i bez
okruženja ljuske.

```
$ open --env VECTORCRAFT_CONFIG_DIR=<S>/vc-profile -a /Applications/VectorCraft.app
$ ork apps status vectorcraft
VectorCraft: radi bez kontrolnog kanala (`ork apps restart vectorcraft` ga pokreće sa kanalom)
  …
  pid:      27705
  kanal:    7979 (ne odgovara)
$ ork apps start vectorcraft
greška: VectorCraft radi bez kontrolnog kanala (pid 27705); `ork apps restart vectorcraft` ga zatvara (moći ćete da sačuvate izmene) i pokreće sa kanalom
$ ork apps restart vectorcraft < /dev/null
greška: VectorCraft radi bez kontrolnog kanala (pid 27705). Zatvoriću ga regularno (moći ćete da sačuvate izmene) i pokrenuti sa kanalom. Nastaviti?
potrebna je potvrda: pokrenite u terminalu ili dodajte --yes
$ ork apps restart vectorcraft --yes
VectorCraft ponovo pokrenut sa kanalom na portu 7979 (pid 27769)
```

Bez kanala, regularno zatvaranje ide preko macOS-a:

```
osascript -e 'if application "/Applications/VectorCraft.app" is running then' \
          -e 'ignoring application responses' \
          -e 'tell application "/Applications/VectorCraft.app" to quit' \
          -e 'end ignoring' -e 'end if'
```

VectorCraft (pid 27705) se zatvorio, a nova instanca je pokrenuta sa kanalom. Nije bilo
otvorenih dokumenata, pa nije bilo ni pitanja za čuvanje.

### 3. `launchctl setenv` uključuje kanal i pri otvaranju iz Dock-a

Prvo direktna provera, pre koda:

```
$ launchctl setenv VECTORCRAFT_CONTROL_PORT 7979
$ launchctl setenv VECTORCRAFT_CONFIG_DIR <T>/vc-profile
$ open -a /Applications/VectorCraft.app
(proces 17944: /Applications/VectorCraft.app/Contents/MacOS/VectorCraft — bez argumenata)
$ launchctl unsetenv VECTORCRAFT_CONTROL_PORT; launchctl unsetenv VECTORCRAFT_CONFIG_DIR
port 7979 otvoren posle ~2 s
→ {"id":1,"method":"ui.inspect","params":{}}
← {"id":1,"ok":true,"result":{"activeDocument":null,"background":[],…,"documents":[],…}}
→ {"id":2,"method":"app.quit","params":{}}
← {"id":2,"ok":true,"result":null}      (VectorCraft se odmah zatvorio, port 7979 zatvoren)
```

Zatim kroz `ork`:

```
$ ork apps stop vectorcraft
VectorCraft zatvoren (preko kontrolnog kanala)
$ ork apps always-on vectorcraft
VectorCraft: kanal se uključuje i kad se aplikacija otvori iz Dock-a ili Finder-a (port 7979).
Važi od sledećeg otvaranja; aplikacija koja već radi mora da se ponovo pokrene. Daemon to obnavlja posle restarta računara.
  launchctl setenv VECTORCRAFT_CONTROL_PORT 7979
  launchctl setenv VECTORCRAFT_AUTOMATION_READ_ROOT /Users/<korisnik>
  launchctl setenv VECTORCRAFT_AUTOMATION_WRITE_ROOT <S>/w
$ open --env VECTORCRAFT_CONFIG_DIR=<S>/vc-profile -a /Applications/VectorCraft.app
$ ork apps always-on vectorcraft --off
VectorCraft: kanal se više ne uključuje pri otvaranju iz Dock-a ili Finder-a.
$ launchctl getenv VECTORCRAFT_CONTROL_PORT
(prazno)
$ ork apps status vectorcraft
VectorCraft: radi sa kanalom
  …
  pid:      27808
  kanal:    7979 (odgovara)
$ ork apps stop vectorcraft
VectorCraft zatvoren (preko kontrolnog kanala)
```

Na kraju: VectorCraft ne radi, nema `launchctl` promenljivih, daemon je zaustavljen, privremeni
folderi su obrisani.

### Šta nije provereno

- PhotoCraft nije pokretan; njegov token i zatvaranje preko macOS-a pokrivaju testovi sa
  lažnim paketom.
- Pitanje za čuvanje izmena pri zatvaranju nije pokrenuto, jer nije bilo otvorenih dokumenata.
  Ponašanje sa izmenjenim dokumentom (aplikacija pita i čeka, `ork` posle 30 s javlja da čeka
  korisnika) pokrivaju testovi.
- Otvaranje bez `VECTORCRAFT_CONFIG_DIR` (sa pravim profilom korisnika) nije rađeno, da bi
  korisnikovi podaci ostali netaknuti.

## 2026-10-12 — VectorCraft 0.9.0: `ork app` (`call`, `inspect`, `screenshot`)

Okruženje je isto kao gore: privremeni `ORKESTAR_HOME`/`ORKESTAR_WORKSPACE` i
`VECTORCRAFT_CONFIG_DIR`. Pre provere VectorCraft nije radio, a port 7979 je bio slobodan.

### 1. Zahtevi preko daemon-a

```
$ ork apps start vectorcraft
VectorCraft pokrenut sa kanalom na portu 7979 (pid 61935)
$ ork app vectorcraft inspect
{ "activeDocument": null, "documents": [], "perf": {"fps": 194.5, …}, "window": [1440.0, 900.0], … }
$ ork app vectorcraft call engine.commands '{"filter":"file.new"}' --read
[ { "enabled": true, "id": "file.new", "label": "New…", "menu": ["File"], "params": "{preset?: …}", … }, … ]
$ ork app vectorcraft call engine.execute '{"command":"file.new","params":{"name":"Orkestar provera","width":320,"height":200}}'
{ "index": 0, "previewMode": "default" }
$ ork app vectorcraft call ui.render '{"path":"<S>/w/snimci/render.png"}'
{ "height": 200, "path": "<S>/w/snimci/render.png", "width": 320 }
$ file <S>/w/snimci/render.png
PNG image data, 320 x 200, 8-bit/color RGBA, non-interlaced
```

- `ui.render` je dao prazan beo artboard novog dokumenta.
- Svaki poziv je zapisan kao zadatak `app_command`: 10 zadataka, 6 završenih i 4 neuspela
  snimka. Uz njih je zapisano 10 događaja `tool_call` i 10 događaja `tool_result`.
- `ork app … | head -3` je prvo pao sa `failed printing to stdout: Broken pipe` (panic u
  `println!`). Ispravljeno je, a test `a_closed_stdout_is_not_a_panic` čuva ispravku. Ponovljeno
  sa pravim VectorCraft-om: tri reda i izlazni kod 0.

### 2. Snimak prozora: nije uspeo, prozor nije bio vidljiv

```
$ ork app vectorcraft screenshot
greška: VectorCraft: ui.screenshot: no frame was presented (screen locked, window minimized or fully covered); ui.render still renders the artboard
ako je prozor pokriven ili minimizovan: `ork app vectorcraft screenshot --focus` ga podiže ispred ostalih (uzima fokus)
$ ork app vectorcraft screenshot --focus
greška: VectorCraft: ui.screenshot: no frame was presented (…)
$ osascript -e 'tell application "/Applications/VectorCraft.app" to activate'
$ ork app vectorcraft screenshot
greška: VectorCraft: ui.screenshot: no frame was presented (…)
```

- Ekran nije bio zaključan (`IOConsoleLocked = No`), a korisnik je bio aktivan.
- Ispred je bila igra preko celog ekrana; prema System Events, prednji proces je bio
  `LeagueofLegends`. VectorCraft je crtao (`perf.fps` ≈ 194), ali nijedan frejm nije stigao na
  ekran.
- Ni `focus: true` ni `activate` nisu doveli prozor ispred igre.
- Dalji pokušaji su prekinuti da se korisnik ne ometa.
- **Snimak prozora pravog VectorCraft-a ostaje neproveren.** Ponoviti kad je prozor vidljiv:

  ```sh
  ork apps start vectorcraft && ork app vectorcraft screenshot && ork apps stop vectorcraft
  ```

Na kraju:
- `ork apps stop vectorcraft` → `VectorCraft zatvoren (preko kontrolnog kanala)`; novi
  dokument nije bio označen kao izmenjen, pa VectorCraft nije pitao za čuvanje;
- daemon je zaustavljen, port 7979 je slobodan i nema `launchctl` promenljivih;
- privremeni folder je obrisan.

## 2026-10-12 — VectorCraft 0.9.0: komande instalirane verzije (`ork app vectorcraft commands`)

Okruženje je isto kao gore. Pre provere VectorCraft nije radio, a port 7979 je bio slobodan.

```
$ ork apps start vectorcraft
VectorCraft pokrenut sa kanalom na portu 7979 (pid 220)
$ ork app vectorcraft commands > komande.txt
$ ork apps stop vectorcraft
VectorCraft zatvoren (preko kontrolnog kanala)
```

U `~/.orkestar/logs/daemon.log` daemon je zabeležio
`VectorCraft 0.9.0: pročitano 1007 komandi`: spisak je pročitan pri pokretanju i sačuvan.
Sve ispod je urađeno dok VectorCraft **nije radio**, iz sačuvanog spiska:

```
$ ork app vectorcraft commands
VectorCraft 0.9.0: 1007 komandi (čitanje 54, izmena 877, rizično 76); pročitano 2026-10-12 13:02 UTC

izmena   app.home                                 Home
…
rizično  document.save                            Save Document — piše preko postojećeg fajla: piše fajl i bez pitanja zamenjuje postojeći
čitanje  file.list                                List Folder
rizično  file.print                               Print — izlazi van aplikacije: štampa na pravi štampač bez dijaloga
rizično  library.delete                           Delete Library — briše ili premešta fajlove: briše fajl biblioteke, bez undo-a
rizično  plugin.install                           Install Plug-in — instalira ili pokreće kod: instalira plug-in za ovu sesiju
čitanje  prefs.get                                Get Preferences
rizično  prefs.set                                Set Preference — trajno menja podešavanja
…
$ ork app vectorcraft commands --filter quit
VectorCraft 0.9.0: 1 od 1007 komandi (filter „quit“; čitanje 0, izmena 0, rizično 1); pročitano 2026-10-12 13:02 UTC

rizično  app.quit  Quit VectorCraft — gasi aplikaciju: pita za izmenjene dokumente (saveChanges)
$ ork app vectorcraft commands --filter file.close
VectorCraft 0.9.0: 2 od 1007 komandi (filter „file.close“; čitanje 0, izmena 0, rizično 2); pročitano 2026-10-12 13:02 UTC

rizično  file.close     Close — odbacuje nesačuvane izmene: u aplikaciji pita; u headless režimu i u command.batch zatvara bez pitanja
rizično  file.closeAll  Close All — odbacuje nesačuvane izmene: u aplikaciji pita; u headless režimu i u command.batch zatvara bez pitanja
```

**Rizične komande po razlogu** (ukupno 76):

| razlog | broj |
|---|---|
| pisanje preko fajla | 38 |
| brisanje ili premeštanje fajlova | 12 |
| trajna podešavanja | 10 |
| izlazak van aplikacije | 7 |
| kod | 5 |
| odbacivanje izmena | 3 |
| gašenje | 1 |

- **Iz dokumenta:** 25 rizičnih je razvrstano prema `docs/APLIKACIJE.md`; to je svih 25 komandi koje dokument navodi za VectorCraft, pa sve postoje u 0.9.0.
- **Ispravke pravila po imenu**, posle pregleda celog spiska:
  - više nisu rizične: `text.discardEmpty`, `object.path.cleanUp`, `select.save`, `clipboard.export*`, `ui.save*`/`*Dialog`, `plugin.dialog`, `object.pattern.saveCopy` i `document.exportSettings`. To su izmene dokumenta, rad sa clipboard-om ili otvaranje dijaloga; `document.exportSettings` samo vraća podešavanja;
  - postale su rizične: `file.newPresets.delete`, `stroke.widthProfile.delete`, `shortcuts.set|reset|import` i `*.presets.import`;
  - prvi ispis, dok je VectorCraft još radio i sa prvom verzijom pravila, imao je čitanje 52, izmena 874 i rizično 81;
  - posle ispravki spisak je ponovo razvrstan iz baze, bez ponovnog pokretanja aplikacije.

Na kraju: VectorCraft ne radi, daemon je zaustavljen, port 7979 je slobodan, a privremeni
folder je obrisan.

## 2026-10-12 — `ork updates` sa pravim GitHub izdanjima

Okruženje:
- pravi `HOME`, pa se aplikacije traže u `/Applications`, gde su VectorCraft 0.9.0 i PhotoCraft 0.7.0;
- `ORKESTAR_HOME` i `ORKESTAR_WORKSPACE` u privremenom folderu, pa je keš prazan;
- podrazumevani `updates.release_url` (`api.github.com`).

```
$ ork updates
aplikacija   instalirano  najnovija  izdata      DMG  CLI zip  SHA256SUMS  stanje
VectorCraft  0.9.0        0.9.0      2026-10-11  da   da       da          najnovija
PhotoCraft   0.7.0        0.7.0      2026-10-11  da   da       da          najnovija
LightCraft   —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana
DesignCraft  —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana
EffectCraft  —            0.8.0      2026-10-11  da   da       da          dostupna, nije instalirana
FilmCraft    —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana

Upravo provereno.
$ ork updates | tail -1
Iz keša, provereno 2026-10-12 13:14 UTC; `ork updates --refresh` proverava odmah.
```

- **Prvi poziv:** šest upita istovremeno. Daemon je zabeležio `VectorCraft: najnovije zvanično izdanje 0.9.0` i isto za ostalih pet.
- **Drugi poziv:** odgovor je iz keša, bez upita.
- **Ukupno upita prema GitHub-u ove sesije:** 12 od 60 dozvoljenih na sat (6 pri pregledu odgovora pre izrade i 6 ovde). Zaglavlje `x-ratelimit-remaining` je posle prvog upita pokazalo 59.
- **Na kraju:** daemon je zaustavljen, a privremeni folder obrisan.

## 2026-10-12 — `ork install-cli vectorcraft` i `ork install lightcraft` sa pravim izdanjima

Okruženje:
- pravi `HOME`, pa je VectorCraft 0.9.0 nađen u `/Applications`;
- `ORKESTAR_HOME`/`ORKESTAR_WORKSPACE` u privremenom folderu, pa se ništa ne instalira u pravi `~/.orkestar`.

### 1. `vectorcraft-cli` instalirane verzije

```
$ ork install-cli vectorcraft < /dev/null
VectorCraft: preuzimam i proveravam izdanje…
VectorCraft: vectorcraft-cli 0.9.0
  Preuzeto i provereno prema SHA256SUMS.txt:
    vectorcraft-cli-0.9.0-macos-universal.zip (69.8 MB, sha256 0e6fc38dd1ec432fb4a133ee1b1efe935d739f0fcb376b1925ee89473d55a61b)
  Koraci:
    1. Raspakovaću vectorcraft-cli 0.9.0 u <H>/bin/vectorcraft/0.9.0 i postaviti ga kao trenutni (<H>/bin/vectorcraft/current).
greška: Nastaviti?
potrebna je potvrda: pokrenite u terminalu ili dodajte --yes
$ ork install-cli vectorcraft --yes
…
vectorcraft-cli 0.9.0 je instaliran
  vectorcraft-cli: <H>/bin/vectorcraft/0.9.0/vectorcraft-cli („vectorcraft-cli 0.9.0“)
$ <H>/bin/vectorcraft/current/vectorcraft-cli --version
vectorcraft-cli 0.9.0
$ ork apps status vectorcraft
  verzija:  0.9.0
  vectorcraft-cli: 0.9.0
```

- **Izdanje:** `releases/tags/v0.9.0`. SHA256 zip-a je isti kao u zvaničnom `SHA256SUMS.txt`.
- **Šta je u `0.9.0/`:** `vectorcraft-cli` (potpis „valid on disk“, `TeamIdentifier=DJ6XS33FX8`), `README.md` i licence. `current` pokazuje na `0.9.0`.
- **Zapis:** red u `updates` (`0.9.0`, `ok`) i zapis `install_cli` u `audit`.
- **Prvi poziv** bez `--yes` je samo preuzeo i proverio zip. Drugi ga je uzeo iz keša (`cache/downloads/vectorcraft-0.9.0/`).

### 2. Pravi DMG, ali ne u `/Applications`

LightCraft nije instaliran na ovoj mašini. `app_dirs` i `install_dir` su postavljeni na privremeni
folder `<S>/Apps`.

```
$ ork install lightcraft --yes
LightCraft: preuzimam i proveravam izdanje…
LightCraft: instalacija 0.6.0
  Preuzeto i provereno prema SHA256SUMS.txt:
    lightcraft-0.6.0-macos-universal.dmg (101.2 MB, sha256 73021243e351d7a5ea78f0c8aad7a7e9abba471b7be32e8fcd4d03e98078b50a)
    lightcraft-cli-0.6.0-macos-universal.zip (97.4 MB, sha256 e87014d49d4dbf00851f5ff3005ecd0d5418ccd77af4f72aa750374e3f4803ce)
  Koraci:
    1. Kopiraću LightCraft 0.6.0 iz DMG-a u <S>/Apps/LightCraft.app.
    2. Raspakovaću lightcraft-cli 0.6.0 u <H>/bin/lightcraft/0.6.0 i postaviti ga kao trenutni (<H>/bin/lightcraft/current).
LightCraft 0.6.0 je instaliran: <S>/Apps/LightCraft.app
  lightcraft-cli: <H>/bin/lightcraft/0.6.0/lightcraft-cli („lightcraft-cli 0.6.0“)
$ spctl -a -vv <S>/Apps/LightCraft.app
<S>/Apps/LightCraft.app: accepted
source=Notarized Developer ID
origin=Developer ID Application: Learning Machines LLC (DJ6XS33FX8)
```

- **Instalirana aplikacija:** verzija u `Info.plist` je 0.6.0, a `ork apps status lightcraft` je vidi zajedno sa `lightcraft-cli: 0.6.0`.
- **Upozorenja:** Gatekeeper je prihvatio aplikaciju, pa ih nije bilo.
- **Disk-slika:** posle instalacije nije ostala nijedna montirana.
- **Aplikacija nije pokretana.** Privremeni folderi su obrisani, a daemon je zaustavljen.

### Šta nije provereno

- **Ažuriranje i vraćanje prave aplikacije** u `/Applications`: na ovoj mašini su instalirane samo najnovije verzije, a korisnikove aplikacije se ne diraju. Ta putanja je pokrivena testovima sa pravim DMG-ovima i lažnim paketima: zatvaranje, `stare-verzije`, `keep_old_versions`, vraćanje i pogrešan SHA256.
- **Pisanje u pravi `/Applications`:** proverava se tek pri pravom ažuriranju. Bez prava za pisanje Orkestar javlja grešku i ne koristi `sudo`; to pokriva test.
