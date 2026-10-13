---
schema_version: 1
iteration: 1
intent: initial
summary: "Nedovršeno (dostignut limit pretplate): urađeni su samo tipovi u orkestar-proto: RecipeStepState, RecipeRunSummary, RecipeStepInfo, RecipeRunInfo, RecipeRunRequest i push-evi Push::Recipe / Push::RecipeStep (UI ih zasad ignoriše). Migracija, RecipeRunner, IPC metode i testovi nisu urađeni."
created_at: 2026-10-12T22:00:00Z
criteria_met: []
follow_ups:
  - "Migracija core/src/migrations/004_recipes.sql: recipe_runs (id, name, source, path, vars_json, permission, state, vremena, error) i recipe_steps (run_id, step_id, position, kind, state, apps_json, task_ids_json, output, files_json, error, vremena); repo modul core/src/repo/recipes.rs koji vraća proto tipove."
  - "TaskSpec dobija step_permission: Option<PermissionMode>, a enqueue zove resolve_permission(spec.permission, spec.step_permission, …). Isto važi za transfer::start (internu varijantu sa režimom koraka i batch_id = run id)."
  - "Čisto raspoređivanje u orkestar-recipes (plan.rs): order (topološki), next (spremni koraci i koraci za preskakanje: zavisnost Skipped/Cancelled/Failed sa on_fail=stop daje skipped; Failed sa continue se računa kao gotov), outcome (Failed ako je neki korak pao sa stop, Cancelled ako je otkazan, inače Done)."
  - "Daemon crates/daemon/src/recipes.rs:"
  - "— IPC recipes.run, get, runs, resume, cancel; posao kroz red scheduler-a kao transfer (Runner.jobs)."
  - "— Petlja u thread::scope: koraci se pokreću na nitima; aplikacije zauzete do concurrency.per_app; waiting_approval recepta prema stanju zadataka koraka."
  - "— agent korak preko runner::submit i čekanja zadataka; app korak preko hub.call(\"app_execute\") u app_command zadatku; transfer korak preko transfer::start."
  - "— Šabloni preko orkestar_recipes::template::render; foreach po instaliranim aplikacijama; recover pri startu (prekinuti → failed); resume vraća u pending sve osim gotovih koraka."
  - "Testovi (apps/ork/tests/recipes.rs, fake-agent i fake-craft):"
  - "— dijamant sa FAKE_DELAY_MS: paralelno u različitim aplikacijama, redom u istoj;"
  - "— šabloni (files iz document.export u prompt, preko FAKE_ARGS_OUT);"
  - "— on_fail continue i stop sa preskakanjem zavisnih koraka;"
  - "— resume: codex korak pada preko set_fake_auth(\"codex=none\"), a posle resume-a se ponovo pokreću samo neuspeli i neizvršeni koraci;"
  - "— odobrenje drži recept u waiting_approval;"
  - "— dodati nove metode u spisak metoda u crates/daemon/tests/daemon.rs."
  - "Kriterijum 3 pominje `ork recipe resume`. CLI je posao unita 03; ovde treba IPC recipes.resume sa tom semantikom."
---

# Izvršavanje recepata (DAG) — nedovršeno

Rad je prekinut jer je dostignut limit pretplate.

## Urađeno

- `orkestar-proto`:
  - `RecipeStepState` (pending, running, waiting_approval, done, failed, skipped, cancelled), sa `is_terminal` i `label_sr`;
  - IPC tipovi `RecipeRunSummary`, `RecipeStepInfo`, `RecipeRunInfo`, `RecipeRunRequest`;
  - push-evi `Push::Recipe` i `Push::RecipeStep`.
- `orkestar-ui-egui`: nove push-eve zasad ignoriše (ekran Recepti dolazi kasnije).

Workspace se kompajlira. Ništa od izvršavanja još ne postoji, pa nijedan kriterijum nije ispunjen. Ceo plan za nastavak je u `follow_ups`.
