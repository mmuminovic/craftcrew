//! Recipes as users write them: what is accepted, what is an error (with line and column), what
//! is only a warning on this Mac, and the JSON Schema for editors.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use orkestar_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TransferAs};
use orkestar_recipes::{Foreach, OnFail, Problem, StepKind, check, foreach_apps, load, schema_json, skips};

/// The sketch's „RAW do PDF-a“, with every kind of step.
const RAW_TO_PDF: &str = r#"#:schema ./schema.json
name = "RAW do PDF-a"
description = "Razvij RAW u LightCraft-u, retuširaj u PhotoCraft-u, prelomi u DesignCraft-u."
permission = "standard"

[vars.foto]
description = "RAW fotografija"

[vars.naslov]
default = "Sarajevo Jazz"

[[steps]]
id = "razvij"
kind = "agent"
apps = ["lightcraft"]
prompt = "Razvij {{vars.foto}} i izvezi JPG u razmenu."

[[steps]]
id = "prebaci"
kind = "transfer"
from = "lightcraft"
to = "photocraft"
format = "jpg"
as = "open"
needs = ["razvij"]

[[steps]]
id = "retus"
kind = "agent"
apps = ["photocraft"]
agent = "codex"
permission = "dangerous"
needs = ["prebaci"]
on_fail = "continue"
prompt = """
Retuširaj fotografiju iz {{steps.razvij.files}}.
Prethodni korak je rekao: {{steps.razvij.output}}"""

[[steps]]
id = "prelom"
kind = "agent"
apps = ["designcraft", "photocraft"]
mode = "single"
needs = ["retus"]
prompt = "Napravi stranu „{{vars.naslov}}“ sa fotografijom i izvezi PDF."

[[steps]]
id = "snimci"
kind = "app"
foreach = "installed"
command = "ui.screenshot"
params = { path = "~/Orkestar/razmena/{{app}}.png", focus = false }
needs = ["prelom"]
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
    assert_eq!((r.name.as_str(), r.permission, r.steps.len()), ("RAW do PDF-a", Some(PermissionMode::Standard), 5));
    assert_eq!(r.vars["naslov"].default.as_deref(), Some("Sarajevo Jazz"));
    assert_eq!(r.vars["foto"].default, None);
    let [razvij, prebaci, retus, prelom, snimci] = r.steps.as_slice() else { panic!() };
    assert_eq!((razvij.kind, razvij.apps.as_slice()), (StepKind::Agent, ["lightcraft".to_owned()].as_slice()));
    assert_eq!((prebaci.kind, prebaci.as_, prebaci.format.as_deref()), (StepKind::Transfer, Some(TransferAs::Open), Some("jpg")));
    // A step of its own mode: Dangerously skip permissions.
    assert_eq!((retus.permission, retus.agent, retus.on_fail), (Some(PermissionMode::Dangerous), Some(AgentKind::Codex), OnFail::Continue));
    assert_eq!((prelom.mode, prelom.on_fail), (Some(RunMode::Single), OnFail::Stop));
    assert_eq!(snimci.foreach, Some(Foreach::Every(orkestar_recipes::model::Installed::Installed)));
    assert_eq!(snimci.params.as_ref().unwrap()["focus"], false);
    // Written back, it reads the same.
    let again: orkestar_recipes::Recipe = toml::from_str(&toml::to_string(&r).unwrap()).unwrap();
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
            "red 15, kolona 8: Korak `razvij`: LightCraft nije instaliran, pa se korak preskače",
            "red 21, kolona 8: Korak `prebaci`: LightCraft nije instaliran, pa se korak preskače",
            "red 42, kolona 8: Korak `prelom`: DesignCraft nije instaliran, pa se korak preskače",
        ]
    );
    assert_eq!(c.warnings[0].step.as_deref(), Some("razvij"));
    // `foreach = "installed"` runs for what is installed; with nothing installed it is skipped,
    // a warning, not an error.
    let r = c.recipe.unwrap();
    let snimci = &r.steps[4];
    assert_eq!(foreach_apps(snimci, &mac), Some(vec![CraftApp::VectorCraft, CraftApp::PhotoCraft]));
    let none = check(RAW_TO_PDF, Some(&BTreeSet::new()));
    assert!(none.is_ok());
    assert!(messages(&none.warnings).contains(
        &"red 50, kolona 11: Korak `snimci`: `foreach = \"installed\"`, a nijedna aplikacija nije instalirana, pa se korak preskače".to_owned()
    ));
    // A list: the missing ones are skipped, all missing skips the step.
    let list = recipe("[[steps]]\nid = \"izvoz\"\nkind = \"app\"\nforeach = [\"vectorcraft\", \"filmcraft\"]\ncommand = \"file.export\"\n");
    let c = check(&list, Some(&mac));
    assert!(c.is_ok());
    assert_eq!(messages(&c.warnings), ["red 5, kolona 11: Korak `izvoz`: FilmCraft nije instaliran(o), pa se za to preskače"]);
    let step = &c.recipe.unwrap().steps[0];
    assert_eq!(foreach_apps(step, &mac), Some(vec![CraftApp::VectorCraft]));
    let skipped = skips(step, &installed(&[CraftApp::PhotoCraft]));
    assert!(skipped[0].whole && skipped[0].message.contains("nijedna aplikacija iz `foreach`"), "{skipped:?}");
    let empty = check(&recipe("[[steps]]\nid = \"x\"\nkind = \"app\"\nforeach = []\ncommand = \"file.new\"\n"), None);
    assert!(empty.is_ok() && empty.warnings[0].message.contains("`foreach` je prazan"));
}

#[test]
fn a_missing_step_and_a_circle_are_errors() {
    let missing = recipe("[[steps]]\nid = \"retus\"\nkind = \"agent\"\napps = [\"photocraft\"]\nprompt = \"x\"\nneeds = [\"razvij\"]\n");
    assert_eq!(error(&missing).to_string(), "red 7, kolona 10: Korak `retus` zavisi od nepostojećeg koraka `razvij`");
    assert_eq!(error(&missing).step.as_deref(), Some("retus"));
    assert!(load(&missing, None).is_err());

    let step = |id: &str, need: &str| {
        format!("[[steps]]\nid = \"{id}\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"file.new\"\nneeds = [\"{need}\"]\n")
    };
    let circle = recipe(&format!("{}{}{}", step("a", "c"), step("b", "a"), step("c", "b")));
    assert_eq!(error(&circle).to_string(), "red 7, kolona 9: Koraci čine krug u `needs`: `a` → `c` → `b` → `a`");
    assert_eq!(error(&recipe(&step("a", "a"))).message, "Korak `a` zavisi sam od sebe");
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
    assert!(e.message.starts_with("TOML nije ispravan") && e.line == Some(3), "{e}");
    let e = error(&recipe("[[steps]]\nid = \"a\"\nkind = \"agnt\"\n"));
    assert_eq!((e.line, e.column), (Some(4), Some(8)));
    assert!(e.message.starts_with("nepoznata vrednost `agnt`; dozvoljene: `agent`, `app`"), "{e}");
    let e = error(&recipe("[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncomand = \"file.new\"\n"));
    assert_eq!((e.line, e.column), (Some(6), Some(1)), "{e}");
    assert!(e.message.starts_with("nepoznato polje `comand`; dozvoljena polja:"), "{e}");
    let e = error(&recipe("permission = \"opasno\"\n[[steps]]\nid = \"a\"\nkind = \"app\"\n"));
    assert!(e.message.contains("nepoznata vrednost „opasno“ za režim dozvola") && e.line == Some(2), "{e}");
    let e = error("name = \"r\"\n");
    assert_eq!(e.message, "nedostaje polje `steps`");
    let e = error(&recipe("[[steps]]\nid = \"a\"\nkind = \"app\"\nforeach = 3\ncommand = \"x\"\n"));
    assert!(e.message.contains("`foreach` je lista aplikacija") && e.line == Some(5), "{e}");
    let c = check("name = \"\"\nsteps = []\n", None);
    assert_eq!(messages(&c.errors), ["red 1, kolona 8: Recept nema ime (`name`)", "red 2, kolona 9: Recept nema nijedan korak (`[[steps]]`)"]);
}

#[test]
fn what_each_kind_needs_and_allows() {
    let c = check(&recipe("[[steps]]\nid = \"a\"\nkind = \"agent\"\ncommand = \"file.new\"\n"), None);
    assert_eq!(
        messages(&c.errors),
        [
            "red 5, kolona 11: Polje `command` ne važi za korak `a` vrste `agent` (pripada koraku vrste `app`)",
            "red 2, kolona 1: Korak `a` (agent) nema `prompt`: šta agent treba da uradi",
            "red 2, kolona 1: Korak `a` (agent) nema `apps`: aplikacije agenta, ili `foreach`",
        ]
    );
    let c = check(&recipe("[[steps]]\nid = \"t\"\nkind = \"transfer\"\nfrom = \"photocraft\"\n"), None);
    assert_eq!(c.errors.len(), 2, "to and format: {:?}", messages(&c.errors));
    let c = check(&recipe("[[steps]]\nid = \"a b\"\nkind = \"app\"\napp = \"vektorkraft\"\ncommand = \"x\"\n"), None);
    assert_eq!(
        messages(&c.errors),
        [
            "red 3, kolona 6: Id koraka `a b` sme da ima samo slova, cifre, `_` i `-`",
            "red 5, kolona 7: Nepoznata aplikacija `vektorkraft` u koraku `a b` (dozvoljene: vectorcraft, photocraft, lightcraft, designcraft, effectcraft, filmcraft)",
        ]
    );
    let twice = "[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\n";
    assert_eq!(error(&recipe(&format!("{twice}{twice}"))).to_string(), "red 8, kolona 6: Korak `a` je već definisan (red 2)");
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
        error(&step("Uzmi {{vars.y}}", "")).to_string(),
        "red 13, kolona 16: Korak `b` koristi `{{vars.y}}`, a promenljiva `y` nije definisana u `[vars]`"
    );
    assert_eq!(
        error(&step("{{vars.x}} {{steps.a.files}}", "")).to_string(),
        "red 13, kolona 22: Korak `b` koristi {{steps.a.files}} koraka `a`, a ne zavisi od njega (dodaj `a` u `needs`)"
    );
    assert_eq!(error(&step("{{vars.x}}{{steps.z.output}}", "")).message, "Korak `b` koristi {{steps.z.output}} nepostojećeg koraka `z`");
    assert_eq!(error(&step("{{vars.x}} {{app}}", "")).message, "Korak `b` koristi `{{app}}`, a nema `foreach`");
    let e = error(&step("{{vars.x}} {{izlaz}}", ""));
    assert!(e.message.starts_with("Korak `b`, `prompt`: `{{izlaz}}` nije poznat šablon") && e.column == Some(22), "{e}");
    // Through a dependency of a dependency, and in params.
    let deep = recipe(
        "[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\n\
         [[steps]]\nid = \"b\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\nneeds = [\"a\"]\n\
         [[steps]]\nid = \"c\"\nkind = \"app\"\nforeach = [\"vectorcraft\"]\ncommand = \"file.open\"\nneeds = [\"b\"]\n\
         params = { path = \"{{steps.a.files}}\", list = [\"{{app}}\"] }\n",
    );
    assert!(check(&deep, None).is_ok(), "{:?}", messages(&check(&deep, None).errors));
    // An unused variable is a warning.
    let c = check(&recipe("[vars.niko]\n[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\n"), None);
    assert!(c.is_ok());
    assert_eq!(messages(&c.warnings), ["red 2, kolona 7: Promenljiva `niko` se nigde ne koristi"]);
}

#[test]
fn the_schema_for_editors_is_current() {
    let schema = schema_json();
    let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../recipes/schema.json")).unwrap_or_default();
    assert!(file == schema, "recipes/schema.json is out of date: `cargo xtask recipe-schema` writes it");
    let v: serde_json::Value = serde_json::from_str(&schema).unwrap();
    assert_eq!(v["title"], "Orkestar recept");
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
    assert!(!orkestar_recipes::catalog::BUILTIN.is_empty());
    for (file, source) in orkestar_recipes::catalog::BUILTIN {
        let c = check(source, None);
        assert!(c.is_ok() && c.warnings.is_empty(), "{file}: {:?} {:?}", messages(&c.errors), messages(&c.warnings));
        let on_disk = std::fs::read_to_string(format!("{}/../../recipes/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert_eq!(&on_disk, source, "{file}");
    }
    // The same prompt everywhere: one agent per installed app, then the summary of them all.
    let (r, _) = load(include_str!("../../../recipes/isti-prompt-svuda.toml"), None).unwrap();
    let [svuda, rezime] = r.steps.as_slice() else { panic!() };
    assert_eq!((svuda.kind, svuda.mode, svuda.on_fail), (StepKind::Agent, Some(RunMode::PerApp), OnFail::Continue));
    assert_eq!(svuda.foreach, Some(Foreach::Every(orkestar_recipes::model::Installed::Installed)));
    assert!(svuda.prompt.as_deref().unwrap().contains("{{vars.prompt}}") && svuda.prompt.as_deref().unwrap().contains("{{app}}"));
    assert_eq!((rezime.kind, rezime.needs.as_slice()), (StepKind::Summary, ["svuda".to_owned()].as_slice()));
    assert_eq!(r.vars["prompt"].default, None, "the prompt must be given");
}

#[test]
fn a_summary_needs_steps_and_no_apps() {
    let c = check(&recipe("[[steps]]\nid = \"r\"\nkind = \"summary\"\n"), None);
    assert_eq!(messages(&c.errors), ["red 2, kolona 1: Korak `r` (summary) nema `needs`: korake čiji se rezime pravi"]);
    let c = check(
        &recipe(
            "[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\n[[steps]]\nid = \"r\"\nkind = \"summary\"\nneeds = [\"a\"]\nforeach = \"installed\"\nprompt = \"x\"\n",
        ),
        None,
    );
    assert_eq!(c.errors.len(), 2, "{:?}", messages(&c.errors));
    assert!(messages(&c.errors).iter().any(|m| m.contains("Polje `prompt` ne važi za korak `r` vrste `summary`")));
    assert!(messages(&c.errors).iter().any(|m| m.contains("Polje `foreach` ne važi")));
}

#[test]
fn foreach_over_a_list_item_and_workspace() {
    use orkestar_recipes::resolve::{Env, instances};
    let text = recipe(
        "[vars.velicine]\ndefault = \"1, 2\"\n\
         [[steps]]\nid = \"png\"\nkind = \"app\"\napp = \"vectorcraft\"\nforeach = \"{{vars.velicine}}\"\ncommand = \"document.export\"\n\
         params = { path = \"{{workspace}}/razmena/logo/logo@{{item}}x.png\", format = \"png\", scale = \"{{item}}\" }\n\
         fail_message = \"Otvori logo u VectorCraft-u pa pokreni ponovo\"\n",
    );
    let (r, warnings) = load(&text, None).unwrap_or_else(|e| panic!("{:?}", messages(&e)));
    assert!(warnings.is_empty());
    let s = &r.steps[0];
    assert_eq!(s.foreach, Some(Foreach::Values("{{vars.velicine}}".into())));
    assert_eq!(s.fail_message.as_deref(), Some("Otvori logo u VectorCraft-u pa pokreni ponovo"));
    let vars = [("velicine".to_owned(), "1, 2 3".to_owned())].into();
    let passed = Default::default();
    let installed = [CraftApp::VectorCraft].into();
    let env = Env { vars: &vars, passed: &passed, installed: &installed, workspace: "/Users/a/Orkestar" };
    let list = instances(s, &env).unwrap();
    assert_eq!(list.iter().map(|i| i.item.as_deref().unwrap()).collect::<Vec<_>>(), ["1", "2", "3"]);
    assert_eq!(list[1].params["path"], "/Users/a/Orkestar/razmena/logo/logo@2x.png");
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
    assert!(all.contains("Korak `a` koristi `{{item}}`, a nema `foreach`"), "{all}");
    assert!(all.contains("Korak `b` koristi `{{app}}`, a `foreach` nije po aplikacijama"), "{all}");
    assert!(all.contains("Korak `c`: `{{item}}` ne može u samom `foreach`"), "{all}");
    assert!(all.contains("Korak `c` (app) nema `app`"), "{all}");
}
