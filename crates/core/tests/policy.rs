//! The permission policy for the apps, as a table: every call in all four modes.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craftcrew_core::config::{AppConfig, Config};
use craftcrew_core::policy::{AppCall, Classification, Decision, Policy, effective_mode};
use craftcrew_craft::capabilities::classify;
use craftcrew_proto::{CraftApp, PermissionMode};
use serde_json::{Value, json};

use CraftApp::{DesignCraft, EffectCraft, FigCraft, FilmCraft, LightCraft, PhotoCraft, SoundCraft, VectorCraft};

/// `A` allow, `N` needs approval, `D` deny — for read, standard, auto, dangerous.
type Expect = [char; 4];

/// A call: method, params, and whether the app's command list has it.
type Call = (String, Value, bool);

struct Lab {
    _tmp: tempfile::TempDir,
    workspace: std::path::PathBuf,
    outside: std::path::PathBuf,
}

/// `~/CraftCrew` and a folder outside it, each with an existing file.
fn lab() -> Lab {
    let tmp = tempfile::tempdir().unwrap();
    let workspace = tmp.path().join("CraftCrew");
    let outside = tmp.path().join("Desktop");
    for dir in [&workspace, &outside] {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("exists.svg"), "<svg/>").unwrap();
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
        assert_eq!(letter(&d), expected, "{what}: {app} {method} {params} in mode {mode}: {d:?}");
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
        (VectorCraft, method("ui.inspect", json!({})), READ, "UI state"),
        (VectorCraft, method("engine.commands", json!({})), READ, "command list"),
        (DesignCraft, method("ui.screenshot", json!({"focus": false})), READ, "screenshot without a path"),
        (VectorCraft, command("layers.list", json!({})), READ, "read command"),
        (PhotoCraft, method("ui.screenshot", json!({})), READ, "PhotoCraft screenshot without a path is not risky"),
        // Changes
        (VectorCraft, command("shape.rect", json!({"x": 0, "y": 0, "w": 10, "h": 10})), CHANGE, "document change"),
        (VectorCraft, method("ui.click", json!({"x": 10, "y": 20})), CHANGE, "click"),
        (VectorCraft, command("layer.delete", json!({})), CHANGE, "deleting a layer can be undone"),
        (VectorCraft, command("file.open", json!({"path": out("exists.svg")})), CHANGE, "opening reads a file"),
        (LightCraft, command("photo.deletePermanently", json!({})), CHANGE, "deletes only from the catalog"),
        // Unknown command: refused only in read; elsewhere by its name
        (VectorCraft, unknown("experimental.frobnicate"), UNKNOWN, "unknown command"),
        (VectorCraft, unknown("app.quit"), RISKY, "unknown, but by its name quits the app"),
        // Risky: quitting
        (PhotoCraft, method("app.quit", json!({})), RISKY, "quitting"),
        (FilmCraft, command("app.quit", json!({})), RISKY, "quitting (command)"),
        // Risky: closing without saving
        (DesignCraft, command("file.close", json!({})), RISKY, "closing without saving"),
        (EffectCraft, command("file.newProject", json!({})), RISKY, "a new project drops changes"),
        (VectorCraft, method("ui.dialog.set", json!({"field": "discard", "value": true})), RISKY, "dialog: discard changes"),
        (VectorCraft, method("ui.dialog.set", json!({"field": "name", "value": "x"})), CHANGE, "dialog: another field"),
        (LightCraft, method("ui.clickWidget", json!({"id": "button:quitAnyway"})), RISKY, "Quit Anyway"),
        (LightCraft, method("ui.clickWidget", json!({"id": "button:quitCancel"})), CHANGE, "Cancel"),
        (FilmCraft, command("file.closeProject", json!({"force": true})), RISKY, "closing with force"),
        (FilmCraft, command("file.closeProject", json!({})), CHANGE, "without force it asks the user"),
        (VectorCraft, command("file.revert", json!({"confirmed": true})), RISKY, "revert with confirmed"),
        // SoundCraft: the microphone, hosted plug-ins, saving over another session.
        (SoundCraft, command("mix.record_arm", json!({"tracks": ["Vox"]})), RISKY, "arming a track records from the microphone"),
        (SoundCraft, command("mix.record_arm", json!({"tracks": ["Vox"], "value": false})), CHANGE, "disarming"),
        (SoundCraft, command("transport.record", json!({})), RISKY, "recording"),
        (SoundCraft, command("mix.insert", json!({"track": "Bass", "plugin": "eq_7band"})), CHANGE, "a built-in plug-in"),
        (SoundCraft, command("mix.insert", json!({"track": "Bass", "plugin": "clap:com.example.synth"})), RISKY, "a hosted plug-in is native code"),
        (SoundCraft, command("session.save_as", json!({"path": ws("song.scraft")})), CHANGE, "a save that refuses another file"),
        (SoundCraft, command("session.save_as", json!({"path": ws("song.scraft"), "replace": true})), RISKY, "saving over another session"),
        (VectorCraft, command("file.revert", json!({})), CHANGE, "revert asks"),
        // Risky: writing over an existing file outside ~/CraftCrew
        (DesignCraft, command("file.saveAs", json!({"path": out("exists.svg")})), RISKY, "over an existing file outside the workspace"),
        (DesignCraft, command("file.saveAs", json!({"path": out("new.svg")})), CHANGE, "a new file outside the workspace"),
        (DesignCraft, command("file.saveAs", json!({"path": ws("exists.svg")})), CHANGE, "over a file in ~/CraftCrew"),
        (
            DesignCraft,
            command("file.saveAs", json!({"path": format!("{}/../Desktop/exists.svg", lab.workspace.display())})),
            RISKY,
            "`..` leaves the workspace",
        ),
        (DesignCraft, command("file.save", json!({})), RISKY, "saving without a path: where is unknown"),
        (DesignCraft, command("file.saveAs", json!({"path": "relative.svg"})), RISKY, "a relative path cannot be checked"),
        (VectorCraft, command("document.export", json!({"path": out("exists.svg"), "format": "svg"})), RISKY, "export over an existing file"),
        (VectorCraft, command("document.export", json!({"path": ws("export.png"), "format": "png"})), CHANGE, "export into ~/CraftCrew"),
        (PhotoCraft, method("app.save", json!({"path": out("exists.svg")})), RISKY, "app.save with path"),
        (PhotoCraft, method("ui.screenshot", json!({"path": out("exists.svg")})), RISKY, "screenshot over an existing file"),
        (PhotoCraft, method("ui.screenshot", json!({"path": ws("shot.png")})), READ, "screenshot into ~/CraftCrew"),
        (VectorCraft, method("ui.screenshot", json!({"path": out("exists.svg")})), RISKY, "even a read screenshot writes a file"),
        (VectorCraft, command("shape.rect", json!({"out": out("exists.svg")})), RISKY, "an output parameter of any command"),
        (LightCraft, method("app.export", json!({"dir": lab.outside.display().to_string()})), CHANGE, "export into a folder, conflict=unique"),
        (
            LightCraft,
            method("app.export", json!({"dir": lab.outside.display().to_string(), "conflict": "overwrite"})),
            RISKY,
            "export into a folder, conflict=overwrite",
        ),
        // Risky: deleting files
        (VectorCraft, command("library.delete", json!({})), RISKY, "deleting the library"),
        (FilmCraft, command("media.makeOffline", json!({"deleteFiles": true})), RISKY, "deletes media"),
        (FilmCraft, command("media.makeOffline", json!({})), CHANGE, "offline only"),
        (LightCraft, command("library.import", json!({"mode": "move"})), RISKY, "import by moving"),
        (LightCraft, command("library.import", json!({"mode": "copy"})), CHANGE, "import by copying"),
        // Risky: the user's profile (PhotoCraft's saved contours live in its preferences)
        (PhotoCraft, command("layer.layerStyle.contours.delete", json!({"name": "Wave"})), RISKY, "deleting a saved contour"),
        (PhotoCraft, command("layer.layerStyle.contours.load", json!({"path": out("c.shc"), "mode": "replace"})), RISKY, "replacing all contours"),
        (PhotoCraft, command("layer.layerStyle.contours.load", json!({"path": out("c.shc")})), CHANGE, "loading appends by default"),
        (PhotoCraft, command("layer.layerStyle.contours.load", json!({"data": "AAAA", "mode": "append"})), CHANGE, "appending contours"),
        (PhotoCraft, command("layer.layerStyle.contours.new", json!({"contour": "Cone"})), CHANGE, "a new contour"),
        (PhotoCraft, command("layer.layerStyle.contours.list", json!({})), READ, "listing contours"),
        (PhotoCraft, command("layer.layerStyle.contours.save", json!({"path": out("exists.svg")})), RISKY, "saving contours over a file"),
        (PhotoCraft, command("layer.layerStyle.contours.save", json!({"path": ws("c.shc")})), CHANGE, "saving contours into ~/CraftCrew"),
        // PhotoCraft 0.15: the unsaved-changes prompt answered "Don't Save"; destroying the GPU device closes the app
        (PhotoCraft, method("ui.dialog.confirm", json!({"dialog": "discard", "choice": "dontSave"})), RISKY, "Don't Save drops the changes"),
        (PhotoCraft, method("ui.dialog.confirm", json!({"dialog": "discard", "choice": "cancel"})), CHANGE, "Cancel keeps the document"),
        (PhotoCraft, method("ui.dialog.confirm", json!({"dialog": "discard"})), CHANGE, "the default saves"),
        (PhotoCraft, method("ui.dialog.confirm", json!({"dialog": 4})), CHANGE, "another dialog's OK"),
        (PhotoCraft, method("ui.gpu.simulateLoss", json!({"destroy": true})), RISKY, "destroying the device closes PhotoCraft"),
        (PhotoCraft, method("ui.gpu.simulateLoss", json!({})), CHANGE, "a simulated loss keeps it running"),
        // FigCraft 0.10: exports that write only with a path; plug-in code; settings
        (FigCraft, command("variable.export", json!({"path": out("exists.svg")})), RISKY, "variables over an existing file"),
        (FigCraft, command("variable.export", json!({"format": "css"})), READ, "variables returned, nothing written"),
        (FigCraft, command("widget.insert", json!({"plugin": "p1"})), RISKY, "a widget runs its plug-in"),
        (FigCraft, command("pref.autoSave", json!({"on": true})), RISKY, "documents then save themselves"),
        // Risky: plug-ins and code
        (VectorCraft, command("plugin.install", json!({"path": ws("p.wasm")})), RISKY, "installing a plug-in"),
        (EffectCraft, command("script.run", json!({})), RISKY, "script"),
        // A batch is as strict as its strictest step
        (
            VectorCraft,
            command("command.batch", json!({"commands": [{"command": "shape.rect"}, {"command": "file.close"}]})),
            RISKY,
            "batch with file.close",
        ),
        (
            VectorCraft,
            command("command.batch", json!({"commands": [{"command": "shape.rect"}, {"command": "layers.list"}]})),
            CHANGE,
            "batch, changes only",
        ),
    ];
    for (app, call, expect, what) in rows {
        check(&lab, app, call, expect, what);
    }
}

/// A command new in a version, suspicious and not reviewed: risky as the app's list (with the
/// reviews) classifies it, alone and as a batch step.
#[test]
fn a_command_waiting_for_review() {
    let lab = lab();
    let policy = Policy::new(&lab.workspace);
    let waiting = Classification {
        kind: craftcrew_proto::CommandKind::Risky,
        risk: Some(craftcrew_proto::Risk::Unreviewed),
        note: Some("new in 0.15.1 and not reviewed yet".into()),
    };
    let params = json!({"command": "layer.purgeAll", "params": {}});
    let call = AppCall::new("engine.execute", &params);
    let decisions: Vec<Decision> = PermissionMode::ALL.iter().map(|m| policy.decide(*m, PhotoCraft, &call, Some(&waiting))).collect();
    assert_eq!(decisions.iter().map(letter).collect::<String>(), "DNDA", "read, standard, auto, dangerous");
    let reason = "PhotoCraft wants to use `layer.purgeAll`, new in 0.15.1 and not reviewed yet";
    assert_eq!(decisions[1], Decision::NeedsApproval { reason: reason.into(), risk: Some(craftcrew_proto::Risk::Unreviewed) });
    assert_eq!(decisions[2], Decision::Deny { reason: format!("{reason} — in Auto mode risky actions are denied without asking") });

    // As a batch step: from the list when the caller gives it, else by name (an edit).
    let batch = json!({"command": "command.batch", "params": {"commands": [{"command": "layer.new"}, {"command": "layer.purgeAll"}]}});
    let call = AppCall::new("engine.execute", &batch);
    let steps = |id: &str| (id == "layer.purgeAll").then(|| waiting.clone());
    let modify = Classification { kind: craftcrew_proto::CommandKind::Modify, risk: None, note: None };
    let decide = |mode| policy.decide_with(mode, PhotoCraft, &call, Some(&modify), &steps);
    assert_eq!(decide(PermissionMode::Standard), Decision::NeedsApproval { reason: reason.into(), risk: Some(craftcrew_proto::Risk::Unreviewed) });
    assert_eq!(decide(PermissionMode::Dangerous), Decision::Allow);
    assert_eq!(policy.decide(PermissionMode::Standard, PhotoCraft, &call, Some(&modify)), Decision::Allow);
}

#[test]
fn reasons_say_what_and_why() {
    let lab = lab();
    let policy = Policy::new(&lab.workspace);
    let path = lab.outside.join("exists.svg").display().to_string();
    let params = json!({"command": "file.saveAs", "params": {"path": path}});
    let call = AppCall::new("engine.execute", &params);
    let class: Classification = classify(DesignCraft, "file.saveAs").into();
    let Decision::NeedsApproval { reason, .. } = policy.decide(PermissionMode::Standard, DesignCraft, &call, Some(&class)) else { panic!() };
    assert_eq!(
        reason,
        format!("DesignCraft: `file.saveAs` writes over an existing file ({path} already exists outside {})", lab.workspace.display())
    );
    let Decision::Deny { reason } = policy.decide(PermissionMode::Auto, DesignCraft, &call, Some(&class)) else { panic!() };
    assert!(reason.ends_with("in Auto mode risky actions are denied without asking"), "{reason}");

    let params = json!({});
    let quit = AppCall::new("app.quit", &params);
    let class: Classification = classify(PhotoCraft, "app.quit").into();
    assert_eq!(
        policy.decide(PermissionMode::Standard, PhotoCraft, &quit, Some(&class)),
        Decision::NeedsApproval {
            reason: format!("PhotoCraft: `app.quit` quits the app ({})", class.note.clone().unwrap()),
            risk: Some(craftcrew_proto::Risk::Quit)
        }
    );
    let Decision::Deny { reason } = policy.decide(PermissionMode::Read, PhotoCraft, &quit, Some(&class)) else { panic!() };
    assert_eq!(reason, "PhotoCraft: `app.quit` is a risky command, and the Read only mode allows only reading");

    let params = json!({"command": "new.command"});
    let unknown = AppCall::new("engine.execute", &params);
    let Decision::Deny { reason } = policy.decide(PermissionMode::Read, VectorCraft, &unknown, None) else { panic!() };
    assert!(reason.contains("the command `new.command` is not in this version's command list"), "{reason}");
}

#[test]
fn a_symlink_out_of_the_workspace_is_outside() {
    let lab = lab();
    std::os::unix::fs::symlink(&lab.outside, lab.workspace.join("shortcut")).unwrap();
    let params = json!({"command": "file.saveAs", "params": {"path": lab.workspace.join("shortcut/exists.svg")}});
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
