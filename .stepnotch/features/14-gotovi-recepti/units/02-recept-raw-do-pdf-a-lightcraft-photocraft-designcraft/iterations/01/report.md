---
schema_version: 1
iteration: 1
intent: initial
summary: "Ugrađeni recept recipes/raw-do-pdf.toml: razvij (agent, LightCraft) → u-photocraft (prenos JPG, otvori) → retus (agent, PhotoCraft); nov-dokument (DesignCraft file.new A4, paralelno sa razvijanjem) → u-designcraft (prenos PNG, as = place) → prelom (agent, DesignCraft) → pdf (DesignCraft file.exportPdf u vars.out). E2e sa lažnim aplikacijama prolazi; i bez LightCraft-a i DesignCraft-a jasno preskače korake. Ručni test nije izveden, jer LightCraft i DesignCraft nisu instalirani; postupak je u docs/SMOKE.md."
created_at: 2026-10-13T10:30:00Z
criteria_met: [1, 2]
follow_ups:
  - "Kriterijum 3 je delimičan. Sa lažnim aplikacijama prolazi, a postupak ručnog testa je zapisan u docs/SMOKE.md. Sam ručni test nije izveden: u /Applications su samo VectorCraft, PhotoCraft i EffectCraft, a instalacija LightCraft-a i DesignCraft-a je korak korisnika (unit ga tako i navodi). Posle instalacije, postupak iz SMOKE.md treba izvesti (troši pretplatu: tri agent koraka) i dopisati rezultat."
  - "Dodat je korak `nov-dokument` (DesignCraft file.new, preset A4, naslov iz vars.naslov), kog nema u spisku koraka unita. Kriterijum 1 traži „novi dokument“ u DesignCraft-u, a postavljanje slike traži aktivan dokument. Korak ne zavisi od ostalih, pa radi istovremeno sa razvijanjem (druga aplikacija)."
  - "Dodata je promenljiva `naslov` (podrazumevano „Koncert“) za prelom. Obavezne su samo `raw` i `out`."
  - "LightCraft izvozi izabranu fotografiju biblioteke (app.export). Agentu u koraku `razvij` je rečeno da razvijenu fotografiju ostavi izabranu; to treba potvrditi na pravoj aplikaciji (navedeno u SMOKE.md)."
  - "`out` mora biti u ~/Orkestar: DesignCraft pokrenut iz Orkestra piše samo ispod tog korena. To piše u opisu promenljive."
  - "Kad nijedna potrebna aplikacija nije instalirana, svi koraci su preskočeni, a pokretanje se završava kao „gotovo“ (preskakanje je upozorenje, ne greška, po formatu iz 13/01). Svaki preskočen korak ima jasnu poruku u izlazu."
---

# Recept: RAW do PDF-a

## Šta je urađeno

**`recipes/raw-do-pdf.toml`** (ugrađen; `catalog::BUILTIN`):

| korak | vrsta | aplikacija | šta |
|---|---|---|---|
| `razvij` | agent (`per_app`) | LightCraft | uvozi `{{vars.raw}}` (kopija), razvija, ostavlja fotografiju izabranu, snimak |
| `u-photocraft` | transfer, `jpg`, `open` | LightCraft → PhotoCraft | adapter: LightCraft `app.export {format: jpeg}` → PhotoCraft `app.open` |
| `retus` | agent (`per_app`) | PhotoCraft | retušira otvorenu fotografiju (`{{steps.u-photocraft.files}}`), snimak |
| `nov-dokument` | app | DesignCraft | `file.new {preset: "A4", title: "{{vars.naslov}}"}`, istovremeno sa `razvij` |
| `u-designcraft` | transfer, `png`, `place` | PhotoCraft → DesignCraft | adapter: PhotoCraft `app.save` (.png) → DesignCraft `file.place` |
| `prelom` | agent (`per_app`) | DesignCraft | prelama stranu sa fotografijom i naslovom, snimak |
| `pdf` | app | DesignCraft | `file.exportPdf {path: "{{vars.out}}"}` |

- Promenljive: `raw` i `out` su obavezne, `naslov` je podrazumevano „Koncert“.
- Režim se može zadati po koraku (`permission = …`, opisano u komentaru na vrhu recepta) ili za sve korake pri pokretanju.
- Agenti dobijaju putanje fajlova prethodnih prenosa kroz `{{steps.<id>.files}}`.

**Testovi** (`apps/ork/tests/recipes.rs`):
- `raw_to_pdf_through_three_apps` (lažni LightCraft, PhotoCraft, DesignCraft, lažni agent):
  - `--dry-run`: koraci, aplikacije, promptovi, prenosi, komande sa parametrima, tri agenta „agent po aplikaciji“;
  - pravo pokretanje: stanje „gotovo“, redosled koraka; `nov-dokument` počinje pre nego što se `razvij` završi;
  - vrste zadataka: agent u jednoj aplikaciji, transfer, app_command;
  - zahtevi aplikacijama u redu: `app.export` (jpeg) → `app.open` → `app.save` (png) → `file.place` → `file.exportPdf`; `file.new {preset: A4, title: Koncert}`;
  - PDF postoji, a agenti su dobili putanje JPG-a i PNG-a i naslov.
- `raw_to_pdf_without_lightcraft_and_designcraft` (instalirani samo VectorCraft i PhotoCraft):
  - dry-run i pravo pokretanje jasno kažu da se koraci preskaču i zašto, a zavisni koraci su preskočeni uz razlog;
  - ništa nije urađeno ni u aplikacijama ni u agentima.
- `crates/recipes/tests/recipes.rs::the_built_in_recipes_are_valid` proverava i ovaj recept: ispravan je, bez upozorenja i isti kao fajl.

**Dokumentacija:**
- `docs/SMOKE.md`: postupak ručnog testa sa izolovanim profilima (`LIGHTCRAFT_CONFIG_DIR`, `LIGHTCRAFT_LIBRARY`, `PHOTOCRAFT_CONFIG_DIR`, `DESIGNCRAFT_CONFIG_DIR`) i šta posle njega treba zapisati;
- `docs/ARHITEKTURA.md`: spisak gotovih recepata.

## Kriterijumi

1. **Ispunjeno.** Tok je LightCraft (otvori RAW, razvij, izvezi JPG) → prenos → PhotoCraft (retuš, izvezi PNG) → prenos → DesignCraft (novi dokument, postavi sliku, izvezi PDF). Izvozi JPG i PNG idu kroz prenose.
2. **Ispunjeno.**
   - Bez AI, preko adaptera: prenosi; novi dokument i PDF preko DesignCraft komandi koje i njegov adapter koristi (`file.new`, `file.exportPdf`).
   - Agent: kreativni delovi, tj. razvijanje, retuš i prelom.
3. **Delimično, nije u criteria_met.** Sa lažnim aplikacijama prolazi i postupak je zapisan u `docs/SMOKE.md`, ali ručni test na pravim aplikacijama nije izveden: LightCraft i DesignCraft nisu instalirani, a to je korak korisnika.

## Provera

`cargo xtask ci` prolazi.
