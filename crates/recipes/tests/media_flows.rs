//! Recipes for media flows: a step that calls a tool without an app or AI, a loop over the
//! files of a folder, a condition, typed variables, and what an agent step may choose.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use craftcrew_proto::CraftApp;
use craftcrew_recipes::resolve::{Env, Passed, foreach_values, instances, parse_when, path_vars, placeholders, resolve_vars, when_holds};
use craftcrew_recipes::{FilesOf, Foreach, OnFail, Recipe, StepKind, VarKind, check, load};
use serde_json::json;

fn messages(text: &str) -> Vec<String> {
    check(text, None).errors.iter().map(|p| p.message.clone()).collect()
}

fn read(text: &str) -> Recipe {
    load(text, None).unwrap_or_else(|e| panic!("{:?}", e.iter().map(ToString::to_string).collect::<Vec<_>>())).0
}

fn vars(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

const CLIPS: &str = r#"
name = "clips"

[vars.folder]
type = "folder"

[vars.language]
default = ""

[[steps]]
id = "captions"
kind = "tool"
tool = "media_run"
run = "caption"
foreach = { files = "{{vars.folder}}/*.mp4" }
arguments = { input = "{{item}}", transcribe = true, language = "{{vars.language}}", output = "{{item.stem}}_{{index}}.mp4", note = "of {{item.name}}" }

[[steps]]
id = "loud"
kind = "tool"
tool = "media_run"
run = "loudness"
needs = ["captions"]
foreach = "{{steps.captions.files}}"
arguments = { input = "{{item}}", lufs = "-14" }

[[steps]]
id = "sizes"
kind = "tool"
tool = "image_info"
needs = ["captions"]
when = "{{vars.language}} != ''"
arguments = { paths = ["{{steps.captions.folder}}"] }
"#;

/// A folder with a file named `My clip 1.mp4` gives one instance for each file: the space in
/// the name does not cut it into three.
#[test]
fn a_loop_over_files_runs_once_for_each_file() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("Summer clips");
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["My clip 1.mp4", "My clip 2.mp4", "notes.txt"] {
        std::fs::write(folder.join(name), "x").unwrap();
    }
    let r = read(CLIPS);
    assert_eq!(r.steps[0].kind, StepKind::Tool);
    assert_eq!(r.steps[0].foreach, Some(Foreach::Files(FilesOf { files: "{{vars.folder}}/*.mp4".into() })));
    let given = vars(&[("folder", &folder.display().to_string())]);
    let values = resolve_vars(&r, &given).unwrap();
    assert_eq!(path_vars(&r, &values).unwrap(), [folder.display().to_string()]);
    let (passed, installed) = (BTreeMap::new(), BTreeSet::<CraftApp>::new());
    let env = Env { vars: &values, passed: &passed, installed: &installed, workspace: "/w" };

    let list = instances(&r.steps[0], &env).unwrap();
    let clip = |n: usize| folder.join(format!("My clip {n}.mp4")).display().to_string();
    assert_eq!(list.iter().map(|i| i.item.clone().unwrap()).collect::<Vec<_>>(), [clip(1), clip(2)]);
    // The call as the hub takes it. The language was left empty: the argument is left out.
    let (tool, arguments) = list[0].call();
    assert_eq!(tool, "media_run");
    assert_eq!(
        arguments,
        json!({"tool": "caption", "arguments": {"input": clip(1), "transcribe": true, "output": "My clip 1_1.mp4", "note": "of My clip 1.mp4"}})
    );
    assert_eq!(list[1].arguments["output"], "My clip 2_2.mp4");
    assert!(list[0].apps.is_empty(), "a tool works in no app");
    assert!(list[0].call_text().starts_with("media_run caption {"), "{}", list[0].call_text());
    // Given, the argument is there.
    let spoken = resolve_vars(&r, &vars(&[("folder", &folder.display().to_string()), ("language", "bs")])).unwrap();
    let env_spoken = Env { vars: &spoken, ..env };
    assert_eq!(instances(&r.steps[0], &env_spoken).unwrap()[0].arguments["language"], "bs");

    // What a step passed on is one value a line: the same file name stays one value.
    let made = Passed { output: String::new(), files: vec![clip(1), clip(2)], folder: "/w/tasks/abc".into() };
    let passed: BTreeMap<String, Passed> = [("captions".to_owned(), made)].into();
    let after = Env { passed: &passed, ..env };
    assert_eq!(foreach_values(&r.steps[1], &after).unwrap().unwrap(), [clip(1), clip(2)]);
    let loud = instances(&r.steps[1], &after).unwrap();
    assert_eq!(loud[0].arguments, json!({"input": clip(1), "lufs": "-14"}).as_object().unwrap().clone());
    // `image_info` takes its arguments as they are, and the step's folder.
    let sizes = instances(&r.steps[2], &after).unwrap();
    assert_eq!(sizes[0].call(), ("image_info".to_owned(), json!({"paths": ["/w/tasks/abc"]})));

    // A folder with nothing that fits gives no instance (the step is skipped by the runner).
    std::fs::remove_file(folder.join("My clip 1.mp4")).unwrap();
    std::fs::remove_file(folder.join("My clip 2.mp4")).unwrap();
    assert!(instances(&r.steps[0], &env).unwrap().is_empty());
    // A dry run has no files of an earlier step yet: one instance stands for them.
    let words = placeholders(&r);
    let dry = Env { passed: &words, ..env };
    let list = instances(&r.steps[1], &dry).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].arguments["input"], "‹files of step captions›");
    let later = read(&CLIPS.replace("foreach = \"{{steps.captions.files}}\"", "foreach = { files = \"{{steps.captions.folder}}/*.mp4\" }"));
    let list = instances(&later.steps[1], &dry).unwrap();
    assert_eq!(list[0].item.as_deref(), Some("‹each file of ‹folder of step captions›/*.mp4›"));
}

#[test]
fn a_condition_is_two_texts_compared() {
    let r = read(CLIPS);
    let (passed, installed) = (placeholders(&r), BTreeSet::<CraftApp>::new());
    let holds = |language: &str| {
        let values = vars(&[("folder", "/clips"), ("language", language)]);
        when_holds(&r.steps[2], &Env { vars: &values, passed: &passed, installed: &installed, workspace: "/w" }).unwrap()
    };
    assert_eq!(holds(""), Some((false, "\"\" != \"\"".to_owned())));
    assert_eq!(holds("  "), Some((false, "\"\" != \"\"".to_owned())), "the space around a side is left out");
    assert_eq!(holds("bs"), Some((true, "\"bs\" != \"\"".to_owned())));
    let values = vars(&[("folder", "/clips"), ("language", "")]);
    let env = Env { vars: &values, passed: &passed, installed: &installed, workspace: "/w" };
    assert_eq!(when_holds(&r.steps[0], &env).unwrap(), None, "a step without `when` always runs");

    // Both ways of writing a side, and both comparisons.
    let w = parse_when("{{vars.captions}} == 'yes'").unwrap();
    assert_eq!((w.left.as_str(), w.equal, w.right.as_str()), ("{{vars.captions}}", true, "yes"));
    let w = parse_when("\"a == b\" != plain text").unwrap();
    assert_eq!((w.left.as_str(), w.equal, w.right.as_str()), ("a == b", false, "plain text"));
    assert!(parse_when("{{vars.x}}").unwrap_err().contains("has no `==` or `!=`"));
    assert!(parse_when("a == b == c").unwrap_err().contains("is one comparison"));

    // In a recipe: said where it is, and what it may not use.
    let bad = CLIPS.replace("when = \"{{vars.language}} != ''\"", "when = \"{{vars.language}}\"");
    assert!(messages(&bad).iter().any(|m| m.starts_with("Step `sizes`: `when` has no `==` or `!=`")), "{:?}", messages(&bad));
    let each = CLIPS.replace("lufs = \"-14\" }", "lufs = \"-14\" }\nwhen = \"{{item}} != ''\"");
    assert!(
        messages(&each).contains(&"Step `loud`: `{{item}}` cannot be used in `when`, which is decided once for the whole step".to_owned()),
        "{:?}",
        messages(&each)
    );
    let stranger = CLIPS.replace("when = \"{{vars.language}} != ''\"", "when = \"{{steps.loud.output}} != ''\"");
    assert!(messages(&stranger).iter().any(|m| m.contains("but does not depend on it (add `loud` to `needs`)")), "{:?}", messages(&stranger));
}

#[test]
fn what_a_tool_step_needs() {
    let step = |body: &str| format!("name = \"r\"\n[[steps]]\nid = \"t\"\nkind = \"tool\"\n{body}\n");
    assert_eq!(messages(&step("")), ["Step `t` (tool) has no `tool`: the tool to call: `media_run` or `image_info`"]);
    assert_eq!(messages(&step("tool = \"media_run\"")), ["Step `t` (tool) has no `run`: the media tool, e.g. `probe`, `cut` or `export`"]);
    assert_eq!(messages(&step("tool = \"narrate\"")), ["Step `t`: a tool step calls `media_run` or `image_info`, not `narrate`"]);
    assert_eq!(messages(&step("tool = \"image_info\"")), ["Step `t` (tool) has no `arguments`: `{ paths = [...] }`: the image files or folders"]);
    assert_eq!(
        messages(&step("tool = \"image_info\"\nrun = \"probe\"\narguments = { paths = [\"/a\"] }")),
        ["Step `t`: `run` names a media tool and goes with `tool = \"media_run\"`, not with `image_info`"]
    );
    assert_eq!(
        messages(&step("tool = \"media_run\"\nrun = \"probe\"\nforeach = [\"filmcraft\"]")),
        ["Step `t` is a tool step, which works in no app: its `foreach` is over values or files, not apps"]
    );
    assert_eq!(
        messages(&step("tool = \"media_run\"\nrun = \"probe\"\napps = [\"filmcraft\"]")),
        ["Field `apps` does not apply to step `t` of kind `tool` (it belongs to a step of kind `agent`)"]
    );
    // A field of a tool step on another kind.
    let app = "name = \"r\"\n[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\nrun = \"probe\"\n";
    assert_eq!(messages(app), ["Field `run` does not apply to step `a` of kind `app` (it belongs to a step of kind `tool`)"]);
    // Templates are checked in the arguments like anywhere else.
    assert_eq!(
        messages(&step("tool = \"media_run\"\nrun = \"probe\"\narguments = { inputs = [\"{{item.name}}\"] }")),
        ["Step `t` uses `{{item.name}}`, but has no `foreach`"]
    );
    assert!(check(&step("tool = \"media_run\"\nrun = \"probe\"\narguments = { inputs = [\"/a.mp4\"] }\nfolders = [\"/a.mp4\"]"), None).is_ok());
    let wrong = step("tool = \"media_run\"\nrun = \"probe\"\nforeach = { folder = \"/a\" }");
    assert!(messages(&wrong).iter().any(|m| m.contains("the files of a folder ({ files = \"{{vars.folder}}/*.mp4\" })")), "{:?}", messages(&wrong));
}

#[test]
fn variables_have_types() {
    let text =
        |vars: &str| format!("name = \"r\"\n{vars}\n[[steps]]\nid = \"a\"\nkind = \"agent\"\napps = [\"filmcraft\"]\nprompt = \"{{{{vars.v}}}}\"\n");
    let r = read(&text("[vars.v]\ntype = \"choice\"\nchoices = [\"shorts\", \"reels\"]\ndefault = \"shorts\""));
    assert_eq!((r.vars["v"].kind, r.vars["v"].choices.len()), (VarKind::Choice, 2));
    assert_eq!(resolve_vars(&r, &BTreeMap::new()).unwrap(), vars(&[("v", "shorts")]));
    assert_eq!(resolve_vars(&r, &vars(&[("v", " reels ")])).unwrap(), vars(&[("v", "reels")]));
    assert_eq!(resolve_vars(&r, &vars(&[("v", "tv")])).unwrap_err(), "The variable `v` is one of shorts, reels, not \"tv\"");
    assert_eq!(read(&text("[vars.v]")).vars["v"].kind, VarKind::Text, "text when nothing is said");
    assert_eq!(
        messages(&text("[vars.v]\ntype = \"choice\"")),
        ["The variable `v` is a choice without `choices` (e.g. `choices = [\"shorts\", \"reels\"]`)"]
    );
    assert_eq!(
        messages(&text("[vars.v]\ntype = \"choice\"\nchoices = [\"a\"]\ndefault = \"b\"")),
        ["The default of the variable `v`, \"b\", is not one of its choices (a)"]
    );
    assert_eq!(
        messages(&text("[vars.v]\ntype = \"file\"\nchoices = [\"a\"]")),
        ["The variable `v` has `choices`, but its type is `file`, not `choice`"]
    );
    assert!(
        messages(&text("[vars.v]\ntype = \"path\"")).iter().any(|m| m.contains("unknown value `path`")),
        "{:?}",
        messages(&text("[vars.v]\ntype = \"path\""))
    );

    // A file and a folder are whole paths of something that is there.
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("My clip 1.mp4");
    std::fs::write(&file, "x").unwrap();
    let r = read(&text("[vars.v]\ntype = \"file\"\n[vars.dir]\ntype = \"folder\"\ndefault = \"\"").replace("{{vars.v}}", "{{vars.v}} {{vars.dir}}"));
    let paths = |v: &str, dir: &str| path_vars(&r, &vars(&[("v", v), ("dir", dir)]));
    assert_eq!(paths(&file.display().to_string(), "").unwrap(), [file.display().to_string()], "one left empty is not checked");
    assert_eq!(paths("clip.mp4", "").unwrap_err(), "The variable `v` is a file: give its whole path, not \"clip.mp4\"");
    let gone = tmp.path().join("gone.mp4").display().to_string();
    assert_eq!(paths(&gone, "").unwrap_err(), format!("The variable `v` is a file, and {gone} is not there"));
    let dir = tmp.path().display().to_string();
    assert_eq!(paths(&dir, "").unwrap_err(), format!("The variable `v` is a file, and {dir} is not a file"));
    assert_eq!(paths(&file.display().to_string(), &dir).unwrap().len(), 2);
}

#[test]
fn an_agent_step_chooses_its_skills_template_model_effort_and_material() {
    let text = "name = \"r\"\n[vars.video]\ntype = \"file\"\n[[steps]]\nid = \"choose\"\nkind = \"agent\"\napps = [\"filmcraft\"]\nprompt = \"Choose\"\n\
                skills = [\"shorts-cutdowns\", \"captions\"]\ntemplate = \"social-video\"\nmodel = \"opus\"\neffort = \"high\"\nfolders = [\"{{vars.video}}\", \"\"]\n";
    let r = read(text);
    let s = &r.steps[0];
    assert_eq!(s.skills, ["shorts-cutdowns", "captions"]);
    assert_eq!((s.template.as_deref(), s.model.as_deref(), s.effort.as_deref()), (Some("social-video"), Some("opus"), Some("high")));
    let values = vars(&[("video", "/clips/My clip 1.mp4")]);
    let (passed, installed) = (BTreeMap::new(), [CraftApp::FilmCraft].into());
    let list = instances(s, &Env { vars: &values, passed: &passed, installed: &installed, workspace: "/w" }).unwrap();
    assert_eq!(list[0].folders, ["/clips/My clip 1.mp4"], "filled in, an empty one left out");
    // They are an agent step's: on another kind each is an error.
    let app =
        "name = \"r\"\n[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\nskills = [\"captions\"]\nmodel = \"opus\"\n";
    assert_eq!(
        messages(app),
        [
            "Field `skills` does not apply to step `a` of kind `app` (it belongs to a step of kind `agent`)",
            "Field `model` does not apply to step `a` of kind `app` (it belongs to a step of kind `agent`)"
        ]
    );
}

/// The three recipes for media flows: tool steps for the mechanical work, and in the shorts one
/// agent step for the choice.
#[test]
fn the_media_recipes_are_tool_steps_around_one_choice() {
    let read_builtin = |file: &str| {
        let (_, source) =
            craftcrew_recipes::catalog::BUILTIN.iter().find(|(name, _)| *name == file).unwrap_or_else(|| panic!("{file} is not built in"));
        let c = check(source, None);
        assert!(c.is_ok() && c.warnings.is_empty(), "{file}: {:?} {:?}", c.errors, c.warnings);
        c.recipe.unwrap()
    };
    let kinds = |r: &Recipe| r.steps.iter().map(|s| (s.id.clone(), s.kind)).collect::<Vec<_>>();
    let tool = |id: &str| (id.to_owned(), StepKind::Tool);

    let captions = read_builtin("captions-and-loudness.toml");
    assert_eq!(kinds(&captions), [tool("captions"), tool("loudness")]);
    assert_eq!(captions.vars["folder"].kind, VarKind::Folder);
    assert!(matches!(&captions.steps[0].foreach, Some(Foreach::Files(of)) if of.files.starts_with("{{vars.folder}}/")));
    assert_eq!((captions.steps[0].run.as_deref(), captions.steps[1].run.as_deref()), (Some("caption"), Some("loudness")));
    assert_eq!(captions.steps[0].on_fail, OnFail::Continue, "one video without speech does not stop the others");

    let sheets = read_builtin("folder-to-contact-sheet.toml");
    assert_eq!(kinds(&sheets), [tool("sheets"), tool("list")]);
    assert_eq!((sheets.steps[0].run.as_deref(), sheets.steps[1].tool.as_deref()), (Some("look"), Some("image_info")));

    let shorts = read_builtin("video-to-shorts.toml");
    assert_eq!(kinds(&shorts), [tool("scenes"), ("choose".to_owned(), StepKind::Agent), tool("cut"), tool("export"), tool("captions")]);
    assert_eq!(shorts.vars["video"].kind, VarKind::File);
    assert_eq!(shorts.vars["platform"].choices, ["shorts", "reels", "tiktok"]);
    let choose = &shorts.steps[1];
    assert_eq!(choose.skills, ["shorts-cutdowns"]);
    assert_eq!(choose.permission, Some(craftcrew_proto::PermissionMode::Read), "the agent chooses; it changes nothing");
    assert_eq!(shorts.steps[2].foreach, Some(Foreach::Values("{{steps.choose.output}}".into())));
    assert_eq!(shorts.steps[4].when.as_deref(), Some("{{vars.captions}} == 'yes'"));
    // Every tool step names a tool a recipe may call, and writes into its own folder: no
    // output is a whole path.
    for r in [&captions, &sheets, &shorts] {
        for s in r.steps.iter().filter(|s| s.kind == StepKind::Tool) {
            assert!(craftcrew_recipes::STEP_TOOLS.contains(&s.tool.as_deref().unwrap()), "{}: {}", r.name, s.id);
            if let Some(output) = s.arguments.as_ref().and_then(|a| a.get("output")).and_then(|o| o.as_str()) {
                assert!(!output.starts_with('/') && !output.starts_with("{{vars."), "{}: {}: {output}", r.name, s.id);
            }
        }
    }
}
