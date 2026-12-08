//! Recipes for media flows, end to end: tool steps run the media tools (the stand-in server
//! `fake-ffmpeg-skill`, so no Python and no FFmpeg) without an app and without an agent, once for
//! each file of a folder; a condition skips a step and what needs it; an agent step gets the
//! skills, template, model, effort and material it names.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{ApprovalInfo, RecipeRunInfo, RecipeStepInfo, TaskInfo};
use craftcrew_proto::subject::Subject;
use craftcrew_proto::{ApprovalDecision, CraftApp, RecipeStepState, TaskKind, TaskState};
use craftcrew_testkit::{fake_ffmpeg_skill_bin, make_fake_app_bundle};
use serde_json::{Value, json};

struct Lab {
    s: Sandbox,
    c: Client,
    /// The user's folder with `My clip 1.mp4`, `My clip 2.mp4` and `notes.txt`.
    clips: PathBuf,
}

impl Lab {
    /// The calls that reached the stand-in media server, in order: `(tool, arguments)`.
    fn calls(&self) -> Vec<(String, Value)> {
        let log = std::fs::read_to_string(self.s.tmp.path().join("media.jsonl")).unwrap_or_default();
        log.lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .filter_map(|e| e.get("call").cloned())
            .map(|c| (c["tool"].as_str().unwrap_or_default().to_owned(), c["arguments"].clone()))
            .collect()
    }

    fn recipe(&self, name: &str, text: &str) {
        let dir = self.s.home().join("recipes");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{name}.toml")), text).unwrap();
    }

    /// Start `name` with `vars` and wait until it ends.
    fn run(&self, name: &str, vars: &[(&str, &str)]) -> RecipeRunInfo {
        let started = self.start(name, vars);
        self.ended(&started.summary.id)
    }

    /// Start `name` with `vars`.
    fn start(&self, name: &str, vars: &[(&str, &str)]) -> RecipeRunInfo {
        let source = std::fs::read_to_string(self.s.home().join("recipes").join(format!("{name}.toml"))).unwrap();
        let vars: serde_json::Map<String, Value> = vars.iter().map(|(k, v)| ((*k).to_owned(), json!(v))).collect();
        self.c.call("recipes.run", &json!({"source": source, "vars": vars})).unwrap()
    }

    /// The run `id`, once `done` holds for it.
    fn when(&self, id: &str, what: &str, done: impl Fn(&RecipeRunInfo) -> bool) -> RecipeRunInfo {
        let since = Instant::now();
        loop {
            let info: RecipeRunInfo = self.c.call("recipes.get", &json!({"id": id})).unwrap();
            if done(&info) {
                return info;
            }
            assert!(since.elapsed() < Duration::from_secs(60), "{what}: {info:?}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// The run `id`, once it has ended.
    fn ended(&self, id: &str) -> RecipeRunInfo {
        self.when(id, "ended", |info| info.summary.state.is_terminal())
    }

    /// The approvals that wait for the user.
    fn waiting(&self) -> Vec<ApprovalInfo> {
        self.c.call("approvals.list", &json!({})).unwrap()
    }

    fn task(&self, id: &str) -> TaskInfo {
        self.c.call("tasks.get", &json!({"id": id})).unwrap()
    }
}

fn step<'a>(info: &'a RecipeRunInfo, id: &str) -> &'a RecipeStepInfo {
    info.steps.iter().find(|s| s.id == id).unwrap()
}

fn names(files: &[String]) -> Vec<String> {
    let mut names: Vec<String> = files.iter().map(|f| Path::new(f).file_name().unwrap().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// FilmCraft installed, a folder of clips, and the daemon with the stand-in media server.
fn lab(env: &[(&str, String)]) -> Lab {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::FilmCraft, "0.9.0").unwrap();
    let clips = std::fs::canonicalize(s.tmp.path()).unwrap().join("Summer clips");
    std::fs::create_dir_all(&clips).unwrap();
    for name in ["My clip 1.mp4", "My clip 2.mp4", "notes.txt"] {
        std::fs::write(clips.join(name), format!("{name}: not really a video")).unwrap();
    }
    s.craftcrew(&["daemon", "--stop"]);
    let mut daemon = s.command(&["daemon"]);
    daemon
        .env("FAKE_MEDIA_LOG", s.tmp.path().join("media.jsonl"))
        .env("CRAFTCREW_MEDIA_SERVER", fake_ffmpeg_skill_bin().unwrap())
        .envs(env.iter().map(|(k, v)| (*k, v.as_str())));
    let out = daemon.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    Lab { s, c, clips }
}

const CUT_ALL: &str = r#"
name = "Cut all"

[vars.folder]
type = "folder"
description = "The clips"

[[steps]]
id = "cut"
kind = "tool"
tool = "media_run"
run = "cut"
foreach = { files = "{{vars.folder}}/*.mp4" }
arguments = { input = "{{item}}", start = "0", end = "{{index}}", output = "{{item.stem}}_cut.mp4" }

[[steps]]
id = "export"
kind = "tool"
tool = "media_run"
run = "export"
needs = ["cut"]
foreach = "{{steps.cut.files}}"
arguments = { input = "{{item}}", preset = "shorts", output = "{{item.stem}}_shorts.mp4" }

[[steps]]
id = "probe"
kind = "tool"
tool = "media_run"
run = "probe"
needs = ["export"]
arguments = { inputs = ["{{steps.export.folder}}/My clip 1_cut_shorts.mp4"] }
"#;

/// A recipe over a folder with a file `My clip 1.mp4` runs one instance for each file: the
/// space in the name does not cut it, here or where the step's files go on to the next one.
#[test]
fn a_recipe_over_a_folder_runs_once_for_each_file() {
    let lab = lab(&[]);
    lab.recipe("cut-all", CUT_ALL);
    let clip = |n: u8| lab.clips.join(format!("My clip {n}.mp4")).display().to_string();

    // The dry run shows the tool's command for each file, and starts nothing. The folder may be
    // written from where the command runs.
    let mut dry = lab.s.command(&["recipe", "run", "cut-all", "--var", "folder=Summer clips", "--dry-run"]);
    let dry = dry.current_dir(lab.clips.parent().unwrap()).output().unwrap();
    assert!(dry.status.success(), "{dry:?}");
    let dry = String::from_utf8_lossy(&dry.stdout).into_owned();
    assert!(dry.contains("1. cut · tool"), "{dry}");
    assert!(dry.contains(&format!("[{}] no app, no AI", clip(1))) && dry.contains(&format!("[{}] no app, no AI", clip(2))), "{dry}");
    let command = format!("tool: media_run cut {}", json!({"end": 1, "input": clip(1), "output": "My clip 1_cut.mp4", "start": "0"}));
    assert!(dry.contains(&command), "{dry}\n{command}");
    assert!(dry.contains("2. export · tool (after: cut)") && dry.contains("[‹files of step cut›] no app, no AI"), "{dry}");
    assert!(dry.contains("tool: media_run probe {\"inputs\":[\"‹folder of step export›/My clip 1_cut_shorts.mp4\"]}"), "{dry}");
    assert!(lab.calls().is_empty(), "a dry run calls nothing");
    // The same from the daemon, for the window.
    let preview: Value = lab.c.call("recipes.preview", &json!({"source": CUT_ALL, "vars": {"folder": lab.clips}})).unwrap();
    assert_eq!(preview["steps"][0]["instances"].as_array().unwrap().len(), 2, "{preview}");
    assert_eq!(preview["steps"][0]["instances"][0]["text"], command.trim_start_matches("tool: "));
    assert_eq!(preview["steps"][0]["instances"][0]["apps"], json!([]));

    let info = lab.run("cut-all", &[("folder", &lab.clips.display().to_string())]);
    assert_eq!(info.summary.state, TaskState::Done, "{info:?}");
    // One call for each video, each with its whole path; the text file is no video.
    let calls = lab.calls();
    let cuts: Vec<&Value> = calls.iter().filter(|(tool, _)| tool == "cut").map(|(_, a)| a).collect();
    assert_eq!(cuts.iter().map(|a| a["input"].as_str().unwrap().to_owned()).collect::<Vec<_>>(), [clip(1), clip(2)]);
    assert_eq!((&cuts[0]["end"], &cuts[1]["end"]), (&json!(1), &json!(2)), "`{{index}}` counts the files");
    // One task for the whole step, without an app or an agent; its results are in one folder.
    let cut = step(&info, "cut");
    assert_eq!((cut.state, cut.tasks.len(), cut.apps.len()), (RecipeStepState::Done, 1, 0), "{cut:?}");
    let task = lab.task(&cut.tasks[0]);
    assert_eq!((task.summary.kind, task.summary.state, task.summary.agent), (TaskKind::AppCommand, TaskState::Done, None));
    assert!(task.prompt.starts_with("media_run cut {") && task.prompt.ends_with("(and 1 more)"), "{}", task.prompt);
    assert_eq!(names(&cut.files), ["My clip 1_cut.mp4", "My clip 2_cut.mp4"]);
    let folder = PathBuf::from(&task.workdir);
    assert!(cut.files.iter().all(|f| Path::new(f).parent() == Some(folder.as_path()) && Path::new(f).is_file()), "{:?}", cut.files);
    assert!(folder.starts_with(lab.s.workspace().canonicalize().unwrap()) || folder.starts_with(lab.s.workspace()), "{folder:?}");
    // What the step passed on goes to the next one line by line: two calls, not six.
    let exports: Vec<String> = calls.iter().filter(|(tool, _)| tool == "export").map(|(_, a)| a["input"].as_str().unwrap().to_owned()).collect();
    assert_eq!(names(&exports), ["My clip 1_cut.mp4", "My clip 2_cut.mp4"]);
    assert_eq!(names(&step(&info, "export").files), ["My clip 1_cut_shorts.mp4", "My clip 2_cut_shorts.mp4"]);
    // `{{steps.export.folder}}` is where those are.
    let probe = step(&info, "probe");
    assert_eq!(probe.state, RecipeStepState::Done, "{probe:?}");
    assert!(
        probe.output.as_deref().unwrap().contains("My clip 1_cut_shorts.mp4") && probe.output.as_deref().unwrap().contains("\"bytes\""),
        "{probe:?}"
    );
    // The user's folder was read, not written in.
    assert_eq!(names(&std::fs::read_dir(&lab.clips).unwrap().map(|e| e.unwrap().path().display().to_string()).collect::<Vec<_>>()).len(), 3);
    assert_eq!(std::fs::read_to_string(lab.clips.join("My clip 1.mp4")).unwrap(), "My clip 1.mp4: not really a video");

    // A folder that is not there, and one given as a file, are said before anything starts.
    let gone = lab.s.craftcrew(&["recipe", "run", "cut-all", "--var", "folder=/nowhere/at all", "--detach"]);
    assert!(String::from_utf8_lossy(&gone.stderr).contains("The variable `folder` is a folder, and /nowhere/at all is not there"), "{gone:?}");
    let refused = lab.c.call::<_, RecipeRunInfo>("recipes.run", &json!({"source": CUT_ALL, "vars": {"folder": clip(1)}})).unwrap_err().to_string();
    assert!(refused.contains("is not a folder"), "{refused}");
    // A folder with no video: the step is skipped, and what needs it.
    let empty = lab.clips.parent().unwrap().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let info = lab.run("cut-all", &[("folder", &empty.display().to_string())]);
    assert_eq!(step(&info, "cut").state, RecipeStepState::Skipped, "{info:?}");
    assert!(step(&info, "cut").error.as_deref().unwrap().contains("`foreach` has no values"), "{info:?}");
    assert_eq!(step(&info, "export").state, RecipeStepState::Skipped);
}

const MAYBE: &str = r#"
name = "Maybe a sheet"

[vars.video]
type = "file"

[vars.sheet]
type = "choice"
choices = ["no", "yes"]
default = "no"

[vars.platform]
default = ""

[[steps]]
id = "probe"
kind = "tool"
tool = "media_run"
run = "probe"
arguments = { inputs = ["{{vars.video}}"] }

[[steps]]
id = "look"
kind = "tool"
tool = "media_run"
run = "look"
needs = ["probe"]
when = "{{vars.sheet}} == 'yes'"
arguments = { input = "{{vars.video}}", tiles = "2x2", output = "sheet.png" }

[[steps]]
id = "sizes"
kind = "tool"
tool = "image_info"
needs = ["look"]
arguments = { paths = ["{{steps.look.folder}}"] }

[[steps]]
id = "check"
kind = "tool"
tool = "media_run"
run = "check"
needs = ["probe"]
when = "{{steps.probe.output}} != ''"
arguments = { input = "{{vars.video}}", platform = "{{vars.platform}}" }
"#;

/// A `when` that does not hold skips the step, and the steps that need it are skipped with it;
/// the run is done all the same.
#[test]
fn a_condition_that_does_not_hold_skips_the_step_and_what_needs_it() {
    let lab = lab(&[]);
    lab.recipe("maybe", MAYBE);
    let video = lab.clips.join("My clip 1.mp4").display().to_string();

    let info = lab.run("maybe", &[("video", &video)]);
    assert_eq!(info.summary.state, TaskState::Done, "{info:?}");
    let states: Vec<(&str, RecipeStepState)> = info.steps.iter().map(|s| (s.id.as_str(), s.state)).collect();
    use RecipeStepState::{Done, Skipped};
    assert_eq!(states, [("probe", Done), ("look", Skipped), ("sizes", Skipped), ("check", Done)]);
    assert_eq!(step(&info, "look").error.as_deref(), Some("Skipped: `when` does not hold (\"no\" == \"yes\")"));
    assert_eq!(step(&info, "sizes").error.as_deref(), Some("Skipped: step `look` was skipped"));
    assert!(step(&info, "look").tasks.is_empty() && step(&info, "sizes").tasks.is_empty(), "a skipped step starts nothing");
    let tools: Vec<String> = lab.calls().into_iter().map(|(tool, _)| tool).collect();
    assert_eq!(tools, ["probe", "check"], "no look was made");
    // An argument whose variable was left empty is not sent at all.
    assert_eq!(lab.calls()[1].1, json!({"input": video}));

    // Asked for: the step runs, and the one after it reads what it made.
    let info = lab.run("maybe", &[("video", &video), ("sheet", "yes")]);
    assert_eq!(info.steps.iter().map(|s| s.state).collect::<Vec<_>>(), [Done, Done, Done, Done], "{info:?}");
    assert_eq!(names(&step(&info, "look").files), ["sheet.png"]);
    let sizes: Value = serde_json::from_str(step(&info, "sizes").output.as_deref().unwrap()).unwrap();
    let text = sizes.to_string();
    assert!(text.contains("sheet.png") && text.contains("\"width\":64") && text.contains("\"height\":36"), "{text}");

    // The dry run says which way it will go, and a choice is one of its values.
    let dry = lab.s.ok(&["recipe", "run", "maybe", "--var", &format!("video={video}"), "--dry-run"]);
    assert!(dry.contains("2. look · tool (after: probe)\n   skipped: `when` does not hold (\"no\" == \"yes\")"), "{dry}");
    assert!(dry.contains("only when: {{steps.probe.output}} != ''"), "{dry}");
    let dry = lab.s.ok(&["recipe", "run", "maybe", "--var", &format!("video={video}"), "--var", "sheet=yes", "--dry-run"]);
    assert!(dry.contains("only when: {{vars.sheet}} == 'yes'") && dry.contains("tool: media_run look {"), "{dry}");
    let wrong = lab.s.craftcrew(&["recipe", "run", "maybe", "--var", &format!("video={video}"), "--var", "sheet=perhaps", "--detach"]);
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("The variable `sheet` is one of no, yes, not \"perhaps\""), "{wrong:?}");
    let show = lab.s.ok(&["recipe", "show", "maybe"]);
    assert!(show.contains("sheet (one of: no, yes): default \"no\"") && show.contains("video (file): required"), "{show}");
    assert!(show.contains("only when: {{vars.sheet}} == 'yes'") && show.contains("tool: media_run look {"), "{show}");
}

/// A tool step keeps to the task's mode like an agent's call: in the read-only mode nothing is
/// written, and a call that fails names its file without stopping the others.
#[test]
fn a_tool_step_keeps_to_its_mode_and_a_failed_call_does_not_stop_the_others() {
    let lab = lab(&[]);
    let read_only = CUT_ALL.replace("name = \"Cut all\"", "name = \"Cut all\"\npermission = \"read\"");
    lab.recipe("cut-read", &read_only);
    let info = lab.run("cut-read", &[("folder", &lab.clips.display().to_string())]);
    assert_eq!(info.summary.state, TaskState::Failed, "{info:?}");
    let cut = step(&info, "cut");
    assert_eq!(cut.state, RecipeStepState::Failed);
    let why = cut.error.as_deref().unwrap();
    assert!(why.contains("My clip 1.mp4: ") && why.contains("My clip 2.mp4: ") && why.contains("Read only"), "{why}");
    assert!(cut.files.is_empty() && lab.calls().is_empty(), "nothing reached the server: {:?}", lab.calls());
    assert_eq!(step(&info, "export").state, RecipeStepState::Skipped);

    // One file of two cannot be cut (its result is there already): the other is, and the step
    // says which one failed. Writing over a file asks the user in the standard mode, and nobody
    // answers here: the question is given a second instead of five minutes.
    lab.s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let twice = CUT_ALL
        .replace("output = \"{{item.stem}}_cut.mp4\"", "output = \"same.mp4\"")
        .replace("needs = [\"cut\"]", "needs = [\"cut\"]\non_fail = \"continue\"");
    lab.recipe("cut-twice", &twice);
    let info = lab.run("cut-twice", &[("folder", &lab.clips.display().to_string())]);
    let cut = step(&info, "cut");
    assert_eq!(cut.state, RecipeStepState::Failed, "{cut:?}");
    let why = cut.error.as_deref().unwrap();
    assert!(why.starts_with("My clip 2.mp4: This needs the user's approval (media tool `cut`: it would write over the existing file "), "{why}");
    assert!(why.contains("same.mp4), and no answer came in time (request #") && why.contains("It was NOT done."), "{why}");
    assert_eq!(names(&cut.files), ["same.mp4"]);
    assert!(cut.output.as_deref().unwrap().starts_with(&format!("[{}] ", lab.clips.join("My clip 1.mp4").display())), "{cut:?}");
}

const CUT_OVER: &str = r#"
name = "Cut over"

[vars.folder]
type = "folder"
description = "The clips"

[[steps]]
id = "cut"
kind = "tool"
tool = "media_run"
run = "cut"
foreach = { files = "{{vars.folder}}/*.mp4" }
arguments = { input = "{{item}}", start = "0", end = "{{index}}", output = "same.mp4" }
"#;

/// A tool step whose call would write over a file asks in the standard mode, as any task does:
/// the approval is about the tool and names the run, the step and the run wait for the answer,
/// "yes" lets the step go on, and "no" fails that call with what was asked.
#[test]
fn a_tool_step_asks_before_it_writes_over_a_file_and_goes_on_when_allowed() {
    let lab = lab(&[]);
    lab.recipe("cut-over", CUT_OVER);
    let folder = lab.clips.display().to_string();
    let cuts = |lab: &Lab| lab.calls().iter().filter(|(tool, _)| tool == "cut").count();

    // The first file is cut; the second would write over its result: the step waits.
    let run = lab.start("cut-over", &[("folder", &folder)]).summary.id;
    let info = lab.when(&run, "waits for an approval", |info| info.summary.state == TaskState::WaitingApproval);
    let cut = step(&info, "cut");
    assert_eq!(cut.state, RecipeStepState::WaitingApproval, "{cut:?}");
    let [task] = cut.tasks.as_slice() else { panic!("one task for the step: {cut:?}") };
    let [ask] = lab.waiting().try_into().unwrap();
    // About the tool (the step has no app), in the task of the step, with the run named.
    assert_eq!((ask.task_id.as_str(), &ask.subject, ask.action.as_str()), (task.as_str(), &Subject::tool("media_run"), "cut.overwrite"));
    assert_eq!(ask.subject.app(), None);
    let reason = ask.reason.as_deref().unwrap();
    assert!(reason.starts_with("media tool `cut`: it would write over the existing file "), "{reason}");
    assert!(reason.ends_with(&format!("same.mp4 (recipe \"Cut over\", step `cut`, run {run})")), "{reason}");
    assert_eq!(lab.task(task).summary.state, TaskState::WaitingApproval);
    assert_eq!(cuts(&lab), 1, "the second cut has not started");

    // Allowed: the call goes on, and the step and the run end well.
    let decided: ApprovalInfo = lab.c.call("approvals.decide", &json!({"id": ask.id, "decision": ApprovalDecision::Approved})).unwrap();
    assert_eq!(decided.decision, Some(ApprovalDecision::Approved));
    let info = lab.ended(&run);
    let cut = step(&info, "cut");
    assert_eq!((info.summary.state, cut.state, cut.error.as_deref()), (TaskState::Done, RecipeStepState::Done, None), "{info:?}");
    assert_eq!(cuts(&lab), 2);
    assert_eq!(names(&cut.files), ["same.mp4"]);
    assert!(lab.waiting().is_empty());

    // Refused: that call is not made and the step says what was asked; the first file is cut.
    let run = lab.start("cut-over", &[("folder", &folder)]).summary.id;
    lab.when(&run, "waits for an approval", |info| info.summary.state == TaskState::WaitingApproval);
    let [ask] = lab.waiting().try_into().unwrap();
    assert!(ask.reason.as_deref().unwrap().ends_with(&format!("(recipe \"Cut over\", step `cut`, run {run})")), "{ask:?}");
    let _: ApprovalInfo = lab.c.call("approvals.decide", &json!({"id": ask.id, "decision": ApprovalDecision::Denied})).unwrap();
    let info = lab.ended(&run);
    let cut = step(&info, "cut");
    assert_eq!((info.summary.state, cut.state), (TaskState::Failed, RecipeStepState::Failed), "{info:?}");
    let why = cut.error.as_deref().unwrap();
    assert!(why.starts_with("My clip 2.mp4: Not allowed by the user (media tool `cut`: it would write over the existing file "), "{why}");
    assert!(why.ends_with(&format!("same.mp4; request #{}). It was NOT done.", ask.id)), "{why}");
    assert_eq!(cuts(&lab), 3, "only the first file of the second run was cut");
    assert_eq!(names(&cut.files), ["same.mp4"]);
}

/// An agent step names its skills, template, model, effort and material, and its agent gets
/// them; a skill or a template that does not exist is said before the run starts.
#[test]
fn an_agent_step_gets_what_it_names() {
    let lab = lab(&[]);
    let recipe = r#"
name = "Choose"

[vars.video]
type = "file"

[[steps]]
id = "choose"
kind = "agent"
apps = ["filmcraft"]
permission = "read"
skills = ["shorts-cutdowns"]
template = "spec-hero-reveal"
model = "opus"
effort = "high"
folders = ["{{vars.video}}"]
prompt = "Choose the best moment of {{vars.video}}."
"#;
    lab.recipe("choose", recipe);
    let video = lab.clips.join("My clip 1.mp4").display().to_string();
    let dry = lab.s.ok(&["recipe", "run", "choose", "--var", &format!("video={video}"), "--dry-run"]);
    let with = format!("with: skills shorts-cutdowns · template spec-hero-reveal · model opus · effort high · material {video}");
    assert!(dry.contains(&with), "{dry}");

    let info = lab.run("choose", &[("video", &video)]);
    assert_eq!(info.summary.state, TaskState::Done, "{info:?}");
    let task = lab.task(&step(&info, "choose").tasks[0]);
    assert_eq!((task.model.as_deref(), task.effort.as_deref()), (Some("opus"), Some("high")));
    assert_eq!(task.folders, std::slice::from_ref(&video));
    assert_eq!(task.summary.template.as_deref(), Some("spec-hero-reveal"));
    // The step's skills are the agent's choice: the one it names and what that one relies on,
    // not the default ones of FilmCraft.
    let skills = PathBuf::from(&task.workdir).join(".claude/skills");
    assert!(skills.join("shorts-cutdowns/SKILL.md").is_file(), "{:?}", std::fs::read_dir(&skills).map(|d| d.count()));
    assert!(!skills.join("talking-head-edit").exists() && !skills.join("craftcrew-basics").exists(), "only what the step chose");
    // The template's own skills come with it.
    let template: Value = lab.c.call("templates.get", &json!({"id": "spec-hero-reveal"})).unwrap();
    for skill in template["skills"].as_array().unwrap() {
        assert!(skills.join(skill.as_str().unwrap()).join("SKILL.md").is_file(), "{skill}");
    }

    for (wrong, why) in
        [("skills = [\"shorts-cutdowns\"]", "skills = [\"shorts-cutdown\"]"), ("template = \"spec-hero-reveal\"", "template = \"no-such\"")]
    {
        let source = recipe.replace(wrong, why);
        let refused = lab.c.call::<_, RecipeRunInfo>("recipes.run", &json!({"source": source, "vars": {"video": video}})).unwrap_err().to_string();
        assert!(refused.contains("Step `choose`: no "), "{refused}");
    }
}

/// The three built-in recipes for media flows are listed with their typed variables and can be
/// dry-run: each tool step shows the command it would run.
#[test]
fn the_media_recipes_are_listed_and_dry_run() {
    let lab = lab(&[]);
    let list: Vec<Value> = lab.c.call("recipes.list", &json!(null)).unwrap();
    let entry = |key: &str| list.iter().find(|e| e["key"] == key).unwrap_or_else(|| panic!("{key} is not listed")).clone();
    for key in ["captions-and-loudness", "folder-to-contact-sheet", "video-to-shorts"] {
        assert_eq!(entry(key)["errors"], json!([]), "{key}");
    }
    let shorts = entry("video-to-shorts");
    let var = |name: &str| shorts["vars"].as_array().unwrap().iter().find(|v| v["name"] == name).unwrap().clone();
    assert_eq!((var("video")["kind"].as_str(), var("platform")["kind"].as_str()), (Some("file"), Some("choice")));
    assert_eq!(var("platform")["choices"], json!(["shorts", "reels", "tiktok"]));
    assert_eq!(var("count")["kind"], "text");
    assert_eq!(shorts["apps"], json!(["filmcraft"]), "only the choice needs an app");
    assert_eq!(entry("captions-and-loudness")["apps"], json!([]));

    let folder = format!("folder={}", lab.clips.display());
    let clip = lab.clips.join("My clip 1.mp4").display().to_string();
    let dry = lab.s.ok(&["recipe", "run", "captions-and-loudness", "--var", &folder, "--dry-run"]);
    let caption = json!({"input": clip, "output": "My clip 1_captioned.mp4", "transcribe": true});
    assert!(dry.contains(&format!("tool: media_run caption {caption}")), "{dry}");
    assert!(dry.contains("tool: media_run loudness {\"input\":\"‹each file of ‹folder of step captions›/*_captioned.mp4›\",\"lufs\":-14,"), "{dry}");
    let dry = lab.s.ok(&["recipe", "run", "folder-to-contact-sheet", "--var", &folder, "--var", "tiles=3x2", "--dry-run"]);
    let look = json!({"input": clip, "output": "My clip 1_sheet.png", "tiles": "3x2"});
    assert!(
        dry.contains(&format!("tool: media_run look {look}")) && dry.contains("tool: image_info {\"paths\":[\"‹folder of step sheets›\"]}"),
        "{dry}"
    );
    let dry = lab.s.ok(&["recipe", "run", "video-to-shorts", "--var", &format!("video={clip}"), "--var", "platform=reels", "--dry-run"]);
    assert!(dry.contains(&format!("tool: media_run scenes {}", json!({"highlights": 3, "input": clip}))), "{dry}");
    assert!(dry.contains("2. choose · agent (after: scenes)") && dry.contains("with: skills shorts-cutdowns · material "), "{dry}");
    assert!(dry.contains("mode: Read only (recipe step)"), "{dry}");
    assert!(dry.contains("\"segments\":\"‹output of step choose›\"") && dry.contains("\"preset\":\"reels\""), "{dry}");
    assert!(dry.contains("5. captions · tool (after: export)\n   skipped: `when` does not hold (\"no\" == \"yes\")"), "{dry}");
    assert!(lab.calls().is_empty(), "a dry run calls nothing");

    // One of them for real (the stand-in server has its tools): a sheet for each video, then
    // their sizes; the run is followed to its end from the command line.
    let out = lab.s.ok(&["recipe", "run", "folder-to-contact-sheet", "--var", &folder]);
    assert!(out.contains("done"), "{out}");
    let runs: Vec<Value> = lab.c.call("recipes.runs", &json!({})).unwrap();
    let info: RecipeRunInfo = lab.c.call("recipes.get", &json!({"id": runs[0]["id"]})).unwrap();
    assert_eq!(info.summary.state, TaskState::Done, "{info:?}");
    assert_eq!(names(&step(&info, "sheets").files), ["My clip 1_sheet.png", "My clip 2_sheet.png"]);
    let list = step(&info, "list").output.clone().unwrap();
    assert!(list.contains("My clip 1_sheet.png") && list.contains("My clip 2_sheet.png") && list.contains("\"width\""), "{list}");
    assert_eq!(lab.calls().iter().map(|(tool, a)| (tool.as_str(), a["tiles"].as_str())).collect::<Vec<_>>(), [("look", Some("4x3")); 2]);
}
