//! Recipes as users write them: what is accepted, what is an error (with line and column), what
//! is only a warning on this Mac, and the JSON Schema for editors.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TransferAs};
use craftcrew_recipes::{Foreach, OnFail, Problem, StepKind, check, foreach_apps, load, schema_json, skips};

/// The sketch's "RAW to PDF", with every kind of step.
const RAW_TO_PDF: &str = r#"#:schema ./schema.json
name = "RAW to PDF"
description = "Develop the RAW in LightCraft, retouch it in PhotoCraft, lay it out in DesignCraft."
permission = "standard"

[vars.photo]
description = "RAW photo"

[vars.title]
default = "Sarajevo Jazz"

[[steps]]
id = "develop"
kind = "agent"
apps = ["lightcraft"]
prompt = "Develop {{vars.photo}} and export a JPG to the exchange folder."

[[steps]]
id = "to-photocraft"
kind = "transfer"
from = "lightcraft"
to = "photocraft"
format = "jpg"
as = "open"
needs = ["develop"]

[[steps]]
id = "retouch"
kind = "agent"
apps = ["photocraft"]
agent = "codex"
permission = "dangerous"
needs = ["to-photocraft"]
on_fail = "continue"
prompt = """
Retouch the photo from {{steps.develop.files}}.
The previous step said: {{steps.develop.output}}"""

[[steps]]
id = "layout"
kind = "agent"
apps = ["designcraft", "photocraft"]
mode = "single"
needs = ["retouch"]
prompt = "Make a page titled {{vars.title}} with the photo and export a PDF."

[[steps]]
id = "screenshots"
kind = "app"
foreach = "installed"
command = "ui.screenshot"
params = { path = "~/CraftCrew/exchange/{{app}}.png", focus = false }
needs = ["layout"]
"#;

fn installed(apps: &[CraftApp]) -> BTreeSet<CraftApp> {
    apps.iter().copied().collect()
}

fn messages(problems: &[Problem]) -> Vec<String> {
    problems.iter().map(ToString::to_string).collect()
}

/// The one error of `text`.
fn error(text: &str) -> Problem {
    let c = check(text, None);
    assert_eq!(c.errors.len(), 1, "{:?}", messages(&c.errors));
    c.errors.into_iter().next().unwrap()
}

/// A recipe of `steps` (TOML after the header).
fn recipe(steps: &str) -> String {
    format!("name = \"r\"\n{steps}")
}

#[test]
fn a_whole_recipe_reads() {
    let (r, warnings) = load(RAW_TO_PDF, None).unwrap_or_else(|e| panic!("{:?}", messages(&e)));
    assert!(warnings.is_empty(), "{:?}", messages(&warnings));
    assert_eq!((r.name.as_str(), r.permission, r.steps.len()), ("RAW to PDF", Some(PermissionMode::Standard), 5));
    assert_eq!(r.vars["title"].default.as_deref(), Some("Sarajevo Jazz"));
    assert_eq!(r.vars["photo"].default, None);
    let [develop, to_photocraft, retouch, layout, screenshots] = r.steps.as_slice() else { panic!() };
    assert_eq!((develop.kind, develop.apps.as_slice()), (StepKind::Agent, ["lightcraft".to_owned()].as_slice()));
    assert_eq!((to_photocraft.kind, to_photocraft.as_, to_photocraft.format.as_deref()), (StepKind::Transfer, Some(TransferAs::Open), Some("jpg")));
    // A step of its own mode: Dangerously skip permissions.
    assert_eq!((retouch.permission, retouch.agent, retouch.on_fail), (Some(PermissionMode::Dangerous), Some(AgentKind::Codex), OnFail::Continue));
    assert_eq!((layout.mode, layout.on_fail), (Some(RunMode::Single), OnFail::Stop));
    assert_eq!(screenshots.foreach, Some(Foreach::Every(craftcrew_recipes::model::Installed::Installed)));
    assert_eq!(screenshots.params.as_ref().unwrap()["focus"], false);
    // Written back, it reads the same.
    let again: craftcrew_recipes::Recipe = toml::from_str(&toml::to_string(&r).unwrap()).unwrap();
    assert_eq!(again, r);
}

#[test]
fn apps_not_installed_are_warnings_and_their_steps_are_skipped() {
    let mac = installed(&[CraftApp::VectorCraft, CraftApp::PhotoCraft]);
    let c = check(RAW_TO_PDF, Some(&mac));
    assert!(c.is_ok(), "{:?}", messages(&c.errors));
    assert_eq!(
        messages(&c.warnings),
        [
            "line 15, column 8: Step `develop`: LightCraft is not installed, so the step is skipped",
            "line 21, column 8: Step `to-photocraft`: LightCraft is not installed, so the step is skipped",
            "line 42, column 8: Step `layout`: DesignCraft is not installed, so the step is skipped",
        ]
    );
    assert_eq!(c.warnings[0].step.as_deref(), Some("develop"));
    // `foreach = "installed"` runs for what is installed; with nothing installed it is skipped,
    // a warning, not an error.
    let r = c.recipe.unwrap();
    let screenshots = &r.steps[4];
    assert_eq!(foreach_apps(screenshots, &mac), Some(vec![CraftApp::VectorCraft, CraftApp::PhotoCraft]));
    let none = check(RAW_TO_PDF, Some(&BTreeSet::new()));
    assert!(none.is_ok());
    assert!(
        messages(&none.warnings).contains(
            &"line 50, column 11: Step `screenshots`: `foreach = \"installed\"`, but no app is installed, so the step is skipped".to_owned()
        )
    );
    // A list: the missing ones are skipped, all missing skips the step.
    let list = recipe("[[steps]]\nid = \"export\"\nkind = \"app\"\nforeach = [\"vectorcraft\", \"filmcraft\"]\ncommand = \"file.export\"\n");
    let c = check(&list, Some(&mac));
    assert!(c.is_ok());
    assert_eq!(messages(&c.warnings), ["line 5, column 11: Step `export`: not installed (FilmCraft), so it is skipped for those apps"]);
    let step = &c.recipe.unwrap().steps[0];
    assert_eq!(foreach_apps(step, &mac), Some(vec![CraftApp::VectorCraft]));
    let skipped = skips(step, &installed(&[CraftApp::PhotoCraft]));
    assert!(skipped[0].whole && skipped[0].message.contains("none of the apps in `foreach`"), "{skipped:?}");
    let empty = check(&recipe("[[steps]]\nid = \"x\"\nkind = \"app\"\nforeach = []\ncommand = \"file.new\"\n"), None);
    assert!(empty.is_ok() && empty.warnings[0].message.contains("`foreach` is empty"));
}

#[test]
fn a_missing_step_and_a_circle_are_errors() {
    let missing = recipe("[[steps]]\nid = \"retouch\"\nkind = \"agent\"\napps = [\"photocraft\"]\nprompt = \"x\"\nneeds = [\"develop\"]\n");
    assert_eq!(error(&missing).to_string(), "line 7, column 10: Step `retouch` depends on a step that does not exist, `develop`");
    assert_eq!(error(&missing).step.as_deref(), Some("retouch"));
    assert!(load(&missing, None).is_err());

    let step = |id: &str, need: &str| {
        format!("[[steps]]\nid = \"{id}\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"file.new\"\nneeds = [\"{need}\"]\n")
    };
    let circle = recipe(&format!("{}{}{}", step("a", "c"), step("b", "a"), step("c", "b")));
    assert_eq!(error(&circle).to_string(), "line 7, column 9: The steps form a cycle in `needs`: `a` → `c` → `b` → `a`");
    assert_eq!(error(&recipe(&step("a", "a"))).message, "Step `a` depends on itself");
    // A diamond is no circle.
    let diamond = recipe(&format!(
        "{}{}{}{}",
        step("a", "a").replace("needs = [\"a\"]\n", ""),
        step("b", "a"),
        step("c", "a"),
        step("d", "b").replace("needs = [\"b\"]", "needs = [\"b\", \"c\"]")
    ));
    assert!(check(&diamond, None).is_ok(), "{:?}", messages(&check(&diamond, None).errors));
}

#[test]
fn syntax_and_shape_errors_say_where() {
    let e = error("name = \"r\"\n[[steps]]\nid = \"a\nkind = \"agent\"\n");
    assert!(e.message.starts_with("TOML is not valid") && e.line == Some(3), "{e}");
    let e = error(&recipe("[[steps]]\nid = \"a\"\nkind = \"agnt\"\n"));
    assert_eq!((e.line, e.column), (Some(4), Some(8)));
    assert!(e.message.starts_with("unknown value `agnt`; allowed: `agent`, `app`"), "{e}");
    let e = error(&recipe("[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncomand = \"file.new\"\n"));
    assert_eq!((e.line, e.column), (Some(6), Some(1)), "{e}");
    assert!(e.message.starts_with("unknown field `comand`; allowed fields:"), "{e}");
    let e = error(&recipe("permission = \"risky\"\n[[steps]]\nid = \"a\"\nkind = \"app\"\n"));
    assert!(e.message.contains("unknown value \"risky\" for permission mode") && e.line == Some(2), "{e}");
    let e = error("name = \"r\"\n");
    assert_eq!(e.message, "missing field `steps`");
    let e = error(&recipe("[[steps]]\nid = \"a\"\nkind = \"app\"\nforeach = 3\ncommand = \"x\"\n"));
    assert!(e.message.contains("`foreach` is a list of apps") && e.line == Some(5), "{e}");
    let c = check("name = \"\"\nsteps = []\n", None);
    assert_eq!(messages(&c.errors), ["line 1, column 8: The recipe has no name (`name`)", "line 2, column 9: The recipe has no steps (`[[steps]]`)"]);
}

#[test]
fn what_each_kind_needs_and_allows() {
    let c = check(&recipe("[[steps]]\nid = \"a\"\nkind = \"agent\"\ncommand = \"file.new\"\n"), None);
    assert_eq!(
        messages(&c.errors),
        [
            "line 5, column 11: Field `command` does not apply to step `a` of kind `agent` (it belongs to a step of kind `app`)",
            "line 2, column 1: Step `a` (agent) has no `prompt`: what the agent should do",
            "line 2, column 1: Step `a` (agent) has no `apps`: the agent's apps, or `foreach`",
        ]
    );
    let c = check(&recipe("[[steps]]\nid = \"t\"\nkind = \"transfer\"\nfrom = \"photocraft\"\n"), None);
    assert_eq!(c.errors.len(), 2, "to and format: {:?}", messages(&c.errors));
    let c = check(&recipe("[[steps]]\nid = \"a b\"\nkind = \"app\"\napp = \"vektorkraft\"\ncommand = \"x\"\n"), None);
    assert_eq!(
        messages(&c.errors),
        [
            "line 3, column 6: The step id `a b` may only have letters, digits, `_` and `-`".to_owned(),
            format!("line 5, column 7: Unknown app `vektorkraft` in step `a b` (allowed: {})", craftcrew_proto::CraftApp::NAMES.join(", ")),
        ]
    );
    let twice = "[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\n";
    assert_eq!(error(&recipe(&format!("{twice}{twice}"))).to_string(), "line 8, column 6: Step `a` is already defined (line 2)");
}

#[test]
fn templates_are_checked() {
    let step = |prompt: &str, extra: &str| {
        recipe(&format!(
            "[vars.x]\n[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"file.new\"\n\n[[steps]]\nid = \"b\"\nkind = \"agent\"\napps = [\"vectorcraft\"]\n{extra}prompt = \"{prompt}\"\n"
        ))
    };
    assert!(check(&step("{{vars.x}} {{ steps.a.output }}", "needs = [\"a\"]\n"), None).is_ok());
    assert_eq!(
        error(&step("Take {{vars.y}}", "")).to_string(),
        "line 13, column 16: Step `b` uses `{{vars.y}}`, but the variable `y` is not defined in `[vars]`"
    );
    assert_eq!(
        error(&step("{{vars.x}} {{steps.a.files}}", "")).to_string(),
        "line 13, column 22: Step `b` uses {{steps.a.files}} of step `a`, but does not depend on it (add `a` to `needs`)"
    );
    assert_eq!(error(&step("{{vars.x}}{{steps.z.output}}", "")).message, "Step `b` uses {{steps.z.output}} of a step that does not exist, `z`");
    assert_eq!(error(&step("{{vars.x}} {{app}}", "")).message, "Step `b` uses `{{app}}`, but has no `foreach`");
    let e = error(&step("{{vars.x}} {{result}}", ""));
    assert!(e.message.starts_with("Step `b`, `prompt`: `{{result}}` is not a known template") && e.column == Some(22), "{e}");
    // Through a dependency of a dependency, and in params.
    let deep = recipe(
        "[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\n\
         [[steps]]\nid = \"b\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\nneeds = [\"a\"]\n\
         [[steps]]\nid = \"c\"\nkind = \"app\"\nforeach = [\"vectorcraft\"]\ncommand = \"file.open\"\nneeds = [\"b\"]\n\
         params = { path = \"{{steps.a.files}}\", list = [\"{{app}}\"] }\n",
    );
    assert!(check(&deep, None).is_ok(), "{:?}", messages(&check(&deep, None).errors));
    // An unused variable is a warning.
    let c = check(&recipe("[vars.nobody]\n[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\n"), None);
    assert!(c.is_ok());
    assert_eq!(messages(&c.warnings), ["line 2, column 7: The variable `nobody` is not used anywhere"]);
}

#[test]
fn the_schema_for_editors_is_current() {
    let schema = schema_json();
    let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../recipes/schema.json")).unwrap_or_default();
    assert!(file == schema, "recipes/schema.json is out of date: `cargo xtask recipe-schema` writes it");
    let v: serde_json::Value = serde_json::from_str(&schema).unwrap();
    assert_eq!(v["title"], "CraftCrew recipe");
    assert_eq!(v["required"], serde_json::json!(["name", "steps"]));
    let step = &v["$defs"]["Step"];
    assert_eq!(step["required"], serde_json::json!(["id", "kind"]));
    assert_eq!(step["properties"]["permission"]["enum"], serde_json::json!(["read", "standard", "auto", "dangerous"]));
    assert_eq!(step["properties"]["as"]["enum"], serde_json::json!(["place", "open"]));
    assert!(step["properties"]["on_fail"].is_object() && step["properties"]["needs"].is_object());
    assert_eq!(step["additionalProperties"], false);
}

#[test]
fn the_built_in_recipes_are_valid() {
    assert!(!craftcrew_recipes::catalog::BUILTIN.is_empty());
    for (file, source) in craftcrew_recipes::catalog::BUILTIN {
        let c = check(source, None);
        assert!(c.is_ok() && c.warnings.is_empty(), "{file}: {:?} {:?}", messages(&c.errors), messages(&c.warnings));
        let on_disk = std::fs::read_to_string(format!("{}/../../recipes/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert_eq!(&on_disk, source, "{file}");
    }
    // The same prompt everywhere: one agent per installed app, then the summary of them all.
    let (r, _) = load(include_str!("../../../recipes/same-prompt-everywhere.toml"), None).unwrap();
    let [everywhere, summary] = r.steps.as_slice() else { panic!() };
    assert_eq!((everywhere.kind, everywhere.mode, everywhere.on_fail), (StepKind::Agent, Some(RunMode::PerApp), OnFail::Continue));
    assert_eq!(everywhere.foreach, Some(Foreach::Every(craftcrew_recipes::model::Installed::Installed)));
    assert!(everywhere.prompt.as_deref().unwrap().contains("{{vars.prompt}}") && everywhere.prompt.as_deref().unwrap().contains("{{app}}"));
    assert_eq!((summary.kind, summary.needs.as_slice()), (StepKind::Summary, ["everywhere".to_owned()].as_slice()));
    assert_eq!(r.vars["prompt"].default, None, "the prompt must be given");
}

#[test]
fn a_summary_needs_steps_and_no_apps() {
    let c = check(&recipe("[[steps]]\nid = \"r\"\nkind = \"summary\"\n"), None);
    assert_eq!(messages(&c.errors), ["line 2, column 1: Step `r` (summary) has no `needs`: the steps to summarize"]);
    let c = check(
        &recipe(
            "[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\n[[steps]]\nid = \"r\"\nkind = \"summary\"\nneeds = [\"a\"]\nforeach = \"installed\"\nprompt = \"x\"\n",
        ),
        None,
    );
    assert_eq!(c.errors.len(), 2, "{:?}", messages(&c.errors));
    assert!(messages(&c.errors).iter().any(|m| m.contains("Field `prompt` does not apply to step `r` of kind `summary`")));
    assert!(messages(&c.errors).iter().any(|m| m.contains("Field `foreach` does not apply")));
}

#[test]
fn foreach_over_a_list_item_and_workspace() {
    use craftcrew_recipes::resolve::{Env, instances};
    let text = recipe(
        "[vars.sizes]\ndefault = \"1, 2\"\n\
         [[steps]]\nid = \"png\"\nkind = \"app\"\napp = \"vectorcraft\"\nforeach = \"{{vars.sizes}}\"\ncommand = \"document.export\"\n\
         params = { path = \"{{workspace}}/exchange/logo/logo@{{item}}x.png\", format = \"png\", scale = \"{{item}}\" }\n\
         fail_message = \"Open the logo in VectorCraft and run again\"\n",
    );
    let (r, warnings) = load(&text, None).unwrap_or_else(|e| panic!("{:?}", messages(&e)));
    assert!(warnings.is_empty());
    let s = &r.steps[0];
    assert_eq!(s.foreach, Some(Foreach::Values("{{vars.sizes}}".into())));
    assert_eq!(s.fail_message.as_deref(), Some("Open the logo in VectorCraft and run again"));
    let vars = [("sizes".to_owned(), "1, 2 3".to_owned())].into();
    let passed = Default::default();
    let installed = [CraftApp::VectorCraft].into();
    let env = Env { vars: &vars, passed: &passed, installed: &installed, workspace: "/Users/a/CraftCrew" };
    let list = instances(s, &env).unwrap();
    assert_eq!(list.iter().map(|i| i.item.as_deref().unwrap()).collect::<Vec<_>>(), ["1", "2", "3"]);
    assert_eq!(list[1].params["path"], "/Users/a/CraftCrew/exchange/logo/logo@2x.png");
    // A whole-value template that fills in to a number is a number.
    assert_eq!(list[1].params["scale"], serde_json::json!(2));
    assert_eq!(list[1].params["format"], "png");
    assert_eq!(list[1].apps, [CraftApp::VectorCraft]);

    // `{{item}}` needs a `foreach`; `{{app}}` one over apps; neither in the list itself; an
    // app step with a list still needs its `app`.
    let bad = recipe(
        "[vars.v]\n[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"{{item}}\"\n\
         [[steps]]\nid = \"b\"\nkind = \"app\"\napp = \"vectorcraft\"\nforeach = \"{{vars.v}}\"\ncommand = \"{{app}}\"\n\
         [[steps]]\nid = \"c\"\nkind = \"app\"\nforeach = \"{{item}}\"\ncommand = \"x\"\n",
    );
    let c = check(&bad, None);
    let all = messages(&c.errors).join("\n");
    assert!(all.contains("Step `a` uses `{{item}}`, but has no `foreach`"), "{all}");
    assert!(all.contains("Step `b` uses `{{app}}`, but its `foreach` is not over apps"), "{all}");
    assert!(all.contains("Step `c`: `{{item}}` cannot be used in `foreach` itself"), "{all}");
    assert!(all.contains("Step `c` (app) has no `app`"), "{all}");
}

#[test]
fn the_marketing_recipes_follow_their_skills() {
    // Resize for platforms: one agent in FigCraft and PhotoCraft, told to use `social-formats`.
    let (r, _) = load(include_str!("../../../recipes/resize-for-platforms.toml"), None).unwrap();
    let [formats] = r.steps.as_slice() else { panic!("{:?}", r.steps) };
    assert_eq!((formats.kind, formats.mode), (StepKind::Agent, Some(RunMode::Single)));
    let prompt = formats.prompt.as_deref().unwrap();
    assert!(prompt.contains("`social-formats` skill") && prompt.contains("{{vars.source}}") && prompt.contains("{{vars.platforms}}"), "{prompt}");
    assert!(prompt.contains("{{vars.campaign}}_<platform>-<placement>_<w>x<h>.<ext>"), "{prompt}");
    assert_eq!(r.vars["source"].default, None, "the source must be given");
    // Creative audit: one agent, standard mode (frames are written), told to use `creative-review`.
    let (r, _) = load(include_str!("../../../recipes/creative-audit.toml"), None).unwrap();
    let [review] = r.steps.as_slice() else { panic!("{:?}", r.steps) };
    assert_eq!(
        (review.kind, review.mode, review.permission),
        (StepKind::Agent, Some(RunMode::Single), Some(craftcrew_proto::PermissionMode::Standard))
    );
    let prompt = review.prompt.as_deref().unwrap();
    assert!(prompt.contains("`creative-review` skill") && prompt.contains("{{vars.file}}") && prompt.contains("review-<file name>.md"), "{prompt}");
    assert!(prompt.contains("do not change it") && prompt.contains("{{vars.app}}"), "{prompt}");
    assert_eq!(r.vars["file"].default, None);
    assert_eq!(r.vars["app"].default.as_deref(), Some("filmcraft"));
}

/// A step as a delivery recipe should have it: its id, the skill its prompt names, its `needs`.
type ExpectedStep = (&'static str, &'static str, &'static [&'static str]);

#[test]
fn the_delivery_recipes_follow_their_skills() {
    let cases: [(&str, &[ExpectedStep]); 4] = [
        (include_str!("../../../recipes/pitch-deck.toml"), &[("deck", "pitch-deck", &[]), ("pdf", "pdf-delivery", &["deck"])]),
        (
            include_str!("../../../recipes/report-pack.toml"),
            &[("numbers", "data-report", &[]), ("deck", "pitch-deck", &["numbers"]), ("pdf", "pdf-delivery", &["numbers", "deck"])],
        ),
        (include_str!("../../../recipes/proposal-pdf.toml"), &[("write", "business-documents", &[]), ("pdf", "pdf-delivery", &["write"])]),
        (
            include_str!("../../../recipes/product-render.toml"),
            &[
                ("model", "product-3d", &[]),
                ("material", "product-3d", &[]),
                ("texture", "product-3d", &["model", "material"]),
                ("finish", "product-3d", &["texture"]),
            ],
        ),
    ];
    for (source, steps) in cases {
        let (r, _) = load(source, None).unwrap();
        let c = check(source, None);
        assert!(c.errors.is_empty(), "{}: {:?}", r.name, messages(&c.errors));
        assert_eq!(r.steps.len(), steps.len(), "{}", r.name);
        for (step, (id, skill, needs)) in r.steps.iter().zip(steps) {
            assert_eq!(
                (step.id.as_str(), step.kind, step.permission),
                (*id, StepKind::Agent, Some(craftcrew_proto::PermissionMode::Standard)),
                "{}",
                r.name
            );
            let prompt = step.prompt.as_deref().unwrap();
            assert!(prompt.contains(&format!("`{skill}` skill")), "{}/{id}: {prompt}", r.name);
            assert_eq!(step.needs, needs.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>(), "{}/{id}", r.name);
        }
    }
    // The 3D product never reaches outside on its own.
    let (r, _) = load(include_str!("../../../recipes/product-render.toml"), None).unwrap();
    assert!(r.steps[0].prompt.as_deref().unwrap().contains("Never use open_in_easyprint"));
}

#[test]
fn an_images_step_needs_an_operation_and_inputs_and_works_in_the_program_s_app() {
    use craftcrew_recipes::resolve::{Env, instances};

    let c = check(&recipe("[[steps]]\nid = \"r\"\nkind = \"images\"\n"), None);
    assert_eq!(
        messages(&c.errors),
        [
            "line 2, column 1: Step `r` (images) has no `command`: the operation: convert, resize, develop or actions",
            "line 2, column 1: Step `r` (images) has no `params.inputs`: the files or the folder to work on, e.g. `params = { inputs = [\"{{vars.folder}}\"] }`"
        ]
    );
    let c = check(
        &recipe(
            "[[steps]]\nid = \"r\"\nkind = \"images\"\ncommand = \"sharpen\"\napp = \"photocraft\"\nparams = { inputs = [\"/x\"], radius = 2, op = \"resize\" }\n",
        ),
        None,
    );
    let all = messages(&c.errors).join("\n");
    assert_eq!(c.errors.len(), 4, "{all}");
    assert!(all.contains("Step `r`: `sharpen` is not an operation on images (allowed: convert, resize, develop, actions)"), "{all}");
    assert!(all.contains("Field `app` does not apply to step `r` of kind `images`"), "{all}");
    assert!(all.contains("Step `r`: `radius` is not a parameter of an images step (allowed: inputs, format, quality, "), "{all}");
    assert!(all.contains("Step `r`: `op` is not a parameter of an images step"), "{all}");

    // The two folder recipes: one step each, no agent, the app whose program does it.
    for (file, command, app) in [("convert-folder.toml", "convert", CraftApp::PhotoCraft), ("resize-folder.toml", "resize", CraftApp::PhotoCraft)] {
        let source = craftcrew_recipes::catalog::BUILTIN.iter().find(|(name, _)| *name == file).unwrap().1;
        let (r, warnings) = load(source, None).unwrap();
        assert!(warnings.is_empty(), "{file}: {warnings:?}");
        let [step] = r.steps.as_slice() else { panic!("{:?}", r.steps) };
        assert_eq!((step.kind, step.command.as_deref(), step.agent, step.apps.is_empty()), (StepKind::Images, Some(command), None, true));
        let vars =
            [("folder", "/w/shoot"), ("format", "webp"), ("quality", "82"), ("long_edge", "1600")].map(|(k, v)| (k.to_owned(), v.to_owned())).into();
        let passed = Default::default();
        let none = BTreeSet::new();
        let env = Env { vars: &vars, passed: &passed, workspace: "/w", installed: &none };
        let [instance] = instances(step, &env).unwrap().try_into().unwrap();
        assert_eq!((instance.apps.as_slice(), instance.command.as_deref()), ([app].as_slice(), Some(command)));
        // A value that is one variable and a number is passed as a number.
        assert_eq!((&instance.params["inputs"], &instance.params["quality"]), (&serde_json::json!(["/w/shoot"]), &serde_json::json!(82)));
    }
    // LightCraft's program develops.
    let (r, _) =
        load(&recipe("[[steps]]\nid = \"d\"\nkind = \"images\"\ncommand = \"develop\"\nparams = { inputs = [\"/x\"], preset = \"bw\" }\n"), None)
            .unwrap();
    let (vars, passed, none) = (Default::default(), Default::default(), BTreeSet::new());
    let env = Env { vars: &vars, passed: &passed, workspace: "/w", installed: &none };
    assert_eq!(instances(&r.steps[0], &env).unwrap()[0].apps, [CraftApp::LightCraft]);
}
