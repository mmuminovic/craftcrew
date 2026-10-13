---
schema_version: 1
iteration: 1
intent: initial
summary: "Ekran „Recepti“ u desktop aplikaciji: lista ugrađenih i korisničkih recepata (opis, aplikacije, neinstalirane istaknute, neispravni označeni), forma za promenljive, PermissionSelect za ceo recept i tabela koraka sa režimom po koraku (uklj. Dangerously skip permissions, uz potvrdu pre pokretanja), „Probaj bez pokretanja“ i „Pokreni“, editor korisničkih recepata (monospace TextEdit) sa greškama po redu i koloni. Daemon dobio recipes.list, recipes.preview, recipes.validate, recipes.save, a recipes.run prima step_permissions. Pokriveno integracionim testom i egui_kittest testovima."
created_at: 2026-10-13T16:30:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Dodata je i IPC metoda `recipes.preview` (nije u unitu). „Probaj bez pokretanja“ treba podatke koje daje `--dry-run`, a CLI ih računa sam."
  - "Režimi po koraku se upisuju u kopiju izvora pokretanja kao `permission` koraka (toml_edit, `orkestar_recipes::edit::with_step_permissions`). U pokretanju važe kao nivo „korak recepta“. Fajl recepta se ne menja. UI uvek šalje režim za svaki korak, onakav kakav se vidi u tabeli."
  - "Pregled toka pokrenutog recepta u aplikaciji (koraci uživo, zadaci koraka) nije urađen. Ekran prikazuje samo da je pokretanje krenulo i njegovo stanje iz push-a. Detalji su u `ork recipe runs` i na ekranu Zadaci."
  - "Vrednosti promenljivih su obični tekstovi. Nema biranja fajla kroz dijalog za promenljive koje su putanje."
  - "Prvo pokretanje `cargo xtask ci` je palo na `crates/agents/tests/codex.rs::too_many_steps_stop_the_process`. Taj kod ova izmena ne dira. Lažni codex je završio sa izlazom 0 pre nego što je zaustavljen, što je trka u vremenu pod opterećenjem. Test je posle toga 5 puta zaredom prošao sam, a drugo pokretanje ci je prošlo. Vredi ga učiniti otpornim."
  - "Snimak `--demo` ekrana je pregledan (lista, čipovi neinstaliranih aplikacija, promenljive, tabela režima, dugmad). Recept sa pravim daemon-om u aplikaciji nije pokretan."
---

# Lista i pokretanje recepata

## Šta je urađeno

**Daemon i IPC**
- Tipovi u `orkestar-proto`:
  - `RecipeEntry`: ključ, ime, opis, ugrađen/moj, poreklo, izvor, aplikacije, neinstalirane aplikacije, režim recepta, promenljive, koraci, greške i upozorenja;
  - `RecipeProblem`, prikaz „red L, kolona C: …“;
  - `RecipeCheck`, `RecipePreview`;
  - `RecipeRunRequest.step_permissions`.
- `recipes.list`: ugrađeni recepti i oni iz `~/.orkestar/recipes/`. Korisnički sa istim imenom zamenjuje ugrađeni. Aplikacije se čitaju iz koraka (`orkestar_recipes::edit::apps_used`), a neinstalirane se proveravaju preko otkrivanja.
- `recipes.validate {source}`: greške i upozorenja sa redom i kolonom.
- `recipes.save {key, source}`:
  - ključ je samo `[A-Za-z0-9_-]`;
  - recept se upisuje u `~/.orkestar/recipes/<key>.toml` samo ako nema grešaka;
  - sa greškama ih vraća i ništa ne piše.
- `recipes.preview`: koraci, instance, aplikacije, agent, režim i njegov izvor, popunjeni prompt/komanda. Isto kao `--dry-run`, ništa se ne pokreće.
- `recipes.run` primenjuje `step_permissions` na kopiju izvora pre pokretanja.

**Ekran „Recepti“** (`crates/ui-egui/src/recipes_screen.rs`):
- Levo je lista. Svaki red ima ime, broj aplikacija, „ugrađen“ ili „moj“, „treba instalirati: …“ u boji upozorenja i „neispravan“ u crvenoj.
- Desno je kartica izabranog recepta:
  - opis i čipovi aplikacija (neinstalirane: „… · treba instalirati“);
  - greške recepta sa redom i kolonom;
  - „Napravi svoju kopiju“ (ugrađen) ili „Uredi“ (moj).
- Promenljive su u mreži. Obavezne su označene sa `*`, a podrazumevana vrednost je hint. Bez obavezne: „Popuni promenljivu „…“.“.
- Dozvole:
  - `PermissionSelect` „Ceo recept“;
  - tabela koraka (Korak, Vrsta, Aplikacije, Posle, Režim) sa `PermissionSelect` u svakom redu;
  - korak bez svog izbora prati ceo recept;
  - sa opasnim korakom se prikazuje crvena napomena, a „Pokreni“ je crveno i prvo pita (isti modal kao u prompt baru, „Ne pitaj ponovo“ menja `confirm_dangerous`).
- Dugmad:
  - „Probaj bez pokretanja“ prikazuje pregled ispod kartice;
  - „Pokreni“ prikazuje „Pokrenut „…“ (id): stanje“, a stanje se osvežava iz push-a.
- Editor:
  - „Novi recept“ otvara šablon, a „Uredi“/„Napravi svoju kopiju“ izvor recepta;
  - ime fajla i monospace `TextEdit` (code_editor);
  - „Proveri“, „Sačuvaj“, „Zatvori“;
  - greške i upozorenja daemon-a se ispisuju monospace, sa redom i kolonom;
  - posle čuvanja lista se osvežava i sačuvani recept je izabran.
- `--demo` ima četiri ugrađena recepta. „RAW do PDF-a“ pokazuje neinstalirane LightCraft i DesignCraft.

**Dokumentacija:** `docs/ARHITEKTURA.md` (IPC metode ekrana, plan faze 4).

## Testovi

- `apps/ork/tests/recipes.rs::the_recipes_screen_methods`, sa pravim daemon-om i lažnim aplikacijama:
  - list, validate (greška sa redom i kolonom), save (odbijen sa greškom, pa sačuvan);
  - preview, run sa `step_permissions`.
- `crates/recipes`: testovi za `apps_used` i `with_step_permissions`.
- `crates/ui-egui/tests/recipes_screen.rs` (egui_kittest, lažni daemon):
  - `list_choose_preview_and_run`:
    - lista i neinstalirane aplikacije;
    - greška bez obavezne promenljive;
    - ceo recept → Samo čitanje (koraci prate);
    - probno pokretanje (parametri i prikaz, ništa pokrenuto);
    - korak `b` → Dangerously skip permissions (samo on), modal, pa `recipes.run` sa `{"a": "read", "b": "dangerous"}`;
    - prikaz pokrenutog.
  - `the_editor_shows_errors_and_saves`:
    - neispravan korisnički recept (red i kolona, nema „Pokreni“);
    - „Uredi“, „Novi recept“;
    - „Proveri“ sa greškom „red 2, kolona 1: …“;
    - „Sačuvaj“: lista se ponovo traži i sačuvani je izabran.

## Kriterijumi

1. **Ispunjeno.** Lista ugrađenih i korisničkih recepata sa opisom i potrebnim aplikacijama, neinstalirane istaknute; forma za promenljive.
2. **Ispunjeno.** `PermissionSelect` za ceo recept i tabela koraka sa režimom po koraku, uključujući Dangerously skip permissions (uz potvrdu).
3. **Ispunjeno.** „Probaj bez pokretanja“ i editor korisničkih recepata (monospace `TextEdit`) sa greškama validacije po redu i koloni.

## Provera

`cargo xtask ci` prolazi (drugo pokretanje; prvo je palo na nestabilnom testu, v. follow_ups).
