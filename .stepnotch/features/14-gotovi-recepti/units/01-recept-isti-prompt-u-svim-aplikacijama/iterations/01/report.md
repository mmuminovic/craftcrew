---
schema_version: 1
iteration: 1
intent: initial
summary: "Ugrađeni recept recipes/isti-prompt-svuda.toml: agent korak sa foreach = \"installed\", mode = \"per_app\", prompt iz vars.prompt i {{app}}, pa nova vrsta koraka `summary` (bez AI) koja pravi rezime.md u folderu prvog zadatka pokretanja: tabela aplikacija, stanje, broj snimaka, poslednji snimak, završni tekst. Instance foreach koraka sada rade istovremeno, a neuspela ne zaustavlja ostale. --dry-run i e2e sa lažnim agentom (svaki pravi snimak svoje aplikacije) i lažnim aplikacijama prolaze."
created_at: 2026-10-13T09:30:00Z
criteria_met: [1, 2]
follow_ups:
  - "Unit piše `foreach = \"{{installed_apps}}\"`, a format recepta (13/01) to zove `foreach = \"installed\"`. Recept koristi postojeći oblik, isto značenje. Ako treba baš to ime, lako se doda kao drugo ime (serde alias)."
  - "Završni korak je nova vrsta koraka `kind = \"summary\"` (proširenje formata iz 13/01; schema.json je osvežen). Razlog: rezime mora tačno da navede stanje, broj snimaka i putanju poslednjeg snimka svakog zadatka. Agent bi to radio nepouzdano i trošio pretplatu, a lažni agent u testu ga ne bi napisao."
  - "Promena u izvršavanju (daemon): instance jednog foreach koraka ranije su rađene jedna po jedna i staju na prvoj neuspeloj. Sada se sve pokreću odmah, čeka se na sve, a greške se skupljaju. „Agent po aplikaciji“ tako zaista radi istovremeno, u granicama concurrency.claude/codex/global (podrazumevano 2 Claude agenta odjednom)."
  - "Izlaz foreach koraka ({{steps.x.output}}) sada ima prefiks aplikacije po redu, npr. „[vectorcraft] …“."
  - "Lažni agent (testkit) prima \"$APP\" u FAKE_MCP_CALLS: prvu aplikaciju zadatka, preko apps_list. Tako ista lista poziva odgovara agentu svake aplikacije."
  - "Na pravim aplikacijama i sa pravim agentima recept nije pokretan (troši pretplatu)."
---

# Recept: isti prompt u svim aplikacijama

## Šta je urađeno

**`recipes/isti-prompt-svuda.toml`** (ugrađen, u binaru kroz `catalog::BUILTIN`):
- `[vars.prompt]` je obavezan; bez njega: „Promenljiva `prompt` … nije zadata: `--var prompt=…`“.
- Korak `svuda`:
  - `kind = "agent"`, `foreach = "installed"`, `mode = "per_app"`, `on_fail = "continue"`;
  - prompt je `{{vars.prompt}}` i uputstvo „Radiš u aplikaciji {{app}}. Kad završiš, napravi snimak ekrana (app_screenshot)…“.
  - Svaka instalirana aplikacija dobija svog agenta; neinstalirane se ni ne pokreću.
- Korak `rezime`: `kind = "summary"`, `needs = ["svuda"]`.

**Vrsta koraka `summary`** (`orkestar-recipes` i daemon):
- nema aplikacija ni polja svoje vrste; mora imati `needs`; `foreach` na njoj je greška;
- u radu piše `rezime.md` u folder prvog zadatka pokretanja (najstariji zadatak svih koraka), sa naslovom „# Rezime: <recept>“;
- tabela ima red za svaki zadatak koraka iz `needs`: aplikacija, stanje, broj snimaka (`snimci/*.png`), putanja poslednjeg snimka, završni tekst u jednom redu (`|` je zaštićen);
- korak bez zadataka (npr. preskočen) dobija red sa razlogom;
- izlaz koraka je sam markdown, a fajl je `rezime.md`.
- U `--dry-run`-u: „rezime koraka svuda: tabela … fajl: ‹folder prvog zadatka›/rezime.md (bez AI)“.

**Izvršavanje `foreach` koraka:** sve instance se pokreću odmah, pa se čeka na sve, a jedna neuspela ne zaustavlja ostale (vidi follow_ups).

## Kriterijumi

1. **Ispunjeno.** `recipes/isti-prompt-svuda.toml`: `foreach` preko instaliranih aplikacija, agent po aplikaciji, zajednički rezime sa snimkom iz svake. U e2e testu svaki lažni agent napravi snimak svoje aplikacije preko huba (`app_screenshot` sa `$APP`), a `rezime.md` ima red po aplikaciji sa „gotovo | 1 | `…/snimci/01-<app>.png`“ i završnim tekstom.
2. **Ispunjeno.**
   - `--dry-run` je tačan: po jedna instanca za VectorCraft, PhotoCraft i LightCraft (instalirane u testu, bez ostalih); „agent: claude (agent po aplikaciji)“; prompt sa `{{app}}` popunjenim za svaku; rezime kao drugi korak; ništa nije pokrenuto.
   - E2E sa lažnim agentom i lažnim aplikacijama prolazi (`apps/ork/tests/recipes.rs::the_same_prompt_everywhere`):
     - tri zadatka, svaki u jednoj aplikaciji, bar dva istovremeno;
     - svakom je rečeno koja je njegova aplikacija;
     - rezime je na pravom mestu, sa pravim redovima.
   - `crates/recipes/tests/recipes.rs` proverava da je svaki ugrađeni recept ispravan i bez upozorenja, i da je isti kao fajl u `recipes/`; tu su i pravila za `summary`.

## Provera

`cargo xtask ci` prolazi.
