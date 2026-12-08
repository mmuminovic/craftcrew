//! `craftcrew recipe` end to end: the daemon runs recipes with fake agents in fake apps.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{RecipeRunInfo, RecipeRunSummary, RecipeStepInfo, TaskInfo};
use craftcrew_proto::{CraftApp, PermissionMode, RecipeStepState, TaskState};
use craftcrew_testkit::{fixture_commands, make_fake_app_bundle, set_fake_bundle_commands};
use serde_json::{Value, json};

/// The sandbox with VectorCraft, PhotoCraft and LightCraft installed, the daemon started with
/// `env` (for the fake agents), and a client.
fn setup(env: &[(&str, String)]) -> (Sandbox, Client) {
    let (s, dir, _) = sandbox_with_apps();
    for app in [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::LightCraft] {
        make_fake_app_bundle(&dir, app, "0.9.0").unwrap();
    }
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    (s, c)
}

/// `name.toml` in `~/.craftcrew/recipes`.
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
        "name = \"Poster\"\ndescription = \"Logo and photo.\"\npermission = \"standard\"\n\n[vars.title]\ndefault = \"Sarajevo Jazz\"\n[vars.photo]\n\n{}{}[[steps]]\nid = \"film\"\nkind = \"app\"\napp = \"filmcraft\"\ncommand = \"file.new\"\n\n[[steps]]\nid = \"everywhere\"\nkind = \"app\"\nforeach = [\"vectorcraft\", \"photocraft\", \"filmcraft\"]\ncommand = \"ui.screenshot\"\nparams = {{ path = \"/tmp/{{{{app}}}}.png\" }}\npermission = \"dangerous\"\n",
        agent_step("logo", "vectorcraft", &[], "Draw the logo “{{vars.title}}”."),
        agent_step("photo", "photocraft", &["logo"], "Place {{steps.logo.files}} on {{vars.photo}}. The logo said: {{steps.logo.output}}"),
    );
    user_recipe(&s, "poster", &recipe);
    user_recipe(&s, "broken", "name = \"Broken\"\n[[steps]]\nid = \"a\"\nkind = \"agent\"\nneeds = [\"missing\"]\n");

    let list = s.ok(&["recipe", "list"]);
    assert!(list.contains("poster") && list.contains("Poster") && list.contains("Logo and photo."), "{list}");
    assert!(list.contains("broken") && list.contains("invalid ("), "{list}");
    let json: Value = serde_json::from_str(&s.ok(&["recipe", "list", "--json"])).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 2 + craftcrew_recipes::catalog::BUILTIN.len(), "the two and the built-in ones");

    let show = s.ok(&["recipe", "show", "poster"]);
    assert!(show.contains("title: default \"Sarajevo Jazz\"") && show.contains("photo: required"), "{show}");
    assert!(show.contains("2. photo · agent · photocraft") && show.contains("depends on: logo"), "{show}");
    let bad = s.craftcrew(&["recipe", "show", "broken"]);
    assert!(String::from_utf8_lossy(&bad.stderr).contains("Step `a` depends on a step that does not exist, `missing`"), "{bad:?}");

    // A variable without a value.
    let out = s.craftcrew(&["recipe", "run", "poster", "--dry-run"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("The variable `photo` is not given: `--var photo=…`"), "{out:?}");

    // The dry run: steps, apps, prompts with the templates filled in, modes; nothing runs.
    let dry = s.ok(&["recipe", "run", "poster", "--var", "photo=concert.jpg", "--dry-run"]);
    assert!(dry.contains("): dry run, nothing is started"), "{dry}");
    assert!(dry.contains("1. logo · agent") && dry.contains("apps: VectorCraft"), "{dry}");
    assert!(dry.contains("Draw the logo “Sarajevo Jazz”."), "{dry}");
    assert!(dry.contains("Place ‹files of step logo› on concert.jpg. The logo said: ‹output of step logo›"), "{dry}");
    assert!(dry.contains("mode: Standard (recipe step)"), "{dry}");
    assert!(dry.contains("agent: claude (one agent for all)"), "{dry}");
    assert!(dry.contains("skipped: Step `film`: FilmCraft is not installed, so the step is skipped"), "{dry}");
    // `foreach`: once per installed app, its own mode.
    assert!(dry.contains("[vectorcraft] apps: VectorCraft") && dry.contains("[photocraft] apps: PhotoCraft"), "{dry}");
    assert!(!dry.contains("[filmcraft]"), "{dry}");
    assert!(dry.contains("command: ui.screenshot {\"path\":\"/tmp/photocraft.png\"}"), "{dry}");
    assert!(dry.contains("mode: Dangerously skip permissions (recipe step)"), "{dry}");
    // A mode chosen for the run replaces every step's.
    let dry = s.ok(&["recipe", "run", "poster", "--var", "photo=x", "--dry-run", "--read-only"]);
    assert!(dry.contains("mode for all steps: Read only (chosen for this run)"), "{dry}");
    assert_eq!(dry.matches("mode: Read only (chosen for the task)").count(), 4, "{dry}");
    assert!(!dry.contains("Dangerously"), "{dry}");
    // Nothing ran.
    let runs: Vec<RecipeRunSummary> = c.call("recipes.runs", &json!({})).unwrap();
    assert!(runs.is_empty() && s.agent_calls().is_empty());
    assert!(s.ok(&["recipe", "runs"]).contains("No recipe has been run yet (`craftcrew recipe run <name>`)."));
    // A file by its path; an unknown name.
    let file = s.home().join("recipes/poster.toml");
    assert!(s.ok(&["recipe", "show", file.to_str().unwrap()]).contains("Poster"));
    let out = s.craftcrew(&["recipe", "show", "missing"]);
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("no recipe \"missing\" (there are: ")
            && String::from_utf8_lossy(&out.stderr).contains(
                "better-of-two, broken, captions-and-loudness, convert-folder, creative-audit, folder-to-contact-sheet, logo-everywhere, pitch-deck, poster, product-render, proposal-pdf, raw-to-pdf, report-pack, resize-folder, resize-for-platforms, same-prompt-everywhere, video-to-shorts)"
            ),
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
            "name = \"Diamond\"\n\n{}{}{}{}",
            agent_step("d", "vectorcraft", &["b", "c"], "end"),
            agent_step("a", "vectorcraft", &[], "start"),
            agent_step("b", b_app, &["a"], "left"),
            agent_step("c", c_app, &["a"], "right"),
        )
    };
    user_recipe(&s, "diamond", &diamond("photocraft", "lightcraft"));
    let out = s.ok(&["recipe", "run", "diamond"]);
    assert!(out.contains("[a] starting (VectorCraft)") && out.contains("[d] done") && out.contains("Recipe \"Diamond\" is done ("), "{out}");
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
    user_recipe(&s, "diamond", &diamond("photocraft", "photocraft"));
    s.ok(&["recipe", "run", "diamond"]);
    let info = get(&c, &last_run(&c).id);
    assert!(!overlap(step(&info, "b"), step(&info, "c")), "PhotoCraft is shared: {:?}", info.steps);
    let runs = s.ok(&["recipe", "runs"]);
    assert_eq!(runs.matches("Diamond").count(), 2, "{runs}");
}

#[test]
fn outputs_failures_and_resume() {
    let (s, _) = setup(&[]);
    // FAKE_ARGS_OUT needs the sandbox's path: the daemon is started again with it.
    s.craftcrew(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).output().unwrap();
    assert!(out.status.success());
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let logo = s.workspace().join("exchange/logo.svg");
    std::fs::create_dir_all(logo.parent().unwrap()).unwrap();
    let recipe = format!(
        "name = \"Passing on\"\n[vars.name]\n\n\
         [[steps]]\nid = \"export\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"document.export\"\nparams = {{ path = \"{}\", format = \"svg\" }}\n\n\
         {}\
         [[steps]]\nid = \"breaks\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"no.such.command\"\non_fail = \"continue\"\n\n\
         {}\
         [[steps]]\nid = \"codex\"\nkind = \"agent\"\nagent = \"codex\"\napps = [\"photocraft\"]\nprompt = \"Codex works.\"\n\n\
         {}{}",
        logo.display(),
        agent_step("describe", "photocraft", &["export"], "Files: {{steps.export.files}} Name: {{vars.name}}"),
        agent_step("after", "vectorcraft", &["breaks"], "After: [{{steps.breaks.output}}]"),
        agent_step("then", "vectorcraft", &["codex"], "Then."),
        agent_step("at-the-end", "lightcraft", &["then"], "At the end."),
    );
    user_recipe(&s, "passing-on", &recipe);
    // Codex is not signed in: its step fails.
    s.set_fake_auth("codex=none");
    let out = s.craftcrew(&["recipe", "run", "passing-on", "--var", "name=Logo"]);
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("[then] skipped: Skipped: step `codex` failed"), "{stdout}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("craftcrew recipe resume"), "{out:?}");
    let run = last_run(&c);
    let first = get(&c, &run.id);
    assert_eq!(first.summary.state, TaskState::Failed);
    let states: Vec<(&str, RecipeStepState)> = first.steps.iter().map(|s| (s.id.as_str(), s.state)).collect();
    use RecipeStepState::{Done, Failed, Skipped};
    for (id, state) in
        [("export", Done), ("describe", Done), ("breaks", Failed), ("after", Done), ("codex", Failed), ("then", Skipped), ("at-the-end", Skipped)]
    {
        assert!(states.contains(&(id, state)), "{id}: {states:?}");
    }
    // Files and outputs went on through the templates; a failure that continues passes on nothing.
    assert_eq!(step(&first, "export").files, [logo.display().to_string()]);
    let got = prompts(&s);
    assert!(got.iter().any(|p| p.contains(&format!("Files: {} Name: Logo", logo.display()))), "{got:?}");
    assert!(got.iter().any(|p| p.contains("After: []")), "{got:?}");
    assert!(step(&first, "breaks").error.as_deref().unwrap().contains("no.such.command"));

    // Signed in again: resume runs only what did not end done.
    s.set_fake_auth("subscription");
    let before = s.agent_calls().len();
    s.ok(&["recipe", "resume", &run.id]);
    let again = get(&c, &run.id);
    assert_eq!(again.summary.state, TaskState::Done, "{:?}", again.steps);
    for id in ["export", "describe", "after"] {
        assert_eq!(step(&again, id).tasks, step(&first, id).tasks, "{id} kept its task");
    }
    for id in ["codex", "then", "at-the-end", "breaks"] {
        assert!(!step(&again, id).tasks.is_empty() && step(&again, id).tasks != step(&first, id).tasks, "{id} ran again");
    }
    assert_eq!(step(&again, "breaks").state, Failed, "still failing, but it continues");
    // Three agent steps ran again: codex, then, at-the-end (and nothing else).
    let agents_after: Vec<Value> = s
        .agent_calls()
        .into_iter()
        .skip(before)
        .filter(|a| a["args"].as_array().is_some_and(|a| a.iter().any(|x| x == "-p" || x == "exec")))
        .collect();
    assert_eq!(agents_after.len(), 3, "{agents_after:?}");
    // A finished run is not resumed.
    let out = s.craftcrew(&["recipe", "resume", &run.id]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("finished successfully; there is nothing to resume"), "{out:?}");
}

#[test]
fn an_approval_holds_the_run_and_a_missing_app_is_skipped() {
    let (s, c) = setup(&[]);
    s.ok(&["config", "set", "approval_timeout_s", "60"]);
    let recipe = "name = \"Closing\"\n\n\
        [[steps]]\nid = \"close\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"file.close\"\n\n\
        [[steps]]\nid = \"film\"\nkind = \"app\"\napp = \"filmcraft\"\ncommand = \"file.new\"\n\n\
        [[steps]]\nid = \"after-film\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"file.new\"\nneeds = [\"film\"]\n";
    user_recipe(&s, "closing", recipe);
    let out = s.ok(&["recipe", "run", "closing", "--detach"]);
    assert!(out.contains("recipe \"Closing\" started: "), "{out}");
    let id = last_run(&c).id;
    // Closing is risky in the standard mode: the whole run waits.
    let waiting = wait_run(&c, &id, |i| i.summary.state == TaskState::WaitingApproval, 20);
    assert_eq!(step(&waiting, "close").state, RecipeStepState::WaitingApproval);
    let approvals: Vec<Value> = c.call("approvals.list", &json!({})).unwrap();
    let approval = approvals.iter().find(|a| a["action"] == "file.close").unwrap();
    c.call::<_, Value>("approvals.decide", &json!({"id": approval["id"], "decision": "approved"})).unwrap();
    let done = wait_run(&c, &id, |i| i.summary.state.is_terminal(), 20);
    assert_eq!(done.summary.state, TaskState::Done, "{:?}", done.steps);
    assert_eq!(step(&done, "close").state, RecipeStepState::Done);
    // FilmCraft is not installed: skipped, with why; and the step after it too.
    assert_eq!(step(&done, "film").state, RecipeStepState::Skipped);
    assert!(step(&done, "film").error.as_deref().unwrap().contains("FilmCraft is not installed"));
    assert_eq!(step(&done, "after-film").state, RecipeStepState::Skipped);
    // The mode of a run replaces the steps': dangerous asks nothing.
    s.ok(&["recipe", "run", "closing", "--dangerously-skip-permissions"]);
    let yolo = get(&c, &last_run(&c).id);
    assert_eq!((yolo.summary.state, yolo.summary.permission), (TaskState::Done, Some(PermissionMode::Dangerous)));
    let task: TaskInfo = c.call("tasks.get", &json!({"id": step(&yolo, "close").tasks[0]})).unwrap();
    assert_eq!((task.summary.permission, task.permission_source.as_deref()), (PermissionMode::Dangerous, Some("explicit")));
}

#[test]
fn the_same_prompt_everywhere() {
    let (s, _) = setup(&[]);
    // Each agent takes a screenshot of its own app; their prompts are kept.
    s.craftcrew(&["daemon", "--stop"]);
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
    assert!(list.contains("same-prompt-everywhere") && list.contains("Same prompt everywhere") && list.contains("built-in"), "{list}");
    let out = s.craftcrew(&["recipe", "run", "same-prompt-everywhere", "--dry-run"]);
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("The variable `prompt` (What the agent should do in each app) is not given: `--var prompt=…`"),
        "{out:?}"
    );

    // The dry run: one agent per installed app, the prompt, the summary; FilmCraft and the
    // others not installed are not there.
    let dry = s.ok(&["recipe", "run", "same-prompt-everywhere", "--var", "prompt=Export a PDF to the exchange folder.", "--dry-run"]);
    for app in ["vectorcraft", "photocraft", "lightcraft"] {
        assert!(dry.contains(&format!("[{app}] apps:")), "{app}: {dry}");
        assert!(dry.contains(&format!("You are working in {app}.")), "{app}: {dry}");
    }
    assert!(!dry.contains("[filmcraft]") && !dry.contains("[designcraft]"), "{dry}");
    assert_eq!(dry.matches("agent: claude (agent per app)").count(), 3, "{dry}");
    assert_eq!(dry.matches("\n     Export a PDF to the exchange folder.\n").count(), 3, "the prompt of each: {dry}");
    assert!(dry.contains("2. summary · summary (after: everywhere)") && dry.contains("summary.md"), "{dry}");
    assert!(c.call::<_, Vec<RecipeRunSummary>>("recipes.runs", &json!({})).unwrap().is_empty(), "nothing ran");

    // The run.
    let out = s.ok(&["recipe", "run", "same-prompt-everywhere", "--var", "prompt=Export a PDF to the exchange folder."]);
    assert!(out.contains("[everywhere] done") && out.contains("[summary] done"), "{out}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Done, "{:?}", info.steps);
    let everywhere = step(&info, "everywhere");
    assert_eq!(everywhere.apps, [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::LightCraft]);
    assert_eq!(everywhere.tasks.len(), 3, "an agent per app");
    let tasks: Vec<TaskInfo> = everywhere.tasks.iter().map(|t| c.call("tasks.get", &json!({"id": t})).unwrap()).collect();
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
        assert!(got.iter().any(|p| p.contains("Export a PDF to the exchange folder.") && p.contains(&format!("You are working in {app}."))), "{app}");
    }

    // The summary: in the folder of the run's first task, a row per app with its screenshot.
    let summary = step(&info, "summary");
    let first = tasks.iter().min_by_key(|t| (t.summary.created_at, t.summary.id.clone())).unwrap();
    let path = std::path::Path::new(&first.workdir).join("summary.md");
    assert_eq!(summary.files, [path.display().to_string()]);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("# Summary: Same prompt everywhere"), "{text}");
    assert!(text.contains("| App | State | Screenshots | Last screenshot | Final text |"), "{text}");
    for t in &tasks {
        let app = t.summary.apps[0];
        let shot = std::path::Path::new(&t.workdir).join(format!("screenshots/01-{app}.png"));
        assert!(shot.is_file(), "{}", shot.display());
        let final_text = t.final_text.clone().unwrap_or_default();
        let row =
            format!("| {} | done | 1 | `{}` | {} |", app.display_name(), shot.display(), final_text.split_whitespace().collect::<Vec<_>>().join(" "));
        assert!(text.contains(&row), "{row}\n{text}");
    }
    assert_eq!(summary.output.as_deref(), Some(text.as_str()));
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
    s.craftcrew(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).env("FAKE_DELAY_MS", "100").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let raw = s.tmp.path().join("concert.cr3");
    std::fs::write(&raw, "raw").unwrap();
    let pdf = s.workspace().join("exchange/concert.pdf");
    let (raw_var, pdf_var) = (format!("raw={}", raw.display()), format!("out={}", pdf.display()));

    // The dry run: three agents, each in one app; transfers and document commands without AI.
    let dry = s.ok(&["recipe", "run", "raw-to-pdf", "--var", &raw_var, "--var", &pdf_var, "--dry-run"]);
    assert!(dry.contains("1. develop · agent") && dry.contains("apps: LightCraft"), "{dry}");
    assert!(dry.contains(&format!("Import the RAW photo {} into the LightCraft library", raw.display())), "{dry}");
    assert!(dry.contains("transfer: LightCraft → PhotoCraft, jpg, open as a new document"), "{dry}");
    assert!(dry.contains("transfer: PhotoCraft → DesignCraft, png, place into the active document"), "{dry}");
    assert!(dry.contains("command: file.new {\"preset\":\"A4\",\"title\":\"Concert\"}"), "{dry}");
    assert!(dry.contains(&format!("command: file.exportPdf {{\"path\":\"{}\"}}", pdf.display())), "{dry}");
    assert!(dry.contains("‹files of step to-photocraft›") && dry.contains("the title \"Concert\""), "{dry}");
    assert_eq!(dry.matches("(agent per app)").count(), 3, "{dry}");
    assert!(!dry.contains("skipped"), "{dry}");

    // The run.
    let out = s.ok(&["recipe", "run", "raw-to-pdf", "--var", &raw_var, "--var", &pdf_var]);
    assert!(out.contains("[pdf] done") && out.contains("Recipe \"RAW to PDF\" is done ("), "{out}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Done, "{:?}", info.steps);
    assert_eq!(
        info.steps.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["develop", "to-photocraft", "retouch", "new-document", "to-designcraft", "layout", "pdf"]
    );
    // The new document does not wait for the photo: another app.
    assert!(step(&info, "new-document").started_at < step(&info, "develop").finished_at, "{:?}", info.steps);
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
    assert_eq!(kind("develop"), [("agent".to_owned(), vec![CraftApp::LightCraft])]);
    assert_eq!(kind("retouch"), [("agent".to_owned(), vec![CraftApp::PhotoCraft])]);
    assert_eq!(kind("layout"), [("agent".to_owned(), vec![CraftApp::DesignCraft])]);
    assert_eq!(kind("to-photocraft"), [("transfer".to_owned(), vec![CraftApp::LightCraft, CraftApp::PhotoCraft])]);
    assert_eq!(kind("to-designcraft"), [("transfer".to_owned(), vec![CraftApp::PhotoCraft, CraftApp::DesignCraft])]);
    assert_eq!(kind("pdf"), [("app_command".to_owned(), vec![CraftApp::DesignCraft])]);

    // What the apps did, in order: LightCraft exports the JPG, PhotoCraft opens it and saves the
    // PNG, DesignCraft makes the document, places the PNG, writes the PDF.
    let jpg = step(&info, "to-photocraft").files.first().cloned().unwrap();
    let png = step(&info, "to-designcraft").files.first().cloned().unwrap();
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
    assert_eq!(new_doc.1, json!({"preset": "A4", "title": "Concert"}));
    assert_eq!(done.iter().find(|(w, _)| w == "app.export").unwrap().1["format"], "jpeg");
    assert!(pdf.is_file(), "the PDF");
    // The agents were told what came before.
    let got = prompts(&s);
    assert!(got.iter().any(|p| p.contains(&format!("The developed photo is open in PhotoCraft ({jpg})"))), "{got:?}");
    assert!(
        got.iter()
            .any(|p| p.contains(&format!("The photo is placed in a new A4 DesignCraft document ({png})")) && p.contains("the title \"Concert\"")),
        "{got:?}"
    );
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
    let dry = s.ok(&[&["recipe", "run", "raw-to-pdf"][..], &vars, &["--dry-run"]].concat());
    assert!(dry.contains("skipped: Step `develop`: LightCraft is not installed, so the step is skipped"), "{dry}");
    assert!(dry.contains("skipped: Step `new-document`: DesignCraft is not installed"), "{dry}");
    assert!(dry.contains("warning: line 61, column 7: Step `new-document`: DesignCraft is not installed"), "{dry}");
    let out = s.ok(&[&["recipe", "run", "raw-to-pdf"][..], &vars].concat());
    assert!(out.contains("[develop] skipped: Step `develop`: LightCraft is not installed"), "{out}");
    assert!(out.contains("[retouch] skipped: Skipped: step `to-photocraft` was skipped"), "{out}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let info = get(&c, &last_run(&c).id);
    assert!(info.steps.iter().all(|s| s.state == RecipeStepState::Skipped && s.tasks.is_empty()), "{:?}", info.steps);
    assert!(s.agent_calls().is_empty() && done_in_apps(&s).is_empty(), "nothing ran");
}

/// VectorCraft and PhotoCraft installed, the daemon started with `env`. VectorCraft also has
/// `document.exportForScreens`, which the fixture's short list leaves out.
fn vc_and_pc(env: &[(&str, &str)]) -> (Sandbox, Client) {
    let (s, dir, _) = sandbox_with_apps();
    for app in [CraftApp::VectorCraft, CraftApp::PhotoCraft] {
        let bundle = make_fake_app_bundle(&dir, app, "0.9.0").unwrap();
        if app == CraftApp::VectorCraft {
            let mut commands = fixture_commands(app);
            commands.push(json!({
                "id": "document.exportForScreens", "label": "Export for Screens", "menu": [], "shortcut": null, "enabled": true,
                "params": "{folder?, name?, formats?: [{format, scale?, suffix?}]} one file per artboard and format → {files: [path…]}",
            }));
            set_fake_bundle_commands(&bundle, &commands).unwrap();
        }
    }
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().copied()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    (s, c)
}

#[test]
fn a_logo_in_every_format_without_ai() {
    let (s, c) = vc_and_pc(&[]);
    let logo = s.workspace().join("exchange/logo");
    let ws = s.workspace().display().to_string();

    let dry = s.ok(&["recipe", "run", "logo-everywhere", "--var", "name=jazz", "--dry-run"]);
    assert!(dry.contains("command: document.exportForScreens {"), "{dry}");
    assert!(dry.contains(&format!("\"folder\":\"{ws}/exchange/logo\"")) && dry.contains("\"name\":\"jazz\""), "{dry}");
    assert!(dry.contains("{\"format\":\"png\",\"scale\":2,\"suffix\":\"@2x\"}"), "{dry}");
    assert!(dry.contains("1. files · app command") && dry.contains("2. preview · transfer (after: files)"), "{dry}");
    assert!(dry.contains("transfer: VectorCraft → PhotoCraft, png, open as a new document"), "{dry}");
    assert!(!dry.contains("agent:"), "no agent: {dry}");

    let out = s.ok(&["recipe", "run", "logo-everywhere", "--var", "name=jazz"]);
    assert!(out.contains("[preview] done") && out.contains("Recipe \"Logo in every format\" is done ("), "{out}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Done, "{:?}", info.steps);
    // The files, in exchange/logo/.
    let mut files: Vec<String> = std::fs::read_dir(&logo).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    files.sort();
    assert_eq!(files, ["jazz.pdf", "jazz.svg", "jazz@1x.png", "jazz@2x.png", "jazz@3x.png"]);
    // One step, one command: every file comes from one export, and all of them are the step's files.
    let export = step(&info, "files");
    assert_eq!(export.tasks.len(), 1, "one export for every format");
    let mut written: Vec<&str> = export.files.iter().filter_map(|f| f.rsplit('/').next()).collect();
    written.sort_unstable();
    assert_eq!(written, files);
    // What VectorCraft was asked: the folder, the base name, a row per format and size.
    let exports: Vec<Value> = done_in_apps(&s).into_iter().filter(|(w, _)| w == "document.exportForScreens").map(|(_, p)| p).collect();
    let [p] = exports.as_slice() else { panic!("{exports:?}") };
    assert_eq!((p["folder"].as_str(), p["name"].as_str()), (Some(logo.display().to_string().as_str()), Some("jazz")));
    let rows: Vec<(&str, Value)> = p["formats"].as_array().unwrap().iter().map(|r| (r["format"].as_str().unwrap(), r["scale"].clone())).collect();
    assert_eq!(rows, [("svg", Value::Null), ("pdf", Value::Null), ("png", json!(1)), ("png", json!(2)), ("png", json!(3))]);
    // The preview: a PNG opened as a new PhotoCraft document.
    let preview = step(&info, "preview").files.first().cloned().unwrap();
    assert!(preview.ends_with(".png"), "{preview}");
    assert!(done_in_apps(&s).iter().any(|(w, p)| w == "app.open" && p["path"] == preview.as_str()), "{:?}", done_in_apps(&s));
    // The only single-file export is the transfer's: no export per format.
    assert_eq!(done_in_apps(&s).iter().filter(|(w, _)| w == "document.export").count(), 1);
    // No agent, no subscription.
    assert!(s.agent_calls().iter().all(|a| !a["args"].as_array().unwrap().iter().any(|x| x == "-p" || x == "exec")));
}

#[test]
fn a_logo_with_nothing_open_stops_with_a_message() {
    let (s, c) = vc_and_pc(&[("FAKE_NO_DOCUMENT", "1")]);
    let out = s.craftcrew(&["recipe", "run", "logo-everywhere"]);
    assert!(!out.status.success());
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("[files] failed: Open the logo in VectorCraft and run again (") && stdout.contains("no document open)"), "{stdout}");
    assert!(stderr.contains("Open the logo in VectorCraft and run again"), "{stderr}");
    let info = get(&c, &last_run(&c).id);
    assert_eq!(info.summary.state, TaskState::Failed);
    assert_eq!(step(&info, "preview").state, RecipeStepState::Skipped);
    // Nothing chosen by itself, nothing opened.
    assert!(!done_in_apps(&s).iter().any(|(w, _)| w == "app.open" || w == "document.open"));
    assert!(!s.workspace().join("exchange/logo/logo.pdf").exists());
}

#[test]
fn the_recipes_screen_methods() {
    use craftcrew_proto::ipc::{RecipeCheck, RecipeEntry, RecipePreview};
    let (s, c) = setup(&[]);
    let list: Vec<RecipeEntry> = c.call("recipes.list", &json!(null)).unwrap();
    let raw = list.iter().find(|e| e.key == "raw-to-pdf").unwrap();
    assert!(raw.builtin && raw.origin == "built-in" && raw.errors.is_empty());
    assert_eq!(raw.apps, [CraftApp::PhotoCraft, CraftApp::LightCraft, CraftApp::DesignCraft]);
    assert_eq!(raw.missing, [CraftApp::DesignCraft], "only DesignCraft is not installed here");
    assert_eq!(
        raw.vars.iter().map(|v| (v.name.as_str(), v.default.is_some())).collect::<Vec<_>>(),
        [("out", false), ("raw", false), ("title", true)]
    );
    assert_eq!(raw.steps.first().map(|s| (s.id.as_str(), s.kind.as_str())), Some(("develop", "agent")));

    // Validate: errors with line and column; nothing is written.
    let bad = "name = \"Mine\"\n[[steps]]\nid = \"a\"\nkind = \"agent\"\napps = [\"vectorcraft\"]\nprompt = \"x\"\nneeds = [\"missing\"]\n";
    let check: RecipeCheck = c.call("recipes.validate", &json!({"source": bad})).unwrap();
    assert_eq!(
        check.errors.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["line 7, column 10: Step `a` depends on a step that does not exist, `missing`"]
    );
    let saved: RecipeCheck = c.call("recipes.save", &json!({"key": "mine", "source": bad})).unwrap();
    assert!(saved.saved.is_none() && !saved.errors.is_empty());
    assert!(!s.home().join("recipes/mine.toml").exists());
    assert!(
        c.call::<_, RecipeCheck>("recipes.save", &json!({"key": "../x", "source": bad}))
            .unwrap_err()
            .to_string()
            .contains("the file name \"../x\" may contain only")
    );
    // A good one is saved and listed as the user's.
    let good = bad.replace("needs = [\"missing\"]\n", "");
    let saved: RecipeCheck = c.call("recipes.save", &json!({"key": "mine", "source": good})).unwrap();
    assert_eq!(saved.saved.as_deref(), Some(s.home().join("recipes/mine.toml").to_str().unwrap()));
    let list: Vec<RecipeEntry> = c.call("recipes.list", &json!(null)).unwrap();
    let mine = list.iter().find(|e| e.key == "mine").unwrap();
    assert!(!mine.builtin && mine.name == "Mine" && mine.source == good);

    // Preview and run with a mode chosen for one step.
    let two = format!("name = \"Two\"\n\n{}{}", agent_step("a", "vectorcraft", &[], "first"), agent_step("b", "photocraft", &["a"], "second"));
    let req = json!({"source": two, "step_permissions": {"b": "dangerous"}});
    let preview: RecipePreview = c.call("recipes.preview", &req).unwrap();
    let modes: Vec<(String, PermissionMode, String)> =
        preview.steps.iter().map(|s| (s.id.clone(), s.instances[0].permission, s.instances[0].permission_source.clone())).collect();
    assert_eq!(modes[0].1, PermissionMode::Standard);
    assert_eq!((modes[1].1, modes[1].2.as_str()), (PermissionMode::Dangerous, "recipe step"));
    assert_eq!(preview.steps[1].instances[0].text, "second");
    assert!(
        c.call::<_, RecipePreview>("recipes.preview", &json!({"source": two, "step_permissions": {"c": "read"}}))
            .unwrap_err()
            .to_string()
            .contains("has no step `c`")
    );
    let info: RecipeRunInfo = c.call("recipes.run", &req).unwrap();
    // The run's graph: edges, what each step does, its mode.
    let plan: Vec<(&str, Vec<String>, &str, Option<PermissionMode>)> =
        info.plan.iter().map(|p| (p.id.as_str(), p.needs.clone(), p.what.as_str(), p.permission)).collect();
    assert_eq!(
        plan,
        [("a", vec![], "first", Some(PermissionMode::Standard)), ("b", vec!["a".to_owned()], "second", Some(PermissionMode::Dangerous))]
    );
    assert_eq!(info.plan[1].apps, ["photocraft"]);
    assert_eq!(info.plan[1].permission_source.as_deref(), Some("recipe step"));
    let done = wait_run(&c, &info.summary.id, |i| i.summary.state.is_terminal(), 30);
    assert_eq!(done.summary.state, TaskState::Done, "{:?}", done.steps);
    assert_eq!(done.plan, info.plan, "`recipes.get` has it too");
    let task: TaskInfo = c.call("tasks.get", &json!({"id": step(&done, "b").tasks[0]})).unwrap();
    assert_eq!((task.summary.permission, task.permission_source.as_deref()), (PermissionMode::Dangerous, Some("recipe_step")));
    let task: TaskInfo = c.call("tasks.get", &json!({"id": step(&done, "a").tasks[0]})).unwrap();
    assert_eq!(task.summary.permission, PermissionMode::Standard);
}

#[test]
fn the_marketing_recipes_dry_run() {
    let (s, _c) = setup(&[]);
    // FigCraft and FilmCraft installed, so nothing is skipped.
    make_fake_app_bundle(&s.tmp.path().join("Applications"), CraftApp::FigCraft, "0.6.0").unwrap();
    make_fake_app_bundle(&s.tmp.path().join("Applications"), CraftApp::FilmCraft, "0.6.0").unwrap();
    let dry = s.ok(&["recipe", "run", "resize-for-platforms", "--var", "source=/Users/ana/poster.png", "--dry-run"]);
    assert!(dry.contains("1. formats · agent") && dry.contains("social-formats"), "{dry}");
    assert!(dry.contains("instagram-reel") && dry.contains("campaign_<platform>") && !dry.contains("skipped"), "{dry}");
    let dry = s.ok(&["recipe", "run", "creative-audit", "--var", "file=/Users/ana/promo.mp4", "--dry-run"]);
    assert!(dry.contains("1. review · agent") && dry.contains("creative-review") && dry.contains("/Users/ana/promo.mp4"), "{dry}");
    assert!(dry.contains("apps: FilmCraft") && dry.contains("mode: Standard (recipe step)") && !dry.contains("skipped"), "{dry}");
    assert!(s.agent_calls().is_empty(), "a dry run starts nothing");
}
