//! The permission policy for the apps, as a table: every call in all four modes.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use orkestar_core::config::{AppConfig, Config};
use orkestar_core::policy::{AppCall, Classification, Decision, Policy, effective_mode};
use orkestar_craft::capabilities::classify;
use orkestar_proto::{CraftApp, PermissionMode};
use serde_json::{Value, json};

use CraftApp::{DesignCraft, EffectCraft, FilmCraft, LightCraft, PhotoCraft, VectorCraft};

/// `A` allow, `N` needs approval, `D` deny — for read, standard, auto, dangerous.
type Expect = [char; 4];

/// A call: method, params, and whether the app's command list has it.
type Call = (String, Value, bool);

struct Lab {
    _tmp: tempfile::TempDir,
    workspace: std::path::PathBuf,
    outside: std::path::PathBuf,
}

/// `~/Orkestar` and a folder outside it, each with an existing file.
fn lab() -> Lab {
    let tmp = tempfile::tempdir().unwrap();
    let workspace = tmp.path().join("Orkestar");
    let outside = tmp.path().join("Desktop");
    for dir in [&workspace, &outside] {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("postoji.svg"), "<svg/>").unwrap();
    }
    Lab { _tmp: tmp, workspace, outside }
}

fn letter(d: &Decision) -> char {
    match d {
        Decision::Allow => 'A',
        Decision::NeedsApproval { .. } => 'N',
        Decision::Deny { .. } => 'D',
    }
}

/// A command through `engine.execute`, classified as the app's command list would.
fn command(id: &str, params: Value) -> Call {
    ("engine.execute".into(), json!({"command": id, "params": params}), true)
}

/// A control-channel method.
fn method(name: &str, params: Value) -> Call {
    (name.into(), params, true)
}

/// A command the app's list does not have.
fn unknown(id: &str) -> Call {
    ("engine.execute".into(), json!({"command": id, "params": {}}), false)
}

fn check(lab: &Lab, app: CraftApp, (method, params, known): Call, expect: Expect, what: &str) {
    let policy = Policy::new(&lab.workspace);
    let call = AppCall::new(&method, &params);
    let id = call.command().map_or(method.as_str(), |(id, _)| id);
    let class: Option<Classification> = known.then(|| classify(app, id).into());
    for (mode, expected) in PermissionMode::ALL.iter().zip(expect) {
        let d = policy.decide(*mode, app, &call, class.as_ref());
        assert_eq!(letter(&d), expected, "{what}: {app} {method} {params} u režimu {mode}: {d:?}");
    }
}

#[test]
fn the_table() {
    let lab = lab();
    let ws = |f: &str| lab.workspace.join(f).display().to_string();
    let out = |f: &str| lab.outside.join(f).display().to_string();
    const READ: Expect = ['A', 'A', 'A', 'A'];
    const CHANGE: Expect = ['D', 'A', 'A', 'A'];
    const RISKY: Expect = ['D', 'N', 'D', 'A'];
    const UNKNOWN: Expect = ['D', 'A', 'A', 'A'];

    let rows: Vec<(CraftApp, Call, Expect, &str)> = vec![
        // Reading
        (VectorCraft, method("ui.inspect", json!({})), READ, "stanje interfejsa"),
        (VectorCraft, method("engine.commands", json!({})), READ, "spisak komandi"),
        (DesignCraft, method("ui.screenshot", json!({"focus": false})), READ, "snimak bez putanje"),
        (VectorCraft, command("layers.list", json!({})), READ, "komanda za čitanje"),
        (PhotoCraft, method("ui.screenshot", json!({})), READ, "PhotoCraft snimak bez path-a nije rizičan"),
        // Changes
        (VectorCraft, command("shape.rect", json!({"x": 0, "y": 0, "w": 10, "h": 10})), CHANGE, "izmena dokumenta"),
        (VectorCraft, method("ui.click", json!({"x": 10, "y": 20})), CHANGE, "klik"),
        (VectorCraft, command("layer.delete", json!({})), CHANGE, "brisanje sloja se poništava"),
        (VectorCraft, command("file.open", json!({"path": out("postoji.svg")})), CHANGE, "otvaranje čita fajl"),
        (LightCraft, command("photo.deletePermanently", json!({})), CHANGE, "briše samo iz kataloga"),
        // Unknown command: refused only in read; elsewhere by its name
        (VectorCraft, unknown("experimental.frobnicate"), UNKNOWN, "nepoznata komanda"),
        (VectorCraft, unknown("app.quit"), RISKY, "nepoznata, ali po imenu gasi aplikaciju"),
        // Risky: quitting
        (PhotoCraft, method("app.quit", json!({})), RISKY, "gašenje"),
        (FilmCraft, command("app.quit", json!({})), RISKY, "gašenje (komanda)"),
        // Risky: closing without saving
        (DesignCraft, command("file.close", json!({})), RISKY, "zatvaranje bez čuvanja"),
        (EffectCraft, command("file.newProject", json!({})), RISKY, "novi projekat odbacuje izmene"),
        (VectorCraft, method("ui.dialog.set", json!({"field": "discard", "value": true})), RISKY, "dijalog: odbaci izmene"),
        (VectorCraft, method("ui.dialog.set", json!({"field": "name", "value": "x"})), CHANGE, "dijalog: drugo polje"),
        (LightCraft, method("ui.clickWidget", json!({"id": "button:quitAnyway"})), RISKY, "Quit Anyway"),
        (LightCraft, method("ui.clickWidget", json!({"id": "button:quitCancel"})), CHANGE, "Cancel"),
        (FilmCraft, command("file.closeProject", json!({"force": true})), RISKY, "zatvaranje uz force"),
        (FilmCraft, command("file.closeProject", json!({})), CHANGE, "bez force pita korisnika"),
        (VectorCraft, command("file.revert", json!({"confirmed": true})), RISKY, "revert uz confirmed"),
        (VectorCraft, command("file.revert", json!({})), CHANGE, "revert pita"),
        // Risky: writing over an existing file outside ~/Orkestar
        (DesignCraft, command("file.saveAs", json!({"path": out("postoji.svg")})), RISKY, "preko postojećeg van radnog prostora"),
        (DesignCraft, command("file.saveAs", json!({"path": out("novi.svg")})), CHANGE, "nov fajl van radnog prostora"),
        (DesignCraft, command("file.saveAs", json!({"path": ws("postoji.svg")})), CHANGE, "preko fajla u ~/Orkestar"),
        (
            DesignCraft,
            command("file.saveAs", json!({"path": format!("{}/../Desktop/postoji.svg", lab.workspace.display())})),
            RISKY,
            "`..` izlazi iz radnog prostora",
        ),
        (DesignCraft, command("file.save", json!({})), RISKY, "čuvanje bez putanje: ne zna se gde"),
        (DesignCraft, command("file.saveAs", json!({"path": "relativno.svg"})), RISKY, "relativna putanja se ne može proveriti"),
        (VectorCraft, command("document.export", json!({"path": out("postoji.svg"), "format": "svg"})), RISKY, "izvoz preko postojećeg"),
        (VectorCraft, command("document.export", json!({"path": ws("izvoz.png"), "format": "png"})), CHANGE, "izvoz u ~/Orkestar"),
        (PhotoCraft, method("app.save", json!({"path": out("postoji.svg")})), RISKY, "app.save sa path"),
        (PhotoCraft, method("ui.screenshot", json!({"path": out("postoji.svg")})), RISKY, "snimak preko postojećeg"),
        (PhotoCraft, method("ui.screenshot", json!({"path": ws("snimak.png")})), READ, "snimak u ~/Orkestar"),
        (VectorCraft, method("ui.screenshot", json!({"path": out("postoji.svg")})), RISKY, "i snimak za čitanje piše fajl"),
        (VectorCraft, command("shape.rect", json!({"out": out("postoji.svg")})), RISKY, "izlazni parametar bilo koje komande"),
        (LightCraft, method("app.export", json!({"dir": lab.outside.display().to_string()})), CHANGE, "izvoz u folder, conflict=unique"),
        (
            LightCraft,
            method("app.export", json!({"dir": lab.outside.display().to_string(), "conflict": "overwrite"})),
            RISKY,
            "izvoz u folder, conflict=overwrite",
        ),
        // Risky: deleting files
        (VectorCraft, command("library.delete", json!({})), RISKY, "brisanje biblioteke"),
        (FilmCraft, command("media.makeOffline", json!({"deleteFiles": true})), RISKY, "briše medije"),
        (FilmCraft, command("media.makeOffline", json!({})), CHANGE, "samo offline"),
        (LightCraft, command("library.import", json!({"mode": "move"})), RISKY, "uvoz premeštanjem"),
        (LightCraft, command("library.import", json!({"mode": "copy"})), CHANGE, "uvoz kopiranjem"),
        // Risky: plug-ins and code
        (VectorCraft, command("plugin.install", json!({"path": ws("p.wasm")})), RISKY, "instalacija plug-in-a"),
        (EffectCraft, command("script.run", json!({})), RISKY, "skripta"),
        // A batch is as strict as its strictest step
        (
            VectorCraft,
            command("command.batch", json!({"commands": [{"command": "shape.rect"}, {"command": "file.close"}]})),
            RISKY,
            "batch sa file.close",
        ),
        (
            VectorCraft,
            command("command.batch", json!({"commands": [{"command": "shape.rect"}, {"command": "layers.list"}]})),
            CHANGE,
            "batch samo izmena",
        ),
    ];
    for (app, call, expect, what) in rows {
        check(&lab, app, call, expect, what);
    }
}

#[test]
fn reasons_say_what_and_why_in_serbian() {
    let lab = lab();
    let policy = Policy::new(&lab.workspace);
    let path = lab.outside.join("postoji.svg").display().to_string();
    let params = json!({"command": "file.saveAs", "params": {"path": path}});
    let call = AppCall::new("engine.execute", &params);
    let class: Classification = classify(DesignCraft, "file.saveAs").into();
    let Decision::NeedsApproval { reason, .. } = policy.decide(PermissionMode::Standard, DesignCraft, &call, Some(&class)) else { panic!() };
    assert_eq!(reason, format!("DesignCraft: `file.saveAs` piše preko postojećeg fajla ({path} već postoji van {})", lab.workspace.display()));
    let Decision::Deny { reason } = policy.decide(PermissionMode::Auto, DesignCraft, &call, Some(&class)) else { panic!() };
    assert!(reason.ends_with("u režimu Automatski rizične radnje se odbijaju bez pitanja"), "{reason}");

    let params = json!({});
    let quit = AppCall::new("app.quit", &params);
    let class: Classification = classify(PhotoCraft, "app.quit").into();
    assert_eq!(
        policy.decide(PermissionMode::Standard, PhotoCraft, &quit, Some(&class)),
        Decision::NeedsApproval {
            reason: "PhotoCraft: `app.quit` gasi aplikaciju (ne pita; nesačuvani dokumenti se gube)".into(),
            risk: Some(orkestar_proto::Risk::Quit)
        }
    );
    let Decision::Deny { reason } = policy.decide(PermissionMode::Read, PhotoCraft, &quit, Some(&class)) else { panic!() };
    assert_eq!(reason, "PhotoCraft: `app.quit` je rizično, a režim Samo čitanje dozvoljava samo čitanje");

    let params = json!({"command": "nova.komanda"});
    let unknown = AppCall::new("engine.execute", &params);
    let Decision::Deny { reason } = policy.decide(PermissionMode::Read, VectorCraft, &unknown, None) else { panic!() };
    assert!(reason.contains("`nova.komanda` nije u spisku komandi ove verzije"), "{reason}");
}

#[test]
fn a_symlink_out_of_the_workspace_is_outside() {
    let lab = lab();
    std::os::unix::fs::symlink(&lab.outside, lab.workspace.join("prečica")).unwrap();
    let params = json!({"command": "file.saveAs", "params": {"path": lab.workspace.join("prečica/postoji.svg")}});
    let call = AppCall::new("engine.execute", &params);
    let class: Classification = classify(DesignCraft, "file.saveAs").into();
    assert!(matches!(Policy::new(&lab.workspace).decide(PermissionMode::Standard, DesignCraft, &call, Some(&class)), Decision::NeedsApproval { .. }));
}

#[test]
fn the_mode_for_each_app() {
    let mut config = Config { default_permission: PermissionMode::Standard, ..Config::default() };
    config.apps.insert(PhotoCraft, AppConfig { default_permission: Some(PermissionMode::Read), ..AppConfig::default() });
    config.apps.insert(LightCraft, AppConfig::default());
    // No mode for the task: the app's own, then the global one.
    assert_eq!(effective_mode(None, PhotoCraft, &config), PermissionMode::Read);
    assert_eq!(effective_mode(None, LightCraft, &config), PermissionMode::Standard);
    assert_eq!(effective_mode(None, VectorCraft, &config), PermissionMode::Standard);
    // The task's mode applies to every app.
    for app in CraftApp::ALL {
        assert_eq!(effective_mode(Some(PermissionMode::Dangerous), *app, &config), PermissionMode::Dangerous);
    }
}
