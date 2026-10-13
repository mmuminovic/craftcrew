//! `ork recipe` end to end: the daemon runs recipes with fake agents in fake apps.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use orkestar_ipc::Client;
use orkestar_proto::ipc::{RecipeRunInfo, RecipeRunSummary, RecipeStepInfo, TaskInfo};
use orkestar_proto::{CraftApp, PermissionMode, RecipeStepState, TaskState};
use orkestar_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// The sandbox with VectorCraft, PhotoCraft and LightCraft installed, the daemon started with
/// `env` (for the fake agents), and a client.
fn setup(env: &[(&str, String)]) -> (Sandbox, Client) {
    let (s, dir, _) = sandbox_with_apps();
    for app in [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::LightCraft] {
        make_fake_app_bundle(&dir, app, "0.9.0").unwrap();
    }
    s.ork(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    (s, c)
}

/// `name.toml` in `~/.orkestar/recipes`.
fn user_recipe(s: &Sandbox, name: &str, text: &str) {
    let dir = s.home().join("recipes");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{name}.toml")), text).unwrap();
}

fn get(c: &Client, id: &str) -> RecipeRunInfo {
    c.call("recipes.get", &json!({"id": id})).unwrap()
}

fn step<'a>(info: &'a RecipeRunInfo, id: &str) -> &'a RecipeStepInfo {
    info.steps.iter().find(|s| s.id == id).unwrap()
}

fn wait_run(c: &Client, id: &str, done: impl Fn(&RecipeRunInfo) -> bool, secs: u64) -> RecipeRunInfo {
    let started = Instant::now();
    loop {
        let info = get(c, id);
        if done(&info) {
            return info;
        }
        assert!(started.elapsed() < Duration::from_secs(secs), "{id}: {:?}", info);
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The newest run.
fn last_run(c: &Client) -> RecipeRunSummary {
    let runs: Vec<RecipeRunSummary> = c.call("recipes.runs", &json!({"limit": 1})).unwrap();
    runs.into_iter().next().unwrap()
}

fn agent_step(id: &str, app: &str, needs: &[&str], prompt: &str) -> String {
    let needs: Vec<String> = needs.iter().map(|n| format!("\"{n}\"")).collect();
    format!("[[steps]]\nid = \"{id}\"\nkind = \"agent\"\napps = [\"{app}\"]\nneeds = [{}]\nprompt = \"{prompt}\"\n\n", needs.join(", "))
}

/// The prompts the fake agents got (their stdin).
fn prompts(s: &Sandbox) -> Vec<String> {
    let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default();
    log.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()["stdin"].as_str().unwrap_or_default().to_owned()).collect()
}

#[test]
fn list_show_and_dry_run() {
    let (s, c) = setup(&[]);
    let recipe = format!(
        "name = \"Poster\"\ndescription = \"Logo i fotografija.\"\npermission = \"standard\"\n\n[vars.naslov]\ndefault = \"Sarajevo Jazz\"\n[vars.foto]\n\n{}{}[[steps]]\nid = \"film\"\nkind = \"app\"\napp = \"filmcraft\"\ncommand = \"file.new\"\n\n[[steps]]\nid = \"svuda\"\nkind = \"app\"\nforeach = [\"vectorcraft\", \"photocraft\", \"filmcraft\"]\ncommand = \"ui.screenshot\"\nparams = {{ path = \"/tmp/{{{{app}}}}.png\" }}\npermission = \"dangerous\"\n",
        agent_step("logo", "vectorcraft", &[], "Nacrtaj logo „{{vars.naslov}}“."),
        agent_step("foto", "photocraft", &["logo"], "Postavi {{steps.logo.files}} na {{vars.foto}}. Logo je rekao: {{steps.logo.output}}"),
    );
    user_recipe(&s, "poster", &recipe);
    user_recipe(&s, "pokvaren", "name = \"Pokvaren\"\n[[steps]]\nid = \"a\"\nkind = \"agent\"\nneeds = [\"nema\"]\n");

    let list = s.ok(&["recipe", "list"]);
    assert!(list.contains("poster") && list.contains("Poster") && list.contains("Logo i fotografija."), "{list}");
    assert!(list.contains("pokvaren") && list.contains("neispravan"), "{list}");
    let json: Value = serde_json::from_str(&s.ok(&["recipe", "list", "--json"])).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 2 + orkestar_recipes::catalog::BUILTIN.len(), "the two and the built-in ones");

    let show = s.ok(&["recipe", "show", "poster"]);
    assert!(show.contains("naslov: podrazumevano „Sarajevo Jazz“") && show.contains("foto: obavezna"), "{show}");
    assert!(show.contains("2. foto · agent · photocraft") && show.contains("zavisi od: logo"), "{show}");
    let bad = s.ork(&["recipe", "show", "pokvaren"]);
    assert!(String::from_utf8_lossy(&bad.stderr).contains("zavisi od nepostojećeg koraka `nema`"), "{bad:?}");

    // A variable without a value.
    let out = s.ork(&["recipe", "run", "poster", "--dry-run"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("Promenljiva `foto` nije zadata: `--var foto=…`"), "{out:?}");

    // The dry run: steps, apps, prompts with the templates filled in, modes; nothing runs.
    let dry = s.ok(&["recipe", "run", "poster", "--var", "foto=koncert.jpg", "--dry-run"]);
    assert!(dry.contains("probno pokretanje, ništa se ne pokreće"), "{dry}");
    assert!(dry.contains("1. logo · agent") && dry.contains("aplikacije: VectorCraft"), "{dry}");
    assert!(dry.contains("Nacrtaj logo „Sarajevo Jazz“."), "{dry}");
    assert!(dry.contains("Postavi ‹fajlovi koraka logo› na koncert.jpg. Logo je rekao: ‹izlaz koraka logo›"), "{dry}");
    assert!(dry.contains("režim: Standardno (korak recepta)"), "{dry}");
    assert!(dry.contains("agent: claude (jedan agent za sve)"), "{dry}");
    assert!(dry.contains("preskače se: Korak `film`: FilmCraft nije instaliran"), "{dry}");
    // `foreach`: once per installed app, its own mode.
    assert!(dry.contains("[vectorcraft] aplikacije: VectorCraft") && dry.contains("[photocraft] aplikacije: PhotoCraft"), "{dry}");
    assert!(!dry.contains("[filmcraft]"), "{dry}");
    assert!(dry.contains("komanda: ui.screenshot {\"path\":\"/tmp/photocraft.png\"}"), "{dry}");
    assert!(dry.contains("režim: Dangerously skip permissions (korak recepta)"), "{dry}");
    // A mode chosen for the run replaces every step's.
    let dry = s.ok(&["recipe", "run", "poster", "--var", "foto=x", "--dry-run", "--read-only"]);
    assert!(dry.contains("režim za sve korake: Samo čitanje"), "{dry}");
    assert_eq!(dry.matches("režim: Samo čitanje (izabrano za zadatak)").count(), 4, "{dry}");
    assert!(!dry.contains("Dangerously"), "{dry}");
    // Nothing ran.
    let runs: Vec<RecipeRunSummary> = c.call("recipes.runs", &json!({})).unwrap();
    assert!(runs.is_empty() && s.agent_calls().is_empty());
    assert!(s.ok(&["recipe", "runs"]).contains("Nijedan recept još nije pokrenut"));
    // A file by its path; an unknown name.
    let file = s.home().join("recipes/poster.toml");
    assert!(s.ok(&["recipe", "show", file.to_str().unwrap()]).contains("Poster"));
    let out = s.ork(&["recipe", "show", "nema"]);
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("nema recepta „nema“ (postoje: ")
            && String::from_utf8_lossy(&out.stderr).contains("pokvaren, poster"),
        "{out:?}"
    );
}

/// The intervals of `a` and `b` overlap.
fn overlap(a: &RecipeStepInfo, b: &RecipeStepInfo) -> bool {
    a.started_at.unwrap() < b.finished_at.unwrap() && b.started_at.unwrap() < a.finished_at.unwrap()
}

#[test]
fn a_diamond_in_order_parallel_where_the_apps_differ() {
    let (s, c) = setup(&[("FAKE_DELAY_MS", "120".into())]);
    let diamond = |b_app: &str, c_app: &str| {
        format!(
            "name = \"Dijamant\"\n\n{}{}{}{}",
            agent_step("d", "vectorcraft", &["b", "c"], "kraj"),
            agent_step("a", "vectorcraft", &[], "početak"),
            agent_step("b", b_app, &["a"], "levo"),
            agent_step("c", c_app, &["a"], "desno"),
        )
    };
    user_recipe(&s, "dijamant", &diamond("photocraft", "lightcraft"));
    let out = s.ok(&["recipe", "run", "dijamant"]);
    assert!(out.contains("[a] počinje (VectorCraft)") && out.contains("[d] gotovo") && out.contains("je gotov"), "{out}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Done);
    assert_eq!(info.steps.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["a", "b", "c", "d"], "in the order they can run");
    let (a, b, cc, d) = (step(&info, "a"), step(&info, "b"), step(&info, "c"), step(&info, "d"));
    assert!(a.finished_at <= b.started_at && a.finished_at <= cc.started_at);
    assert!(overlap(b, cc), "PhotoCraft and LightCraft at once: {b:?} {cc:?}");
    assert!(d.started_at >= b.finished_at && d.started_at >= cc.finished_at);
    assert!(info.steps.iter().all(|s| s.state == RecipeStepState::Done && s.tasks.len() == 1 && s.output.as_deref() == Some("OK")));
    // Its tasks are in the run's batch.
    let task: TaskInfo = c.call("tasks.get", &json!({"id": a.tasks[0]})).unwrap();
    assert_eq!(task.batch_id.as_deref(), Some(info.summary.id.as_str()));
    // The same app: one after the other.
    user_recipe(&s, "dijamant", &diamond("photocraft", "photocraft"));
    s.ok(&["recipe", "run", "dijamant"]);
    let info = get(&c, &last_run(&c).id);
    assert!(!overlap(step(&info, "b"), step(&info, "c")), "PhotoCraft is shared: {:?}", info.steps);
    let runs = s.ok(&["recipe", "runs"]);
    assert_eq!(runs.matches("Dijamant").count(), 2, "{runs}");
}

#[test]
fn outputs_failures_and_resume() {
    let (s, _) = setup(&[]);
    // FAKE_ARGS_OUT needs the sandbox's path: the daemon is started again with it.
    s.ork(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).output().unwrap();
    assert!(out.status.success());
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let logo = s.workspace().join("razmena/logo.svg");
    std::fs::create_dir_all(logo.parent().unwrap()).unwrap();
    let recipe = format!(
        "name = \"Prosleđivanje\"\n[vars.ime]\n\n\
         [[steps]]\nid = \"izvoz\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"document.export\"\nparams = {{ path = \"{}\", format = \"svg\" }}\n\n\
         {}\
         [[steps]]\nid = \"lomi\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"nema.komanda\"\non_fail = \"continue\"\n\n\
         {}\
         [[steps]]\nid = \"codex\"\nkind = \"agent\"\nagent = \"codex\"\napps = [\"photocraft\"]\nprompt = \"Codex radi.\"\n\n\
         {}{}",
        logo.display(),
        agent_step("opis", "photocraft", &["izvoz"], "Fajlovi: {{steps.izvoz.files}} Ime: {{vars.ime}}"),
        agent_step("posle", "vectorcraft", &["lomi"], "Posle: [{{steps.lomi.output}}]"),
        agent_step("zatim", "vectorcraft", &["codex"], "Zatim."),
        agent_step("na-kraju", "lightcraft", &["zatim"], "Na kraju."),
    );
    user_recipe(&s, "prosledjivanje", &recipe);
    // Codex is not signed in: its step fails.
    s.set_fake_auth("codex=none");
    let out = s.ork(&["recipe", "run", "prosledjivanje", "--var", "ime=Logo"]);
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("[zatim] preskočen: Preskočen: korak `codex` nije uspeo"), "{stdout}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("ork recipe resume"), "{out:?}");
    let run = last_run(&c);
    let first = get(&c, &run.id);
    assert_eq!(first.summary.state, TaskState::Failed);
    let states: Vec<(&str, RecipeStepState)> = first.steps.iter().map(|s| (s.id.as_str(), s.state)).collect();
    use RecipeStepState::{Done, Failed, Skipped};
    for (id, state) in
        [("izvoz", Done), ("opis", Done), ("lomi", Failed), ("posle", Done), ("codex", Failed), ("zatim", Skipped), ("na-kraju", Skipped)]
    {
        assert!(states.contains(&(id, state)), "{id}: {states:?}");
    }
    // Files and outputs went on through the templates; a failure that continues passes on nothing.
    assert_eq!(step(&first, "izvoz").files, [logo.display().to_string()]);
    let got = prompts(&s);
    assert!(got.iter().any(|p| p.contains(&format!("Fajlovi: {} Ime: Logo", logo.display()))), "{got:?}");
    assert!(got.iter().any(|p| p.contains("Posle: []")), "{got:?}");
    assert!(step(&first, "lomi").error.as_deref().unwrap().contains("nema.komanda"));

    // Signed in again: resume runs only what did not end done.
    s.set_fake_auth("subscription");
    let before = s.agent_calls().len();
    s.ok(&["recipe", "resume", &run.id]);
    let again = get(&c, &run.id);
    assert_eq!(again.summary.state, TaskState::Done, "{:?}", again.steps);
    for id in ["izvoz", "opis", "posle"] {
        assert_eq!(step(&again, id).tasks, step(&first, id).tasks, "{id} kept its task");
    }
    for id in ["codex", "zatim", "na-kraju", "lomi"] {
        assert!(!step(&again, id).tasks.is_empty() && step(&again, id).tasks != step(&first, id).tasks, "{id} ran again");
    }
    assert_eq!(step(&again, "lomi").state, Failed, "still failing, but it continues");
    // Three agent steps ran again: codex, zatim, na-kraju (and nothing else).
    let agents_after: Vec<Value> = s
        .agent_calls()
        .into_iter()
        .skip(before)
        .filter(|a| a["args"].as_array().is_some_and(|a| a.iter().any(|x| x == "-p" || x == "exec")))
        .collect();
    assert_eq!(agents_after.len(), 3, "{agents_after:?}");
    // A finished run is not resumed.
    let out = s.ork(&["recipe", "resume", &run.id]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("uspešno završen"), "{out:?}");
}

#[test]
fn an_approval_holds_the_run_and_a_missing_app_is_skipped() {
    let (s, c) = setup(&[]);
    s.ok(&["config", "set", "approval_timeout_s", "60"]);
    let recipe = "name = \"Zatvaranje\"\n\n\
        [[steps]]\nid = \"zatvori\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"file.close\"\n\n\
        [[steps]]\nid = \"film\"\nkind = \"app\"\napp = \"filmcraft\"\ncommand = \"file.new\"\n\n\
        [[steps]]\nid = \"posle-filma\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"file.new\"\nneeds = [\"film\"]\n";
    user_recipe(&s, "zatvaranje", recipe);
    let out = s.ok(&["recipe", "run", "zatvaranje", "--detach"]);
    assert!(out.contains("pokrenut"), "{out}");
    let id = last_run(&c).id;
    // Closing is risky in the standard mode: the whole run waits.
    let waiting = wait_run(&c, &id, |i| i.summary.state == TaskState::WaitingApproval, 20);
    assert_eq!(step(&waiting, "zatvori").state, RecipeStepState::WaitingApproval);
    let approvals: Vec<Value> = c.call("approvals.list", &json!({})).unwrap();
    let approval = approvals.iter().find(|a| a["action"] == "file.close").unwrap();
    c.call::<_, Value>("approvals.decide", &json!({"id": approval["id"], "decision": "approved"})).unwrap();
    let done = wait_run(&c, &id, |i| i.summary.state.is_terminal(), 20);
    assert_eq!(done.summary.state, TaskState::Done, "{:?}", done.steps);
    assert_eq!(step(&done, "zatvori").state, RecipeStepState::Done);
    // FilmCraft is not installed: skipped, with why; and the step after it too.
    assert_eq!(step(&done, "film").state, RecipeStepState::Skipped);
    assert!(step(&done, "film").error.as_deref().unwrap().contains("FilmCraft nije instaliran"));
    assert_eq!(step(&done, "posle-filma").state, RecipeStepState::Skipped);
    // The mode of a run replaces the steps': dangerous asks nothing.
    s.ok(&["recipe", "run", "zatvaranje", "--dangerously-skip-permissions"]);
    let yolo = get(&c, &last_run(&c).id);
    assert_eq!((yolo.summary.state, yolo.summary.permission), (TaskState::Done, Some(PermissionMode::Dangerous)));
    let task: TaskInfo = c.call("tasks.get", &json!({"id": step(&yolo, "zatvori").tasks[0]})).unwrap();
    assert_eq!((task.summary.permission, task.permission_source.as_deref()), (PermissionMode::Dangerous, Some("explicit")));
}

#[test]
fn the_same_prompt_everywhere() {
    let (s, _) = setup(&[]);
    // Each agent takes a screenshot of its own app; their prompts are kept.
    s.ork(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s
        .command(&["daemon"])
        .env("FAKE_ARGS_OUT", &args)
        .env("FAKE_DELAY_MS", "150")
        .env("FAKE_MCP_CALLS", r#"[{"tool": "app_screenshot", "arguments": {"app": "$APP"}}]"#)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));

    let list = s.ok(&["recipe", "list"]);
    assert!(list.contains("isti-prompt-svuda") && list.contains("Isti prompt svuda") && list.contains("ugrađen"), "{list}");
    let out = s.ork(&["recipe", "run", "isti-prompt-svuda", "--dry-run"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("Promenljiva `prompt`"), "{out:?}");

    // The dry run: one agent per installed app, the prompt, the summary; FilmCraft and the
    // others not installed are not there.
    let dry = s.ok(&["recipe", "run", "isti-prompt-svuda", "--var", "prompt=Izvezi PDF u razmenu.", "--dry-run"]);
    for app in ["vectorcraft", "photocraft", "lightcraft"] {
        assert!(dry.contains(&format!("[{app}] aplikacije:")), "{app}: {dry}");
        assert!(dry.contains(&format!("Radiš u aplikaciji {app}.")), "{app}: {dry}");
    }
    assert!(!dry.contains("[filmcraft]") && !dry.contains("[designcraft]"), "{dry}");
    assert_eq!(dry.matches("agent: claude (agent po aplikaciji)").count(), 3, "{dry}");
    assert_eq!(dry.matches("\n     Izvezi PDF u razmenu.\n").count(), 3, "the prompt of each: {dry}");
    assert!(dry.contains("2. rezime · rezime (posle: svuda)") && dry.contains("rezime.md"), "{dry}");
    assert!(c.call::<_, Vec<RecipeRunSummary>>("recipes.runs", &json!({})).unwrap().is_empty(), "nothing ran");

    // The run.
    let out = s.ok(&["recipe", "run", "isti-prompt-svuda", "--var", "prompt=Izvezi PDF u razmenu."]);
    assert!(out.contains("[svuda] gotovo") && out.contains("[rezime] gotovo"), "{out}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Done, "{:?}", info.steps);
    let svuda = step(&info, "svuda");
    assert_eq!(svuda.apps, [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::LightCraft]);
    assert_eq!(svuda.tasks.len(), 3, "an agent per app");
    let tasks: Vec<TaskInfo> = svuda.tasks.iter().map(|t| c.call("tasks.get", &json!({"id": t})).unwrap()).collect();
    assert!(tasks.iter().all(|t| t.summary.apps.len() == 1 && t.summary.state == TaskState::Done));
    // At once (two Claude agents at a time, `concurrency.claude`).
    let at = |t: &TaskInfo| (t.summary.started_at.unwrap(), t.summary.finished_at.unwrap());
    let overlapping = tasks.iter().enumerate().any(|(i, a)| {
        tasks.iter().skip(i + 1).any(|b| {
            let ((a0, a1), (b0, b1)) = (at(a), at(b));
            a0 < b1 && b0 < a1
        })
    });
    assert!(overlapping, "{:?}", tasks.iter().map(at).collect::<Vec<_>>());
    // Each was told its app.
    let got = prompts(&s);
    for app in ["vectorcraft", "photocraft", "lightcraft"] {
        assert!(got.iter().any(|p| p.contains("Izvezi PDF u razmenu.") && p.contains(&format!("Radiš u aplikaciji {app}."))), "{app}");
    }

    // The summary: in the folder of the run's first task, a row per app with its screenshot.
    let rezime = step(&info, "rezime");
    let first = tasks.iter().min_by_key(|t| t.summary.created_at).unwrap();
    let path = std::path::Path::new(&first.workdir).join("rezime.md");
    assert_eq!(rezime.files, [path.display().to_string()]);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("# Rezime: Isti prompt svuda"), "{text}");
    assert!(text.contains("| Aplikacija | Stanje | Snimaka | Poslednji snimak | Završni tekst |"), "{text}");
    for t in &tasks {
        let app = t.summary.apps[0];
        let shot = std::path::Path::new(&t.workdir).join(format!("snimci/01-{app}.png"));
        assert!(shot.is_file(), "{}", shot.display());
        let final_text = t.final_text.clone().unwrap_or_default();
        let row = format!(
            "| {} | gotovo | 1 | `{}` | {} |",
            app.display_name(),
            shot.display(),
            final_text.split_whitespace().collect::<Vec<_>>().join(" ")
        );
        assert!(text.contains(&row), "{row}\n{text}");
    }
    assert_eq!(rezime.output.as_deref(), Some(text.as_str()));
}

/// `(method or command, params)` of what the fake apps were asked to do (not the reads).
fn done_in_apps(s: &Sandbox) -> Vec<(String, Value)> {
    s.app_requests()
        .iter()
        .filter_map(|r| {
            let req = &r["request"];
            match req["method"].as_str()? {
                "engine.execute" => Some((req["params"]["command"].as_str()?.to_owned(), req["params"]["params"].clone())),
                m @ ("app.open" | "app.save" | "app.export") => Some((m.to_owned(), req["params"].clone())),
                _ => None,
            }
        })
        .collect()
}

#[test]
fn raw_to_pdf_through_three_apps() {
    let (s, dir, _) = sandbox_with_apps();
    for app in [CraftApp::LightCraft, CraftApp::PhotoCraft, CraftApp::DesignCraft] {
        make_fake_app_bundle(&dir, app, "0.9.0").unwrap();
    }
    s.ork(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).env("FAKE_DELAY_MS", "100").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let raw = s.tmp.path().join("koncert.cr3");
    std::fs::write(&raw, "raw").unwrap();
    let pdf = s.workspace().join("razmena/koncert.pdf");
    let (raw_var, pdf_var) = (format!("raw={}", raw.display()), format!("out={}", pdf.display()));

    // The dry run: three agents, each in one app; transfers and document commands without AI.
    let dry = s.ok(&["recipe", "run", "raw-do-pdf", "--var", &raw_var, "--var", &pdf_var, "--dry-run"]);
    assert!(dry.contains("1. razvij · agent") && dry.contains("aplikacije: LightCraft"), "{dry}");
    assert!(dry.contains(&format!("Uvezi RAW fotografiju {}", raw.display())), "{dry}");
    assert!(dry.contains("prenos: LightCraft → PhotoCraft, jpg, otvori kao novi dokument"), "{dry}");
    assert!(dry.contains("prenos: PhotoCraft → DesignCraft, png, postavi u aktivni dokument"), "{dry}");
    assert!(dry.contains("komanda: file.new {\"preset\":\"A4\",\"title\":\"Koncert\"}"), "{dry}");
    assert!(dry.contains(&format!("komanda: file.exportPdf {{\"path\":\"{}\"}}", pdf.display())), "{dry}");
    assert!(dry.contains("‹fajlovi koraka u-photocraft›") && dry.contains("naslov „Koncert“"), "{dry}");
    assert_eq!(dry.matches("(agent po aplikaciji)").count(), 3, "{dry}");
    assert!(!dry.contains("preskače se"), "{dry}");

    // The run.
    let out = s.ok(&["recipe", "run", "raw-do-pdf", "--var", &raw_var, "--var", &pdf_var]);
    assert!(out.contains("[pdf] gotovo") && out.contains("je gotov"), "{out}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Done, "{:?}", info.steps);
    assert_eq!(
        info.steps.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["razvij", "u-photocraft", "retus", "nov-dokument", "u-designcraft", "prelom", "pdf"]
    );
    // The new document does not wait for the photo: another app.
    assert!(step(&info, "nov-dokument").started_at < step(&info, "razvij").finished_at, "{:?}", info.steps);
    // Kinds of tasks: agents for the creative steps, transfers and commands without AI.
    let kind = |id: &str| -> Vec<(String, Vec<CraftApp>)> {
        step(&info, id)
            .tasks
            .iter()
            .map(|t| {
                let t: TaskInfo = c.call("tasks.get", &json!({"id": t})).unwrap();
                (t.summary.kind.to_string(), t.summary.apps)
            })
            .collect()
    };
    assert_eq!(kind("razvij"), [("agent".to_owned(), vec![CraftApp::LightCraft])]);
    assert_eq!(kind("retus"), [("agent".to_owned(), vec![CraftApp::PhotoCraft])]);
    assert_eq!(kind("prelom"), [("agent".to_owned(), vec![CraftApp::DesignCraft])]);
    assert_eq!(kind("u-photocraft"), [("transfer".to_owned(), vec![CraftApp::LightCraft, CraftApp::PhotoCraft])]);
    assert_eq!(kind("u-designcraft"), [("transfer".to_owned(), vec![CraftApp::PhotoCraft, CraftApp::DesignCraft])]);
    assert_eq!(kind("pdf"), [("app_command".to_owned(), vec![CraftApp::DesignCraft])]);

    // What the apps did, in order: LightCraft exports the JPG, PhotoCraft opens it and saves the
    // PNG, DesignCraft makes the document, places the PNG, writes the PDF.
    let jpg = step(&info, "u-photocraft").files.first().cloned().unwrap();
    let png = step(&info, "u-designcraft").files.first().cloned().unwrap();
    assert!(jpg.ends_with(".jpg") && png.ends_with(".png"), "{jpg} {png}");
    let done: Vec<(String, Value)> = done_in_apps(&s).into_iter().filter(|(what, _)| what != "ui.screenshot").collect();
    let path = |p: &Value| p["path"].as_str().map(str::to_owned).or_else(|| p["paths"][0].as_str().map(str::to_owned));
    let seen: Vec<(String, Option<String>)> = done.iter().map(|(w, p)| (w.clone(), path(p))).collect();
    let expected = [
        ("app.export", Some(jpg.clone())),
        ("app.open", Some(jpg.clone())),
        ("app.save", Some(png.clone())),
        ("file.place", Some(png.clone())),
        ("file.exportPdf", Some(pdf.display().to_string())),
    ];
    let mut at = 0;
    for (what, file) in expected {
        let found = seen.iter().skip(at).position(|(w, p)| w == what && *p == file);
        let Some(i) = found else { panic!("{what} {file:?} after {at}: {seen:?}") };
        at += i + 1;
    }
    let new_doc = done.iter().find(|(w, _)| w == "file.new").unwrap();
    assert_eq!(new_doc.1, json!({"preset": "A4", "title": "Koncert"}));
    assert_eq!(done.iter().find(|(w, _)| w == "app.export").unwrap().1["format"], "jpeg");
    assert!(pdf.is_file(), "the PDF");
    // The agents were told what came before.
    let got = prompts(&s);
    assert!(got.iter().any(|p| p.contains(&format!("otvorena razvijena fotografija ({jpg})"))), "{got:?}");
    assert!(got.iter().any(|p| p.contains(&format!("postavljena fotografija ({png})")) && p.contains("naslov „Koncert“")), "{got:?}");
}

#[test]
fn raw_to_pdf_without_lightcraft_and_designcraft() {
    // As on a Mac with only VectorCraft and PhotoCraft: a clear message for each step that cannot
    // run, and nothing done in the apps.
    let (s, dir, _) = sandbox_with_apps();
    for app in [CraftApp::VectorCraft, CraftApp::PhotoCraft] {
        make_fake_app_bundle(&dir, app, "0.9.0").unwrap();
    }
    let vars = ["--var", "raw=/r/a.cr3", "--var", "out=/r/a.pdf"];
    let dry = s.ok(&[&["recipe", "run", "raw-do-pdf"][..], &vars, &["--dry-run"]].concat());
    assert!(dry.contains("preskače se: Korak `razvij`: LightCraft nije instaliran, pa se korak preskače"), "{dry}");
    assert!(dry.contains("preskače se: Korak `nov-dokument`: DesignCraft nije instaliran"), "{dry}");
    assert!(dry.contains("upozorenje: red 60, kolona 7: Korak `nov-dokument`: DesignCraft nije instaliran"), "{dry}");
    let out = s.ok(&[&["recipe", "run", "raw-do-pdf"][..], &vars].concat());
    assert!(out.contains("[razvij] preskočen: Korak `razvij`: LightCraft nije instaliran"), "{out}");
    assert!(out.contains("[retus] preskočen: Preskočen: korak `u-photocraft` je preskočen"), "{out}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let info = get(&c, &last_run(&c).id);
    assert!(info.steps.iter().all(|s| s.state == RecipeStepState::Skipped && s.tasks.is_empty()), "{:?}", info.steps);
    assert!(s.agent_calls().is_empty() && done_in_apps(&s).is_empty(), "nothing ran");
}

/// VectorCraft and PhotoCraft installed, the daemon started with `env`.
fn vc_and_pc(env: &[(&str, &str)]) -> (Sandbox, Client) {
    let (s, dir, _) = sandbox_with_apps();
    for app in [CraftApp::VectorCraft, CraftApp::PhotoCraft] {
        make_fake_app_bundle(&dir, app, "0.9.0").unwrap();
    }
    s.ork(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().copied()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    (s, c)
}

#[test]
fn a_logo_in_every_format_without_ai() {
    let (s, c) = vc_and_pc(&[]);
    let logo = s.workspace().join("razmena/logo");
    let ws = s.workspace().display().to_string();

    let dry = s.ok(&["recipe", "run", "logo-svuda", "--var", "ime=jazz", "--dry-run"]);
    assert!(dry.contains(&format!("komanda: document.export {{\"format\":\"svg\",\"path\":\"{ws}/razmena/logo/jazz.svg\"}}")), "{dry}");
    assert!(dry.contains("[2] aplikacije: VectorCraft"), "{dry}");
    assert!(dry.contains(&format!("{{\"format\":\"png\",\"path\":\"{ws}/razmena/logo/jazz@2x.png\",\"scale\":2}}")), "{dry}");
    assert!(dry.contains("prenos: VectorCraft → PhotoCraft, png, otvori kao novi dokument"), "{dry}");
    assert!(!dry.contains("agent:"), "no agent: {dry}");

    let out = s.ok(&["recipe", "run", "logo-svuda", "--var", "ime=jazz", "--var", "velicine=1, 2, 3"]);
    assert!(out.contains("[pregled] gotovo") && out.contains("je gotov"), "{out}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Done, "{:?}", info.steps);
    // The files, in razmena/logo/.
    let mut files: Vec<String> = std::fs::read_dir(&logo).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    files.sort();
    assert_eq!(files, ["jazz.pdf", "jazz.svg", "jazz@1x.png", "jazz@2x.png", "jazz@3x.png"]);
    assert_eq!(step(&info, "png").tasks.len(), 3, "one export per size");
    // What VectorCraft was asked: the formats, the sizes as numbers.
    let exports: Vec<Value> = done_in_apps(&s).into_iter().filter(|(w, _)| w == "document.export").map(|(_, p)| p).collect();
    let pngs: Vec<(String, Value)> =
        exports.iter().filter(|p| p["format"] == "png").map(|p| (p["path"].as_str().unwrap().to_owned(), p["scale"].clone())).collect();
    assert!(pngs.contains(&(logo.join("jazz@2x.png").display().to_string(), json!(2))), "{pngs:?}");
    assert!(exports.iter().any(|p| p["format"] == "svg") && exports.iter().any(|p| p["format"] == "pdf"));
    // The preview: a PNG opened as a new PhotoCraft document.
    let preview = step(&info, "pregled").files.first().cloned().unwrap();
    assert!(preview.ends_with(".png"), "{preview}");
    assert!(done_in_apps(&s).iter().any(|(w, p)| w == "app.open" && p["path"] == preview.as_str()), "{:?}", done_in_apps(&s));
    // No agent, no subscription.
    assert!(s.agent_calls().iter().all(|a| !a["args"].as_array().unwrap().iter().any(|x| x == "-p" || x == "exec")));
}

#[test]
fn a_logo_with_nothing_open_stops_with_a_message() {
    let (s, c) = vc_and_pc(&[("FAKE_NO_DOCUMENT", "1")]);
    let out = s.ork(&["recipe", "run", "logo-svuda"]);
    assert!(!out.status.success());
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("[svg] neuspeh: Otvori logo u VectorCraft-u pa pokreni ponovo (") && stdout.contains("no document open)"), "{stdout}");
    assert!(stderr.contains("Otvori logo u VectorCraft-u pa pokreni ponovo"), "{stderr}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Failed);
    for id in ["pdf", "png", "pregled"] {
        assert_eq!(step(&info, id).state, RecipeStepState::Skipped, "{id}");
    }
    // Nothing chosen by itself, nothing opened.
    assert!(!done_in_apps(&s).iter().any(|(w, _)| w == "app.open" || w == "document.open"));
    assert!(!s.workspace().join("razmena/logo/logo.pdf").exists());
}

#[test]
fn the_recipes_screen_methods() {
    use orkestar_proto::ipc::{RecipeCheck, RecipeEntry, RecipePreview};
    let (s, c) = setup(&[]);
    let list: Vec<RecipeEntry> = c.call("recipes.list", &json!(null)).unwrap();
    let raw = list.iter().find(|e| e.key == "raw-do-pdf").unwrap();
    assert!(raw.builtin && raw.origin == "ugrađen" && raw.errors.is_empty());
    assert_eq!(raw.apps, [CraftApp::PhotoCraft, CraftApp::LightCraft, CraftApp::DesignCraft]);
    assert_eq!(raw.missing, [CraftApp::DesignCraft], "only DesignCraft is not installed here");
    assert_eq!(
        raw.vars.iter().map(|v| (v.name.as_str(), v.default.is_some())).collect::<Vec<_>>(),
        [("naslov", true), ("out", false), ("raw", false)]
    );
    assert_eq!(raw.steps.first().map(|s| (s.id.as_str(), s.kind.as_str())), Some(("razvij", "agent")));

    // Validate: errors with line and column; nothing is written.
    let bad = "name = \"Moj\"\n[[steps]]\nid = \"a\"\nkind = \"agent\"\napps = [\"vectorcraft\"]\nprompt = \"x\"\nneeds = [\"nema\"]\n";
    let check: RecipeCheck = c.call("recipes.validate", &json!({"source": bad})).unwrap();
    assert_eq!(
        check.errors.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["red 7, kolona 10: Korak `a` zavisi od nepostojećeg koraka `nema`"]
    );
    let saved: RecipeCheck = c.call("recipes.save", &json!({"key": "moj", "source": bad})).unwrap();
    assert!(saved.saved.is_none() && !saved.errors.is_empty());
    assert!(!s.home().join("recipes/moj.toml").exists());
    assert!(c.call::<_, RecipeCheck>("recipes.save", &json!({"key": "../x", "source": bad})).unwrap_err().to_string().contains("ime fajla"));
    // A good one is saved and listed as the user's.
    let good = bad.replace("needs = [\"nema\"]\n", "");
    let saved: RecipeCheck = c.call("recipes.save", &json!({"key": "moj", "source": good})).unwrap();
    assert_eq!(saved.saved.as_deref(), Some(s.home().join("recipes/moj.toml").to_str().unwrap()));
    let list: Vec<RecipeEntry> = c.call("recipes.list", &json!(null)).unwrap();
    let mine = list.iter().find(|e| e.key == "moj").unwrap();
    assert!(!mine.builtin && mine.name == "Moj" && mine.source == good);

    // Preview and run with a mode chosen for one step.
    let two = format!("name = \"Dva\"\n\n{}{}", agent_step("a", "vectorcraft", &[], "prvi"), agent_step("b", "photocraft", &["a"], "drugi"));
    let req = json!({"source": two, "step_permissions": {"b": "dangerous"}});
    let preview: RecipePreview = c.call("recipes.preview", &req).unwrap();
    let modes: Vec<(String, PermissionMode, String)> =
        preview.steps.iter().map(|s| (s.id.clone(), s.instances[0].permission, s.instances[0].permission_source.clone())).collect();
    assert_eq!(modes[0].1, PermissionMode::Standard);
    assert_eq!((modes[1].1, modes[1].2.as_str()), (PermissionMode::Dangerous, "korak recepta"));
    assert_eq!(preview.steps[1].instances[0].text, "drugi");
    assert!(
        c.call::<_, RecipePreview>("recipes.preview", &json!({"source": two, "step_permissions": {"c": "read"}}))
            .unwrap_err()
            .to_string()
            .contains("nema korak `c`")
    );
    let info: RecipeRunInfo = c.call("recipes.run", &req).unwrap();
    // The run's graph: edges, what each step does, its mode.
    let plan: Vec<(&str, Vec<String>, &str, Option<PermissionMode>)> =
        info.plan.iter().map(|p| (p.id.as_str(), p.needs.clone(), p.what.as_str(), p.permission)).collect();
    assert_eq!(plan, [("a", vec![], "prvi", Some(PermissionMode::Standard)), ("b", vec!["a".to_owned()], "drugi", Some(PermissionMode::Dangerous))]);
    assert_eq!(info.plan[1].apps, ["photocraft"]);
    assert_eq!(info.plan[1].permission_source.as_deref(), Some("korak recepta"));
    let done = wait_run(&c, &info.summary.id, |i| i.summary.state.is_terminal(), 30);
    assert_eq!(done.summary.state, TaskState::Done, "{:?}", done.steps);
    assert_eq!(done.plan, info.plan, "`recipes.get` has it too");
    let task: TaskInfo = c.call("tasks.get", &json!({"id": step(&done, "b").tasks[0]})).unwrap();
    assert_eq!((task.summary.permission, task.permission_source.as_deref()), (PermissionMode::Dangerous, Some("recipe_step")));
    let task: TaskInfo = c.call("tasks.get", &json!({"id": step(&done, "a").tasks[0]})).unwrap();
    assert_eq!(task.summary.permission, PermissionMode::Standard);
}
