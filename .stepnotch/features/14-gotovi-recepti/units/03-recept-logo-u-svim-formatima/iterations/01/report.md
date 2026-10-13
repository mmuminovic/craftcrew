---
schema_version: 1
iteration: 1
intent: initial
summary: "Ugrađeni recept recipes/logo-svuda.toml, bez AI: aktivni VectorCraft dokument → document.export SVG, PDF i PNG po veličini iz vars.velicine (podrazumevano 1 i 2) u ~/Orkestar/razmena/logo/<ime>…, pa prenos PNG-a u PhotoCraft kao novi dokument (pregled). Bez otvorenog dokumenta recept staje sa porukom „Otvori logo u VectorCraft-u pa pokreni ponovo“. Za to je format recepta proširen: foreach preko liste iz promenljive ({{item}}), {{workspace}}, broj iz šablona celog parametra, fail_message. E2e sa lažnim aplikacijama prolazi."
created_at: 2026-10-13T11:40:00Z
criteria_met: [1, 2]
follow_ups:
  - "Format recepta (13/01) je proširen da bi ovaj recept mogao da postoji:"
  - "— `foreach` prima i tekst sa vrednostima odvojenim zarezom (obično promenljivu, `\"{{vars.velicine}}\"`), sa `{{item}}` po instanci. Kod `foreach` preko aplikacija `{{item}}` je ime aplikacije."
  - "— Šablon `{{workspace}}` daje apsolutnu putanju ~/Orkestar (aplikacije traže cele putanje)."
  - "— Parametar koji je ceo jedan šablon postaje broj kad se popuni brojem: `scale = \"{{item}}\"` → 2, jer VectorCraft-ov `scale` u document.export je broj."
  - "— Polje `fail_message`: poruka korisniku kad korak ne uspe, a razlog ide iza nje."
  - "— Za fajl koji app korak piše u ~/Orkestar daemon napravi folder (razmena/logo/)."
  - "— schema.json je osvežen, a validacija i testovi pokrivaju nova pravila."
  - "`vars.velicine` su faktori razmere, „1, 2“ (= 1x i 2x), a imena fajlova su `<ime>@1x.png`, `<ime>@2x.png`. Unit kaže „1x i 2x“: brojevi su izabrani jer ih VectorCraft-ov document.export traži."
  - "Pregled u PhotoCraft-u je prenos aktivnog VectorCraft dokumenta kao PNG (as = open), kao u unitu. Taj PNG ide u ~/Orkestar/razmena/ (ime po dokumentu i vremenu), ne u logo/, jer prenos tako imenuje fajlove."
  - "„No document open“ je proveren u VectorCraft izvoru (engine/src/cmd/mod.rs: `no document open`). Lažni VectorCraft to sada glumi sa `FAKE_NO_DOCUMENT`. Na pravom VectorCraft-u recept nije pokretan."
  - "Van obima: popravljen je test apps/ork/tests/daemon.rs::many_first_calls_at_once_share_one_daemon, koji je dva puta zaustavio ci na više minuta (posle 60 s cargo prijavi da test predugo radi). Uzrok je trka na macOS-u: cev deteta postaje close-on-exec tek posle pravljenja, pa je `ork` pokrenut iz druge niti nasledi i preda daemon-u koji pokreće, a test zauvek čeka kraj cevi. Test sada piše izlaz u fajlove. Sam daemon i dalje može da nasledi tuđe fajl-deskriptore od procesa koji ga pokreće; potpuna popravka (POSIX_SPAWN_CLOEXEC_DEFAULT ili zatvaranje deskriptora pri startu daemon-a) traži unsafe, koji je u projektu zabranjen."
---

# Recept: logo u svim formatima

## Šta je urađeno

**`recipes/logo-svuda.toml`** (ugrađen; `catalog::BUILTIN`). Svi koraci su bez AI.

| korak | vrsta | šta |
|---|---|---|
| `svg` | app, VectorCraft | `document.export {path: "{{workspace}}/razmena/logo/{{vars.ime}}.svg", format: "svg"}`; `fail_message = "Otvori logo u VectorCraft-u pa pokreni ponovo"` |
| `pdf` | app, VectorCraft | isto, PDF (`needs = ["svg"]`) |
| `png` | app, VectorCraft, `foreach = "{{vars.velicine}}"` | `document.export {path: …/{{vars.ime}}@{{item}}x.png, format: "png", scale: {{item}}}` za svaku veličinu |
| `pregled` | transfer VectorCraft → PhotoCraft, `png`, `as = "open"` | PNG aktivnog dokumenta otvoren kao novi PhotoCraft dokument |

- Promenljive: `ime` (podrazumevano „logo“) i `velicine` (podrazumevano „1, 2“).
- Komande su one koje VectorCraft adapter koristi za izvoz (`document.export {path, format}`); prenos ide kroz adaptere obe aplikacije.
- Bez otvorenog dokumenta prvi izvoz ne uspe („no document open“). Korak `svg` tada kaže „Otvori logo u VectorCraft-u pa pokreni ponovo (…)“, ostali koraci se preskaču, a ista poruka je i greška celog recepta u terminalu. Recept ništa ne bira sam.

**Proširenja motora recepata** su opisana u follow_ups.

**Testovi:**
- `apps/ork/tests/recipes.rs::a_logo_in_every_format_without_ai`:
  - dry-run (komande sa putanjama u `~/Orkestar/razmena/logo/`, `scale: 2` kao broj, prenos, nijedan agent);
  - pravo pokretanje sa `velicine = "1, 2, 3"`: fajlovi `jazz.svg`, `jazz.pdf`, `jazz@1x.png`, `jazz@2x.png`, `jazz@3x.png`;
  - VectorCraft je dobio formate i veličine kao brojeve; PhotoCraft je otvorio PNG pregleda;
  - nijedan agent nije pokrenut.
- `a_logo_with_nothing_open_stops_with_a_message`: lažni VectorCraft bez dokumenta. Recept staje sa porukom, a ostali koraci su preskočeni; ništa nije otvoreno ni napravljeno.
- `crates/recipes/tests/recipes.rs::foreach_over_a_list_item_and_workspace`: vrednosti iz promenljive, `{{workspace}}`, broj iz šablona, `fail_message` i greške za `{{item}}`/`{{app}}` na pogrešnom mestu. Proverava se i da su svi ugrađeni recepti ispravni.

## Kriterijumi

1. **Ispunjeno.** Aktivni VectorCraft dokument se izvozi kao SVG, PDF i PNG (1x i 2x) u `~/Orkestar/razmena/logo/`, a PNG se otvara kao novi PhotoCraft dokument za pregled.
2. **Ispunjeno.** Radi bez AI, samo komande i prenosi kroz adaptere, i e2e sa lažnim aplikacijama prolazi.

## Provera

`cargo xtask ci` prolazi.
