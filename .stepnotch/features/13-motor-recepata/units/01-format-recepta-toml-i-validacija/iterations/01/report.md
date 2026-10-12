---
schema_version: 1
iteration: 1
intent: initial
summary: "Nov crate orkestar-recipes: serde strukture recepta (name, description, permission, [vars.*], [[steps]] sa id, kind, apps, mode, agent, prompt, app, command, params, from, to, format, as, foreach, permission, needs, on_fail), šabloni ({{vars.x}}, {{steps.<id>.output|files}}, {{app}}) sa render-om, i provera sa greškama i upozorenjima na srpskom, svaka sa redom i kolonom u TOML fajlu (ciklus i nepostojeći korak su greške, neinstalirana aplikacija i prazan foreach upozorenja). recipes/schema.json se generiše preko schemars-a (cargo xtask recipe-schema), a test pazi da bude ažuran."
created_at: 2026-10-12T21:40:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Izvršavanje nije deo ovog unita. Za runner su spremni `skips`/`foreach_apps` (šta se preskače na ovom Mac-u i zašto) i `template::render`."
  - "Odluke o formatu koje unit nije propisao: on_fail je `stop` (podrazumevano; zavisni koraci se preskaču) ili `continue`; foreach je lista aplikacija ili \"installed\" (sve instalirane); [vars.<ime>] ima `description` i `default` (bez default-a se mora zadati); id koraka je samo slova, cifre, `_` i `-`."
  - "Transfer korak ide samo iz aplikacije (`from`). Prenos fajla iz prethodnog koraka (`file = \"{{steps.x.files}}\"`) nije u šemi, iako IPC transfer to sada ume. Lako se dodaje ako zatreba za gotove recepte."
  - "Poruke serde/toml parsera prevode se na srpski za uobičajene slučajeve (nepoznato polje ili vrednost, nedostaje polje, pogrešan tip, foreach); ostale ostaju kako ih parser kaže, uz red i kolonu."
  - "`#:schema ./schema.json` radi za recepte u `recipes/` (Taplo / Even Better TOML). Za `~/.orkestar/recipes/` treba apsolutna putanja ili podešavanje editora."
---

# Format recepta (TOML) i validacija

## Šta je urađeno

**`crates/recipes` (`orkestar-recipes`, L3)** zavisi samo od `orkestar-proto`, `serde`, `toml`, `toml_edit` i `schemars` (nova zavisnost workspace-a).

- **`model`:**
  - `Recipe`, `Var`, `Step`, `StepKind` (`agent` | `app` | `transfer`), `OnFail`, `Foreach`;
  - `deny_unknown_fields`, pa je greška u kucanju polja greška na mestu gde je napravljena;
  - `params` je proizvoljna tabela;
  - `app`/`apps`/`from`/`to` su tekst, jer smeju biti šabloni (`{{app}}`).
  - Šeme proto enuma (režim dozvola, agent, način rada, `as`, aplikacije) prave se iz njihovih `NAMES`, pa šema nudi tačno ono što parser prima.
- **`template`:**
  - čita `{{vars.x}}`, `{{steps.<id>.output}}`, `{{steps.<id>.files}}` i `{{app}}`, sa razmacima u zagradama;
  - sve ostalo je greška sa objašnjenjem;
  - `render` za izvršavanje kasnije.
- **`validate`:**
  - `check(text, installed)` vraća `Checked { recipe, errors, warnings }`; `load` vraća recept sa upozorenjima, ili greške;
  - svaki `Problem` ima poruku na srpskom, red, kolonu (u znakovima) i korak. Ispisuje se kao „red 7, kolona 10: Korak `retus` zavisi od nepostojećeg koraka `razvij`“;
  - mesto greške parsera daje njegov span. Za proveru značenja mesto daju spanovi `toml_edit` dokumenta: polje, element niza (`needs`, `apps`) ili tačno mesto `{{` šablona u tekstu.

**Greške:**
- sintaksa TOML-a;
- nepoznato polje ili vrednost;
- nedostaje `steps`, prazan recept, recept bez imena;
- nevažeći ili dupli id koraka;
- polje druge vrste koraka (npr. `command` na agentu);
- obavezna polja po vrsti: agent `prompt` i `apps` ili `foreach`; app `app` ili `foreach` i `command`; transfer `from`, `to`, `format`;
- nepoznata aplikacija;
- `needs` na nepostojeći korak ili na sebe;
- ciklus („Koraci čine krug u `needs`: `a` → `c` → `b` → `a`“);
- nepoznat šablon;
- nedefinisana promenljiva;
- izlaz koraka od kog korak ne zavisi, ni direktno ni preko drugog koraka (uz savet šta dodati u `needs`);
- `{{app}}` bez `foreach`.

**Upozorenja:**
- neinstalirana aplikacija („LightCraft nije instaliran, pa se korak preskače“);
- `foreach` bez ijedne instalirane aplikacije, ili prazan `foreach`;
- delimično instaliran `foreach` (preskaču se samo neinstalirane);
- promenljiva koja se ne koristi.
- `skips` i `foreach_apps` su javni, za runner.

**`recipes/schema.json`:**
- JSON Schema (draft 2020-12) iz `schemars`-a, sa opisima polja na srpskom;
- `cargo xtask recipe-schema` je piše;
- test pada ako fajl nije ažuran.

**Dokumentacija:** `docs/ARHITEKTURA.md` › „Recepti (format)“.

## Kriterijumi

1. **Ispunjeno.** Postoje serde strukture i provera, a greške sadrže red i kolonu u TOML fajlu. Testovi proveravaju tačne pozicije za:
   - sintaksu;
   - nepoznatu vrednost i nepoznato polje;
   - `needs`;
   - šablone;
   - dupli id;
   - polja druge vrste.
2. **Ispunjeno.**
   - Ciklus u `needs` i referenca na nepostojeći korak su greške. Dijamant nije greška.
   - Neinstalirana aplikacija je upozorenje uz poruku da se korak preskače; prazan `foreach` takođe.
3. **Ispunjeno.**
   - Korak (i recept) može imati `permission = "dangerous"`.
   - `recipes/schema.json` je generisan preko `schemars`-a i proveren testom.

Testovi su u `crates/recipes/tests/recipes.rs` (7) i u modulima (4). Ceo „RAW do PDF-a“ recept iz skice čita se i upisuje nazad isto.

## Provera

`cargo xtask ci`: fmt, clippy, svi testovi, layers i no-api prolaze.
