---
schema_version: 1
iteration: 1
intent: initial
summary: resolve_permission sa izvorom izbora, PermissionArgs (--permissions/--read-only/--dangerously-skip-permissions/--yolo), record_dangerous_run, danger_banner, ork audit i ork permissions
created_at: 2026-10-12T14:34:25Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "record_dangerous_run je funkcija koju runner treba da pozove pri svakom pokretanju zadatka. Pošto ork run i runner još ne postoje (povezivanje je van ovog unit-a), u stvarnom radu se još ništa ne upisuje. Test upisuje zapis kao što će runner, pa proverava ork audit."
  - "PermissionArgs zasad koristi samo nova komanda ork permissions (pokazuje koji režim bi važio i odakle). ork run treba samo da doda #[command(flatten)] PermissionArgs i pozove explicit()."
  - "danger_banner postoji i testiran je, ali se još nigde ne prikazuje: nema komande koja lista aktivne zadatke. Prikazaće ga ork run / ork tasks i desktop aplikacija."
  - "Odluka o kojoj treba znati: bez izbora za zadatak, agent koji radi u više aplikacija dobija najstroži od njihovih važećih režima (read < standard < auto < dangerous), pri čemu aplikacija bez svog podrazumevanog režima ima globalni. Tako dangerous podešen za VectorCraft ne čini agenta dangerous u PhotoCraft-u. Hub u svakoj aplikaciji i dalje primenjuje njen režim. Upisano u docs/ARHITEKTURA.md."
  - "Clap poruke o konfliktu flagova su na engleskom („cannot be used with“), kao i ostale clap greške u ork-u."
---

## Šta je urađeno

### `orkestar-proto`
- `PermissionSource`: `explicit` | `recipe_step` | `app_default` | `global`, sa `label_sr()` („izabrano za zadatak“, „korak recepta“, „podrazumevano za aplikaciju“, „globalno podrazumevano“).
- IPC tipovi: `ResolvedPermission { mode, source, apps: [AppPermission { app, mode, source }] }` i `AuditRecord`.

### `orkestar-core::permissions`
- `resolve_permission(explicit, recipe_step, apps, &config) -> (PermissionMode, PermissionSource)`: zadatak > korak recepta > podrazumevani za aplikaciju > globalni. Za više aplikacija važi najstroži od njihovih važećih režima. `policy::effective_mode` sada koristi istu funkciju.
- `record_dangerous_run(conn, &task)`: za dangerous zadatak upisuje red u `audit` sa akcijom `dangerous_run`, `task_id` i detaljima `{kind, agent, apps, source}`; za ostale vraća `None`. Audit tabela već odbija izmene i brisanje.
- `danger_banner(&tasks)` vraća „⚠ Dangerously skip permissions: agent radi u aplikacijama bez ikakvog pitanja (N zadataka)“, sa tačnim srpskim oblikom (1 zadatak, 2 zadatka, 5 zadataka, 21 zadatak). Broje se samo aktivni dangerous zadaci; ako ih nema, vraća `None`.

### CLI (`ork`)
- `PermissionArgs` (`apps/ork/src/permission_args.rs`, `#[command(flatten)]`): `--permissions <REŽIM>`, `--read-only` i `--dangerously-skip-permissions` (`visible_alias = "yolo"`, u pomoći „[alias: --yolo]“) se međusobno isključuju preko `conflicts_with`. `explicit()` daje izabrani režim. CLI ne traži potvrdu.
- `ork permissions [--app X]… [izbor] [--json]` (daemon metoda `permissions.resolve`) pokazuje režim agenta sa izvorom i režim za svaku aplikaciju. Za dangerous ispisuje crvenu ⚠ liniju; boja se koristi samo u terminalu.
- `ork audit [--dangerous] [--limit N] [--json]` (daemon metoda `audit.list`, podrazumevano 50 zapisa) ispisuje tabelu: vreme (UTC), radnja, zadatak i šta se desilo. Za `dangerous_run` to je agent, aplikacije i izvor izbora, za instalaciju aplikacija i verzije od → do sa rezultatom. Dangerous redovi su crveni u terminalu. Za prazan audit ispisuje „Audit je prazan.“ / „Nema pokretanja u režimu Dangerously skip permissions.“.
- `ork config set default_permission dangerous` i `ork config set apps.vectorcraft.default_permission dangerous` već su radili, a sada su pokriveni i testom kroz `ork permissions`.

## Testovi
- core: prioritet na sva četiri nivoa, dangerous na svakom nivou, više aplikacija (najstroži; aplikacija bez svog režima ima globalni; nerešeno daje globalni), audit zapis (dva pokretanja daju dva reda, tačni detalji), banner (broj aktivnih, nestaje kad se završe), srpski oblici broja.
- `permission_args` (clap `try_parse_from`): svi načini izbora, `--yolo` je isto što i `--permissions dangerous`, četiri kontradiktorne kombinacije daju grešku, pogrešna vrednost daje srpsku poruku sa dozvoljenim vrednostima.
- `apps/ork/tests/permissions.rs` (sandbox, pravi `ork` i daemon): config set globalno i po aplikaciji, prioriteti kroz `ork permissions --json`, `--yolo`/`--dangerously-skip-permissions`/`--permissions dangerous`, konflikti daju exit 2, pomoć prikazuje alias, `ork audit` i `--dangerous`, `--json` i `--limit` posle zapisa koji pravi `record_dangerous_run`.
- Daemon test sa spiskom metoda dopunjen sa `audit.list` i `permissions.resolve`.
- `cargo xtask ci` prolazi ceo.
