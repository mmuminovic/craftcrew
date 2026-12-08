// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::process::{Command, Stdio};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{Capabilities, CommandsSource, get_capabilities, list_capabilities, put_capabilities};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::{fake_craft_bin, make_fake_app_bundle, set_fake_bundle_commands};
use serde_json::{Value, json};

fn stderr(out: &std::process::Output) -> String {
    assert!(!out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The versions of `app` whose commands are stored.
fn stored_versions(s: &Sandbox, app: CraftApp) -> Vec<String> {
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let mut versions: Vec<String> = db.with(|c| list_capabilities(c, app)).unwrap().into_iter().map(|c| c.version).collect();
    versions.sort();
    versions
}

/// What VectorCraft 0.10.0 can do in these tests: `shape.rectangle` gone, `shape.star` new,
/// `file.new` with another parameter, `layer.list` new.
fn next_version_commands() -> Vec<Value> {
    vec![
        json!({"id": "file.new", "label": "New…", "menu": ["File"], "shortcut": "Cmd+N", "params": "{name?, width?, height?, artboards?}", "enabled": true}),
        json!({"id": "file.close", "label": "Close", "menu": ["File"], "shortcut": "Cmd+W", "params": "{index?}", "enabled": true}),
        json!({"id": "shape.star", "label": "Star", "menu": ["Object"], "shortcut": null, "params": "{points?}", "enabled": true}),
        json!({"id": "layer.list", "label": "Layers", "menu": [], "shortcut": null, "params": "{}", "enabled": true}),
    ]
}

#[test]
fn commands_are_read_on_connecting_and_kept_per_version() {
    let (s, apps, ports) = sandbox_with_apps();
    let bundle = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    let out = stderr(&s.craftcrew(&["app", "vectorcraft", "commands"]));
    assert!(out.contains("no commands stored for VectorCraft 0.9.0 (stored versions: none)"), "{out}");
    assert!(out.contains("`craftcrew apps start vectorcraft`"), "{out}");

    // Starting it reads the list.
    s.ok(&["apps", "start", "vectorcraft"]);
    assert_eq!(stored_versions(&s, CraftApp::VectorCraft), ["0.9.0"]);
    let out = s.ok(&["app", "vectorcraft", "commands"]);
    let mut lines = out.lines();
    let head = lines.next().unwrap();
    assert!(head.starts_with("VectorCraft 0.9.0: 11 commands (read 0, modify 5, risky 6); read 20"), "{head}");
    assert!(head.ends_with(" UTC"), "{head}");
    assert_eq!(lines.next(), Some(""));
    let rows: Vec<&str> = lines.collect();
    assert_eq!(rows.len(), 11);
    assert_eq!(
        rows[0],
        "risky    document.export     Export Document — writes over an existing file: writes a file and replaces an existing one without asking"
    );
    assert!(rows.contains(&"modify   shape.rectangle     Rectangle"), "{rows:#?}");
    assert!(rows.contains(&"risky    file.revert         Revert — drops unsaved changes: with `confirmed: true` without asking"), "{rows:#?}");

    let out = s.ok(&["app", "vectorcraft", "commands", "--filter", "SAVE"]);
    assert!(out.starts_with("VectorCraft 0.9.0: 2 of 11 commands (filter \"SAVE\"; read 0, modify 0, risky 2)"), "{out}");
    let json: Value = serde_json::from_str(&s.ok(&["app", "vectorcraft", "commands", "--json"])).unwrap();
    assert_eq!((json["version"].as_str(), json["total"].as_u64()), (Some("0.9.0"), Some(11)));
    let close = json["commands"].as_array().unwrap().iter().find(|c| c["id"] == "file.close").unwrap();
    assert_eq!((close["kind"].as_str(), close["risk"].as_str(), close["basis"].as_str()), (Some("risky"), Some("discard"), Some("docs/APPS.md")));

    // An update: the next start reads the new version's list; the old one stays.
    s.ok(&["apps", "stop", "vectorcraft"]);
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.10.0").unwrap();
    set_fake_bundle_commands(&bundle, &next_version_commands()).unwrap();
    let out = stderr(&s.craftcrew(&["app", "vectorcraft", "commands"]));
    assert!(out.contains("no commands stored for VectorCraft 0.10.0 (stored versions: 0.9.0)"), "{out}");
    s.ok(&["apps", "start", "vectorcraft"]);
    assert_eq!(stored_versions(&s, CraftApp::VectorCraft), ["0.10.0", "0.9.0"]);
    s.ok(&["apps", "stop", "vectorcraft"]);

    // Both stay readable without the app.
    assert!(s.ok(&["app", "vectorcraft", "commands"]).starts_with("VectorCraft 0.10.0: 4 commands (read 1, modify 2, risky 1)"));
    assert!(s.ok(&["app", "vectorcraft", "commands", "--version", "0.9.0"]).starts_with("VectorCraft 0.9.0: 11 commands"));
    let out = s.ok(&["app", "vectorcraft", "diff", "0.9.0", "0.10.0"]);
    let expected = "\
VectorCraft 0.9.0 → 0.10.0: 2 new, 9 removed, 1 changed

+ read     layer.list  Layers
+ modify   shape.star  Star
";
    assert!(out.starts_with(expected), "{out}");
    assert!(out.contains("\n- modify   shape.rectangle     Rectangle\n"), "{out}");
    assert!(out.ends_with("~ modify   file.new  parameters\n"), "{out}");
    let diff: Value = serde_json::from_str(&s.ok(&["app", "vectorcraft", "diff", "0.9.0", "0.10.0", "--json"])).unwrap();
    assert_eq!(diff["added"].as_array().unwrap().len(), 2);
    assert_eq!(diff["changed"][0]["new"]["params"], "{name?, width?, height?, artboards?}");
    assert_eq!(s.ok(&["app", "vectorcraft", "diff", "0.9.0", "0.9.0"]), "VectorCraft 0.9.0 → 0.9.0: the commands are the same\n");
    let out = stderr(&s.craftcrew(&["app", "vectorcraft", "diff", "0.8.0", "0.10.0"]));
    assert!(
        out.contains("no commands stored for VectorCraft 0.8.0 (stored versions: 0.10.0, 0.9.0)") || out.contains("(stored versions: 0.9.0, 0.10.0)"),
        "{out}"
    );

    // `--refresh` needs the running app.
    let out = stderr(&s.craftcrew(&["app", "vectorcraft", "commands", "--refresh"]));
    assert!(out.contains("VectorCraft 0.10.0: commands were not read (VectorCraft is not running"), "{out}");
    let _ = ports;
}

#[test]
fn an_update_is_noticed_on_the_next_connection() {
    let (s, apps, ports) = sandbox_with_apps();
    let bundle = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["app", "vectorcraft", "inspect"]);
    s.ok(&["apps", "stop", "vectorcraft"]);

    // Updated and opened outside CraftCrew on the same port (as with `craftcrew apps always-on`).
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.10.0").unwrap();
    set_fake_bundle_commands(&bundle, &next_version_commands()).unwrap();
    let mut app =
        Command::new(bundle.join("Contents/MacOS/VectorCraft")).args(["--control", &ports[0].to_string()]).stderr(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    std::io::BufRead::read_line(&mut std::io::BufReader::new(app.stderr.take().unwrap()), &mut line).unwrap();
    assert!(line.contains("listening"), "{line}");

    // The daemon's next call reaches it on a new connection and reads the new list.
    assert_eq!(stored_versions(&s, CraftApp::VectorCraft), ["0.9.0"]);
    s.ok(&["app", "vectorcraft", "inspect"]);
    assert_eq!(stored_versions(&s, CraftApp::VectorCraft), ["0.10.0", "0.9.0"]);
    let out = s.ok(&["app", "vectorcraft", "commands", "--filter", "star"]);
    assert!(out.contains("modify   shape.star  Star"), "{out}");
    app.kill().unwrap();
    app.wait().unwrap();
}

#[test]
fn a_list_read_from_the_cli_is_replaced_at_the_first_connection() {
    let (s, apps, ports) = sandbox_with_apps();
    let bundle = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["app", "vectorcraft", "inspect"]);
    s.ok(&["apps", "stop", "vectorcraft"]);

    // Installed outside the daemon's sight with its list read headless (as after `craftcrew update`),
    // then opened on the same port.
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.10.0").unwrap();
    set_fake_bundle_commands(&bundle, &next_version_commands()).unwrap();
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let headless = Capabilities {
        app: CraftApp::VectorCraft,
        version: "0.10.0".into(),
        commands: json!([{"id": "file.new", "label": "New…", "menu": ["File"]}]),
        tools: Some(json!([{"name": "command_list", "craftcrew": {"kind": "read", "risk": null}}])),
        fetched_at: 1,
        source: CommandsSource::Cli,
    };
    db.with(|c| put_capabilities(c, &headless)).unwrap();
    let mut app =
        Command::new(bundle.join("Contents/MacOS/VectorCraft")).args(["--control", &ports[0].to_string()]).stderr(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    std::io::BufRead::read_line(&mut std::io::BufReader::new(app.stderr.take().unwrap()), &mut line).unwrap();
    assert!(line.contains("listening"), "{line}");

    s.ok(&["app", "vectorcraft", "inspect"]);
    let caps = db.with(|c| get_capabilities(c, CraftApp::VectorCraft, "0.10.0")).unwrap().unwrap();
    assert_eq!(caps.source, CommandsSource::App);
    assert_eq!(caps.commands.as_array().unwrap().len(), 4, "the app's own list");
    assert_eq!(caps.tools, headless.tools, "the tools stay");

    // The app's own list is never replaced again, by a connection or by a headless list.
    s.ok(&["app", "vectorcraft", "inspect"]);
    assert!(db.with(|c| get_capabilities(c, CraftApp::VectorCraft, "0.10.0")).unwrap().unwrap().fetched_at == caps.fetched_at);
    app.kill().unwrap();
    app.wait().unwrap();
}

#[test]
fn photocraft_commands_over_its_token() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    s.ok(&["apps", "start", "photocraft"]);
    let out = s.ok(&["app", "photocraft", "commands", "--filter", "file.close"]);
    let expected = "\
PhotoCraft 0.7.0: 3 of 14 commands (filter \"file.close\"; read 0, modify 0, risky 3)";
    assert!(out.starts_with(expected), "{out}");
    assert!(out.contains("risky    file.closeOthers  Close Others — drops unsaved changes: does not ask through engine.execute\n"), "{out}");
    // `--refresh` reads it again from the running app.
    assert!(s.ok(&["app", "photocraft", "commands", "--refresh"]).starts_with("PhotoCraft 0.7.0: 14 commands"));
    s.ok(&["apps", "stop", "photocraft"]);
}

/// `--headless`: the installed version's list read on demand from its `<app>-cli` (here
/// TextureCraft, never run with its channel), in a scratch HOME; the app is never opened.
#[test]
fn a_list_read_headless_on_demand_never_opens_the_app() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::TextureCraft, "0.4.0").unwrap();
    let e = stderr(&s.craftcrew(&["app", "texturecraft", "commands", "--headless"]));
    assert!(e.contains("texturecraft-cli is not installed (`craftcrew install-cli texturecraft` installs it)"), "{e}");

    // `fake-craft` as texturecraft-cli 0.4.0, logging its arguments and HOME.
    let bin = s.home().join("bin/texturecraft/0.4.0");
    std::fs::create_dir_all(&bin).unwrap();
    let cli = bin.join("texturecraft-cli");
    std::fs::write(
        &cli,
        format!(
            "#!/bin/sh\ncase \"$1\" in\n  -V|--version) echo \"texturecraft-cli 0.4.0\" ;;\n  *) printf '%s\\t%s\\n' \"$*\" \"$HOME\" >> \"$(dirname \"$0\")/calls.log\"; exec '{}' \"$@\" --app texturecraft ;;\nesac\n",
            fake_craft_bin().unwrap().display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&cli, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();

    let out = s.ok(&["app", "texturecraft", "commands", "--headless"]);
    assert!(out.starts_with("TextureCraft 0.4.0: 19 commands ("), "{out}");
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let caps = db.with(|c| get_capabilities(c, CraftApp::TextureCraft, "0.4.0")).unwrap().unwrap();
    assert_eq!(caps.source, CommandsSource::Cli);
    assert!(caps.tools.as_ref().unwrap().as_array().unwrap().iter().any(|t| t["name"] == "command_list"), "{:?}", caps.tools);
    let probe = s.home().join("cache/headless-probe/texturecraft-0.4.0");
    assert_eq!(
        std::fs::read_to_string(bin.join("calls.log")).unwrap(),
        format!(
            "mcp --automation-read-root {files} --automation-write-root {files}\t{home}\n",
            files = probe.join("files").display(),
            home = probe.join("home").display()
        )
    );
    assert!(!probe.exists(), "the scratch folder is deleted");
    // Stored, so it is there without the CLI too.
    assert!(s.ok(&["app", "texturecraft", "commands"]).starts_with("TextureCraft 0.4.0: 19 commands ("));

    // The app's own list (with the window's commands) is read again headless but kept.
    let own = Capabilities {
        app: CraftApp::TextureCraft,
        version: "0.4.0".into(),
        commands: json!([{"id": "file.open", "label": "Open…", "menu": ["File"]}]),
        tools: caps.tools.clone(),
        fetched_at: 1,
        source: CommandsSource::App,
    };
    db.with(|c| put_capabilities(c, &own)).unwrap();
    assert!(s.ok(&["app", "texturecraft", "commands", "--headless"]).starts_with("TextureCraft 0.4.0: 19 commands ("));
    let kept = db.with(|c| get_capabilities(c, CraftApp::TextureCraft, "0.4.0")).unwrap().unwrap();
    assert_eq!((kept.source, kept.fetched_at), (CommandsSource::App, 1));
    assert_eq!(std::fs::read_to_string(bin.join("calls.log")).unwrap().lines().count(), 2);

    // Only the installed version, and not together with `--refresh`.
    let e = stderr(&s.craftcrew(&["app", "texturecraft", "commands", "--headless", "--version", "0.3.0"]));
    assert!(e.contains("TextureCraft 0.3.0 is not installed (installed: 0.4.0)"), "{e}");
    assert!(!s.craftcrew(&["app", "texturecraft", "commands", "--headless", "--refresh"]).status.success());

    // The window was never asked or started.
    let (headless, window): (Vec<Value>, Vec<Value>) = s.app_requests().into_iter().partition(|e| e.get("headless").is_some());
    assert!(window.is_empty(), "the window was asked: {window:?}");
    assert_eq!(headless.len(), 2, "{headless:?}");
    assert!(headless.iter().all(|e| e["tool"] == "command_list"), "{headless:?}");
    let apps: Value = serde_json::from_str(&s.ok(&["apps", "--json"])).unwrap();
    let texture = apps.as_array().unwrap().iter().find(|a| a["app"] == "texturecraft").unwrap();
    assert_eq!(texture["running"], false, "{texture}");
}
