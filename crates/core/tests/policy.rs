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
        // FilmCraft's export queue and quick export write media like file.exportMedia
        (FilmCraft, command("export.queue.add", json!({"path": out("exists.svg"), "format": "h264"})), RISKY, "queued export over an existing file"),
        (FilmCraft, command("export.queue.add", json!({"path": out("new.mp4")})), CHANGE, "queued export to a new file"),
        (FilmCraft, command("export.queue.add", json!({"path": ws("cut.mp4"), "start": true})), CHANGE, "queued export into ~/CraftCrew"),
        (FilmCraft, command("export.quick", json!({"preset": "h264", "path": out("exists.svg")})), RISKY, "quick export over an existing file"),
        (FilmCraft, command("export.quick", json!({"path": ws("cut.mp4")})), CHANGE, "quick export into ~/CraftCrew"),
        (FilmCraft, command("export.quick", json!({})), RISKY, "quick export without a path: where is unknown"),
        (FilmCraft, command("tts.preview", json!({"text": "Hi", "path": out("exists.svg")})), RISKY, "a preview written over a file"),
        (FilmCraft, command("tts.preview", json!({"text": "Hi"})), CHANGE, "a preview that is only played"),
        (FilmCraft, command("graphics.template.thumbnail", json!({"template": "t"})), READ, "a thumbnail returned, nothing written"),
        (FilmCraft, command("clip.extractAudio", json!({})), CHANGE, "extracting audio beside the media"),
        (EffectCraft, command("renderQueue.setOutput", json!({"path": out("exists.svg")})), RISKY, "a render output over an existing file"),
        (EffectCraft, command("renderQueue.setOutput", json!({"path": ws("out.mp4")})), CHANGE, "a render output in ~/CraftCrew"),
        (EffectCraft, command("renderQueue.add", json!({"comp": "Main", "output": out("exists.svg")})), RISKY, "queued render over an existing file"),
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
        // …also a batch inside a batch, and a batch called as a method
        (
            VectorCraft,
            command(
                "command.batch",
                json!({"commands": [{"command": "shape.rect"}, {"command": "command.batch", "params": {"commands": [{"command": "file.close"}]}}]}),
            ),
            RISKY,
            "a batch inside a batch with file.close",
        ),
        (VectorCraft, method("command.batch", json!({"steps": [{"id": "layers.list"}, {"id": "app.quit"}]})), RISKY, "a batch as a method"),
        (SoundCraft, method("batch", json!({"calls": [{"command": "transport.record"}]})), RISKY, "SoundCraft's calls"),
        // A batch whose step names no command cannot be checked: refused, except in Dangerous
        (
            VectorCraft,
            command("command.batch", json!({"commands": [{"command": "shape.rect"}, {"params": {}}]})),
            ['D', 'D', 'D', 'A'],
            "a nameless step",
        ),
        // A command call that names no command, or two
        (VectorCraft, ("engine.execute".into(), json!({"params": {}}), false), ['D', 'D', 'D', 'A'], "engine.execute without a command"),
        (
            VectorCraft,
            ("engine.execute".into(), json!({"command": "layers.list", "id": "app.quit"}), false),
            ['D', 'D', 'D', 'A'],
            "two commands in one call",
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

/// Every spelling of a command (`{id}`, the method `command`, `command.run`, a menu choice by
/// `id`) is decided as `engine.execute {command}` in all four modes: a documented risky command,
/// one waiting for review, an edit, a save over a file and a batch inside a batch.
#[test]
fn every_alias_is_decided_as_the_command() {
    let lab = lab();
    let policy = Policy::new(&lab.workspace);
    let waiting = Classification {
        kind: craftcrew_proto::CommandKind::Risky,
        risk: Some(craftcrew_proto::Risk::Unreviewed),
        note: Some("new in 0.15.1 and not reviewed yet".into()),
    };
    let nested = json!({"commands": [{"command": "layer.new"}, {"id": "command.batch", "params": {"steps": [{"id": "layer.purgeAll"}]}}]});
    // (command, its parameters, the classification the app's list gives it, read/standard/auto/dangerous)
    let cases: Vec<(&str, Value, Option<Classification>, &str)> = vec![
        ("app.quit", json!({}), Some(classify(PhotoCraft, "app.quit").into()), "DNDA"),
        ("file.close", json!({}), None, "DNDA"),
        ("layer.purgeAll", json!({}), Some(waiting.clone()), "DNDA"),
        ("layer.new", json!({}), Some(classify(PhotoCraft, "layer.new").into()), "DAAA"),
        ("layers.list", json!({}), Some(classify(PhotoCraft, "layers.list").into()), "AAAA"),
        ("file.saveAs", json!({"path": lab.outside.join("exists.svg")}), Some(classify(PhotoCraft, "file.saveAs").into()), "DNDA"),
        ("command.batch", nested, Some(classify(PhotoCraft, "command.batch").into()), "DNDA"),
    ];
    let steps = |id: &str| (id == "layer.purgeAll").then(|| waiting.clone());
    for (id, params, class, expected) in cases {
        let spellings: Vec<(&str, Value)> = vec![
            ("engine.execute", json!({"command": id, "params": params})),
            ("engine.execute", json!({"id": id, "params": params})),
            ("engine.execute", json!({"command_id": id, "params": params})),
            ("command", json!({"command": id, "params": params})),
            ("command", json!({"id": id, "params": params})),
            ("command.run", json!({"id": id, "params": params})),
            ("ui.menu.invoke", json!({"command": id, "params": params})),
            ("ui.menu.invoke", json!({"id": id, "params": params})),
        ];
        for (method, call_params) in &spellings {
            let call = AppCall::new(method, call_params);
            let got: String =
                PermissionMode::ALL.iter().map(|m| letter(&policy.decide_with(*m, PhotoCraft, &call, class.as_ref(), &steps))).collect();
            assert_eq!(got, expected, "{id} as {method} {call_params}");
            // What the hub sends after `normalize` is decided the same way.
            let (method, call_params) = craftcrew_core::policy::normalize(PhotoCraft, method, call_params).unwrap();
            assert_eq!(call_params["command"], id, "{method}");
            assert!(call_params.get("id").is_none() && call_params.get("command_id").is_none(), "{call_params}");
            let call = AppCall::new(&method, &call_params);
            let again: String =
                PermissionMode::ALL.iter().map(|m| letter(&policy.decide_with(*m, PhotoCraft, &call, class.as_ref(), &steps))).collect();
            assert_eq!(again, expected, "{id} as {method} {call_params} (normalized)");
        }
    }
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

/// A new file is a change wherever it goes, except where it changes how the computer or its
/// programs behave: there Standard asks, Auto refuses, and Dangerous is as it was.
#[test]
fn a_new_file_in_a_sensitive_place_is_risky() {
    let lab = lab();
    let home = lab._tmp.path().join("home");
    let own = lab._tmp.path().join("craftcrew-home");
    let material = home.join("Desktop/shoot");
    for dir in [home.join(".ssh"), home.join("Library/LaunchAgents"), home.join("Pictures"), material.clone(), own.clone()] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let policy = Policy::new(&lab.workspace).with_home(&home).with_guarded(&own);
    const CHANGE: Expect = ['D', 'A', 'A', 'A'];
    const RISKY: Expect = ['D', 'N', 'D', 'A'];
    let at_home = |rest: &str| home.join(rest).display().to_string();
    let rows: Vec<(String, Expect, &str)> = vec![
        (at_home(".zshrc"), RISKY, "among the home folder's dot-files (`~/.zshrc`)"),
        (at_home(".config/autostart/x.desktop"), RISKY, "among the home folder's dot-files (`~/.config`)"),
        (at_home(".craftcrew/skills/x/SKILL.md"), RISKY, "among the home folder's dot-files (`~/.craftcrew`)"),
        (at_home(".claude/settings.json"), RISKY, "among the home folder's dot-files (`~/.claude`)"),
        (at_home(".codex/config.toml"), RISKY, "among the home folder's dot-files (`~/.codex`)"),
        (at_home(".ssh/authorized_keys"), RISKY, "among the home folder's dot-files (`~/.ssh`)"),
        (at_home("Library/LaunchAgents/com.example.agent.plist"), RISKY, "in `~/Library/LaunchAgents`, where programs that start at login are kept"),
        (own.join("skills/x/SKILL.md").display().to_string(), RISKY, "in CraftCrew's own folder"),
        ("/Applications/Poster.app/Contents/Info.plist".into(), RISKY, "in /Applications, a folder of the system or of its programs"),
        ("/usr/local/bin/poster".into(), RISKY, "in /usr, a folder of the system or of its programs"),
        ("/etc/poster.conf".into(), RISKY, "in /etc, a folder of the system or of its programs"),
        ("/Library/LaunchDaemons/com.example.plist".into(), RISKY, "in /Library, a folder of the system or of its programs"),
        ("/System/Library/x.plist".into(), RISKY, "in /System, a folder of the system or of its programs"),
        // Places for files stay a plain change.
        (at_home("Pictures/poster.png"), CHANGE, ""),
        (material.join("poster-edit.png").display().to_string(), CHANGE, ""),
        (at_home("Library/Mobile Documents/poster.pdf"), CHANGE, ""),
        (lab.outside.join("new.svg").display().to_string(), CHANGE, ""),
        (lab.workspace.join(".drafts/new.svg").display().to_string(), CHANGE, "a dot-folder inside the workspace"),
    ];
    for (path, expect, why) in rows {
        for (app, id) in [(DesignCraft, "file.saveAs"), (VectorCraft, "document.export"), (FilmCraft, "file.exportMedia")] {
            let params = json!({"command": id, "params": {"path": path}});
            let call = AppCall::new("engine.execute", &params);
            let class: Classification = classify(app, id).into();
            for (mode, expected) in PermissionMode::ALL.iter().zip(expect) {
                let d = policy.decide(*mode, app, &call, Some(&class));
                assert_eq!(letter(&d), expected, "{app} {id} to {path} in mode {mode}: {d:?}");
                if let Decision::NeedsApproval { reason, risk } = &d {
                    assert!(reason.contains(why) && reason.contains(&path), "{reason}");
                    assert_eq!(*risk, Some(craftcrew_proto::Risk::Profile));
                }
            }
        }
        // A screenshot to a path reads the app, and still writes a file there.
        let params = json!({"path": path});
        let shot = AppCall::new("ui.screenshot", &params);
        let class: Classification = classify(PhotoCraft, "ui.screenshot").into();
        let d = policy.decide(PermissionMode::Auto, PhotoCraft, &shot, Some(&class));
        assert_eq!(letter(&d) == 'D', expect == RISKY, "a screenshot to {path}: {d:?}");
    }
    // A link in a material folder that leads into such a place is that place.
    std::os::unix::fs::symlink(home.join(".ssh"), material.join("keys")).unwrap();
    let params = json!({"command": "file.saveAs", "params": {"path": material.join("keys/authorized_keys")}});
    let call = AppCall::new("engine.execute", &params);
    let class: Classification = classify(DesignCraft, "file.saveAs").into();
    assert!(matches!(policy.decide(PermissionMode::Auto, DesignCraft, &call, Some(&class)), Decision::Deny { .. }));
    // The dot-files are those of the user's home folder, not of any folder.
    assert_eq!(policy.sensitive(&home.join("Pictures/a.png")), None);
    assert_eq!(Policy::new(&lab.workspace).sensitive(&home.join(".zshrc")), None, "another folder's dot-file");
}

/// Commands the newer app versions brought that run code, fetch from the network or delete, and
/// the writes whose file the parameters name.
#[test]
fn newer_commands_that_run_code_download_or_delete() {
    let lab = lab();
    let ws = |f: &str| lab.workspace.join(f).display().to_string();
    let out = |f: &str| lab.outside.join(f).display().to_string();
    const CHANGE: Expect = ['D', 'A', 'A', 'A'];
    const RISKY: Expect = ['D', 'N', 'D', 'A'];
    let rows: Vec<(CraftApp, Call, Expect, &str)> = vec![
        // VectorCraft: JavaScript against the open documents.
        (VectorCraft, command("script.run", json!({"source": "app.activeDocument.close()"})), RISKY, "script.run"),
        (VectorCraft, command("ui.runScript", json!({"path": ws("a.js")})), RISKY, "ui.runScript"),
        (VectorCraft, command("ui.runInstalledScript", json!({"path": "Cleanup.js"})), RISKY, "ui.runInstalledScript"),
        // EffectCraft: the plug-in library, helper programs, the Scripts folders.
        (EffectCraft, command("library.install", json!({"id": "glow"})), RISKY, "library.install"),
        (EffectCraft, command("library.update", json!({"id": "glow"})), RISKY, "library.update"),
        (EffectCraft, command("library.preview", json!({"id": "glow"})), RISKY, "library.preview"),
        (EffectCraft, command("library.refresh", json!({"catalog": "https://example.com/c.json"})), RISKY, "library.refresh"),
        (EffectCraft, command("effect.plugins.install", json!({"path": ws("x.wasm")})), RISKY, "effect.plugins.install"),
        (EffectCraft, command("effect.helpers.load", json!({})), RISKY, "effect.helpers.load"),
        (EffectCraft, command("effect.helpers.scan", json!({})), RISKY, "effect.helpers.scan"),
        (EffectCraft, command("file.runStartupScripts", json!({})), RISKY, "file.runStartupScripts"),
        (EffectCraft, command("file.runShutdownScripts", json!({})), RISKY, "file.runShutdownScripts"),
        (EffectCraft, command("library.list", json!({})), ['A', 'A', 'A', 'A'], "library.list only reads"),
        // LightCraft.
        (LightCraft, command("lens.downloadDatabase", json!({})), RISKY, "lens.downloadDatabase"),
        (LightCraft, command("app.export", json!({"dir": lab.outside, "conflict": "overwrite"})), RISKY, "export over files of a folder outside"),
        (LightCraft, command("app.export", json!({"dir": lab.outside})), CHANGE, "export into a folder outside, new names"),
        (
            LightCraft,
            command("app.export", json!({"dir": out("album"), "conflict": "overwrite"})),
            CHANGE,
            "a folder that is not there has nothing to replace",
        ),
        (LightCraft, command("app.export", json!({"dir": ws("album"), "conflict": "overwrite"})), CHANGE, "export inside ~/CraftCrew"),
        // FigCraft.
        (FigCraft, command("font.download", json!({"family": "Inter"})), RISKY, "font.download"),
        (FigCraft, command("file.save", json!({"path": out("exists.svg"), "overwrite": true})), RISKY, "save over a file outside"),
        (FigCraft, command("file.save", json!({"path": ws("screen.fig"), "overwrite": true})), CHANGE, "save inside ~/CraftCrew"),
        // DesignCraft.
        (DesignCraft, command("layout.alternate.delete", json!({"layout": "A5"})), RISKY, "layout.alternate.delete"),
        (DesignCraft, command("links.unembed", json!({"asset": 3})), RISKY, "links.unembed where the app chooses"),
        (DesignCraft, command("links.unembed", json!({"asset": 3, "dir": ws("links")})), CHANGE, "links.unembed into ~/CraftCrew"),
    ];
    for (app, call, expect, what) in rows {
        check(&lab, app, call, expect, what);
    }
}

/// Real input that quits or closes is risky as the command it stands for.
#[test]
fn quit_and_close_keys_and_the_button_that_drops_changes() {
    let lab = lab();
    const CHANGE: Expect = ['D', 'A', 'A', 'A'];
    const RISKY: Expect = ['D', 'N', 'D', 'A'];
    let rows: Vec<(CraftApp, Call, Expect, &str)> = vec![
        (VectorCraft, method("ui.key", json!({"key": "q", "modifiers": ["cmd"]})), RISKY, "Cmd+Q"),
        (FilmCraft, method("ui.key", json!({"key": "Cmd+Q"})), RISKY, "Cmd+Q as one chord"),
        (SoundCraft, method("ui.key", json!({"key": "q", "ctrl": true})), RISKY, "Ctrl+Q with flags"),
        (VectorCraft, method("ui.key", json!({"key": "F4", "modifiers": ["alt"]})), RISKY, "Alt+F4"),
        (VectorCraft, method("ui.key", json!({"key": "w", "modifiers": ["cmd"]})), RISKY, "Cmd+W"),
        (VectorCraft, method("ui.key", json!({"key": "w", "modifiers": ["cmd", "shift"]})), RISKY, "Cmd+Shift+W"),
        (VectorCraft, method("ui.key", json!({"key": "s", "modifiers": ["cmd"]})), CHANGE, "Cmd+S"),
        (VectorCraft, method("ui.key", json!({"key": "q"})), CHANGE, "typing q"),
        (VectorCraft, method("ui.key", json!({"key": "Enter"})), CHANGE, "Enter"),
        // The official servers' tools for the same.
        (LightCraft, method("press_key", json!({"key": "q", "cmd": true})), RISKY, "press_key Cmd+Q"),
        (VectorCraft, method("press_key", json!({"key": "W", "mods": {"cmd": true}})), RISKY, "press_key Cmd+W"),
        (FilmCraft, method("ui_key", json!({"key": "Cmd+Q"})), RISKY, "ui_key Cmd+Q"),
        (SoundCraft, method("key", json!({"key": "a", "cmd": true})), CHANGE, "key Cmd+A"),
        // A click that names the button.
        (LightCraft, method("click", json!({"widget": "button:quitAnyway"})), RISKY, "the official click tool on Quit Anyway"),
        (FigCraft, method("ui.click", json!({"id": "button:dontSave"})), RISKY, "a click on Don't Save by id"),
        (FigCraft, method("ui.click", json!({"id": "button:save"})), CHANGE, "a click on Save"),
        (FigCraft, method("ui.click", json!({"x": 10, "y": 20})), CHANGE, "a click by coordinates (the hub looks at the screen first)"),
    ];
    for (app, call, expect, what) in rows {
        check(&lab, app, call, expect, what);
    }
    let params = json!({"key": "q", "modifiers": ["cmd"]});
    let call = AppCall::new("ui.key", &params);
    let policy = Policy::new(&lab.workspace);
    assert_eq!(
        policy.decide(PermissionMode::Standard, VectorCraft, &call, None),
        Decision::NeedsApproval {
            reason: "VectorCraft: `ui.key` quits the app (the shortcut quits the app)".into(),
            risk: Some(craftcrew_proto::Risk::Quit)
        }
    );
    // While the prompt about unsaved work is open, any click or key may answer it.
    let over = |mode| letter(&policy.input_over_dialog(mode, VectorCraft, "saveChanges"));
    assert_eq!(PermissionMode::ALL.iter().map(|mode| over(*mode)).collect::<Vec<_>>(), ['D', 'N', 'D', 'A']);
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

/// AniCraft asks by itself: a command that would lose work or replace a file is refused by the
/// app until its params say `confirm: true`. The flag is the risk.
#[test]
fn anicraft_s_confirm_is_the_risk() {
    use CraftApp::AniCraft;
    let lab = lab();
    let ws = |f: &str| lab.workspace.join(f).display().to_string();
    let out = |f: &str| lab.outside.join(f).display().to_string();
    const READ: Expect = ['A', 'A', 'A', 'A'];
    const CHANGE: Expect = ['D', 'A', 'A', 'A'];
    const RISKY: Expect = ['D', 'N', 'D', 'A'];
    let rows: Vec<(Call, Expect, &str)> = vec![
        (command("doc.info", json!({})), READ, "reading"),
        (command("draw.rect", json!({"x": 10, "y": 10, "w": 50, "h": 40})), CHANGE, "drawing"),
        // Writing: a new file in the workspace is a change; replacing one on purpose is asked about.
        (command("file.export_gif", json!({"path": ws("intro.gif")})), CHANGE, "a new GIF in the workspace"),
        (command("file.export_gif", json!({"path": ws("exists.svg"), "confirm": true})), RISKY, "a confirmed replace, even in the workspace"),
        (
            command("file.export_gif", json!({"path": ws("intro.gif"), "confirm": true})),
            RISKY,
            "confirm on a file command is asked about whatever is there",
        ),
        (command("file.export_png_sequence", json!({"dir": ws("frames")})), CHANGE, "frames into a folder of the workspace"),
        (command("file.save", json!({"path": ws("intro.anicraft")})), CHANGE, "saving a new file"),
        (command("file.save", json!({"path": out("exists.svg")})), RISKY, "over a file outside (the app would refuse it too)"),
        (command("file.save", json!({})), RISKY, "saving in place cannot be checked"),
        (command("file.publish", json!({})), RISKY, "publish writes beside the document"),
        // Discarding: only with the flag.
        (command("file.new", json!({"width": 1280, "height": 720})), CHANGE, "a new document (the app refuses over unsaved work)"),
        (command("file.new", json!({"confirm": true})), RISKY, "dropping unsaved work"),
        (command("file.open", json!({"path": ws("intro.anicraft")})), CHANGE, "opening"),
        (command("file.open", json!({"path": ws("intro.anicraft"), "confirm": true})), RISKY, "opening over unsaved work"),
        (command("file.discard_recovery", json!({"dir": ws("r"), "session": "a", "confirm": true})), RISKY, "an autosaved document, for good"),
        // Code.
        (command("plugin.install", json!({"path": ws("wave.wasm")})), RISKY, "a plug-in"),
        (command("plugin.reload", json!({"folder": ws("plugins")})), RISKY, "plug-ins of a folder"),
        (command("plugin.run", json!({"id": "wave"})), RISKY, "a plug-in's code"),
        (command("file.export_video", json!({"path": ws("intro.mp4")})), CHANGE, "a video with the ffmpeg of the system"),
        (command("file.export_video", json!({"path": ws("intro.mp4"), "ffmpeg": "/tmp/x"})), RISKY, "the program a video export runs"),
        (command("file.import_video", json!({"path": ws("a.mp4"), "ffmpeg": "/tmp/x"})), RISKY, "`ffmpeg` on any command"),
        // An edit of the session's own document is undone with edit.undo.
        (command("layer.delete", json!({"layer": 2, "confirm": true})), CHANGE, "a confirmed edit"),
        (command("timeline.clear_keyframe", json!({"frame": 3, "confirm": true})), CHANGE, "a confirmed edit"),
        // A file command this list does not know yet, confirmed.
        (unknown_with("file.save_template", json!({"name": "intro", "confirm": true})), RISKY, "confirm on an unknown file command"),
        (unknown_with("macro.save", json!({"path": ws("m.json"), "confirm": true})), RISKY, "confirm on a saved command"),
        // Steps are decided one by one: `anicraft_run_script` (`command`) and `macro.run` (`cmd`).
        (
            method(
                "command.batch",
                json!({"steps": [{"command": "draw.rect", "params": {"x": 1}}, {"command": "file.new", "params": {"confirm": true}}]}),
            ),
            RISKY,
            "a script with a confirmed step",
        ),
        (
            method(
                "command.batch",
                json!({"steps": [{"command": "draw.rect", "params": {"x": 1}}, {"command": "file.export_png", "params": {"path": ws("f.png")}}]}),
            ),
            CHANGE,
            "a script that draws and exports a new file",
        ),
        (command("macro.run", json!({"steps": [{"cmd": "plugin.install", "params": {"path": ws("a.wasm")}}]})), RISKY, "a saved command's steps"),
        (method("command.batch", json!({"steps": [{"params": {"x": 1}}]})), ['D', 'D', 'D', 'A'], "a step that names no command"),
    ];
    for (call, expect, what) in rows {
        check(&lab, AniCraft, call, expect, what);
    }
    // The other apps are not touched by the rule: `confirm` means nothing there.
    check(&lab, VectorCraft, command("shape.rectangle", json!({"confirm": true})), CHANGE, "confirm elsewhere");
}

/// A command the app's list does not have, with parameters.
fn unknown_with(id: &str, params: Value) -> Call {
    ("engine.execute".into(), json!({"command": id, "params": params}), false)
}
