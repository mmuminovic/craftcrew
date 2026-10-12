// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::process::{Command, Stdio};

use common::{Sandbox, sandbox_with_apps};
use orkestar_core::db::Db;
use orkestar_core::repo::list_capabilities;
use orkestar_proto::CraftApp;
use orkestar_testkit::{make_fake_app_bundle, set_fake_bundle_commands};
use serde_json::{Value, json};

fn stderr(out: &std::process::Output) -> String {
    assert!(!out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The versions of `app` whose commands are stored.
fn stored_versions(s: &Sandbox, app: CraftApp) -> Vec<String> {
    let db = Db::open(s.home().join("orkestar.db")).unwrap();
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
    let out = stderr(&s.ork(&["app", "vectorcraft", "commands"]));
    assert!(out.contains("za VectorCraft 0.9.0 nema sačuvanih komandi (sačuvane verzije: nijedna)"), "{out}");
    assert!(out.contains("`ork apps start vectorcraft`"), "{out}");

    // Starting it reads the list.
    s.ok(&["apps", "start", "vectorcraft"]);
    assert_eq!(stored_versions(&s, CraftApp::VectorCraft), ["0.9.0"]);
    let out = s.ok(&["app", "vectorcraft", "commands"]);
    let mut lines = out.lines();
    let head = lines.next().unwrap();
    assert!(head.starts_with("VectorCraft 0.9.0: 11 komandi (čitanje 0, izmena 5, rizično 6); pročitano 20"), "{head}");
    assert!(head.ends_with(" UTC"), "{head}");
    assert_eq!(lines.next(), Some(""));
    let rows: Vec<&str> = lines.collect();
    assert_eq!(rows.len(), 11);
    assert_eq!(rows[0], "rizično  document.export     Export Document — piše preko postojećeg fajla: piše fajl i bez pitanja zamenjuje postojeći");
    assert!(rows.contains(&"izmena   shape.rectangle     Rectangle"), "{rows:#?}");
    assert!(rows.contains(&"rizično  file.revert         Revert — odbacuje nesačuvane izmene: uz `confirmed: true` bez pitanja"), "{rows:#?}");

    let out = s.ok(&["app", "vectorcraft", "commands", "--filter", "SAVE"]);
    assert!(out.starts_with("VectorCraft 0.9.0: 2 od 11 komandi (filter „SAVE“; čitanje 0, izmena 0, rizično 2)"), "{out}");
    let json: Value = serde_json::from_str(&s.ok(&["app", "vectorcraft", "commands", "--json"])).unwrap();
    assert_eq!((json["version"].as_str(), json["total"].as_u64()), (Some("0.9.0"), Some(11)));
    let close = json["commands"].as_array().unwrap().iter().find(|c| c["id"] == "file.close").unwrap();
    assert_eq!(
        (close["kind"].as_str(), close["risk"].as_str(), close["basis"].as_str()),
        (Some("risky"), Some("discard"), Some("docs/APLIKACIJE.md"))
    );

    // An update: the next start reads the new version's list; the old one stays.
    s.ok(&["apps", "stop", "vectorcraft"]);
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.10.0").unwrap();
    set_fake_bundle_commands(&bundle, &next_version_commands()).unwrap();
    let out = stderr(&s.ork(&["app", "vectorcraft", "commands"]));
    assert!(out.contains("za VectorCraft 0.10.0 nema sačuvanih komandi (sačuvane verzije: 0.9.0)"), "{out}");
    s.ok(&["apps", "start", "vectorcraft"]);
    assert_eq!(stored_versions(&s, CraftApp::VectorCraft), ["0.10.0", "0.9.0"]);
    s.ok(&["apps", "stop", "vectorcraft"]);

    // Both stay readable without the app.
    assert!(s.ok(&["app", "vectorcraft", "commands"]).starts_with("VectorCraft 0.10.0: 4 komande (čitanje 1, izmena 2, rizično 1)"));
    assert!(s.ok(&["app", "vectorcraft", "commands", "--version", "0.9.0"]).starts_with("VectorCraft 0.9.0: 11 komandi"));
    let out = s.ok(&["app", "vectorcraft", "diff", "0.9.0", "0.10.0"]);
    let expected = "\
VectorCraft 0.9.0 → 0.10.0: 2 nove, 9 uklonjenih, 1 promenjena

+ čitanje  layer.list  Layers
+ izmena   shape.star  Star
";
    assert!(out.starts_with(expected), "{out}");
    assert!(out.contains("\n- izmena   shape.rectangle     Rectangle\n"), "{out}");
    assert!(out.ends_with("~ izmena   file.new  parametri\n"), "{out}");
    let diff: Value = serde_json::from_str(&s.ok(&["app", "vectorcraft", "diff", "0.9.0", "0.10.0", "--json"])).unwrap();
    assert_eq!(diff["added"].as_array().unwrap().len(), 2);
    assert_eq!(diff["changed"][0]["new"]["params"], "{name?, width?, height?, artboards?}");
    assert_eq!(s.ok(&["app", "vectorcraft", "diff", "0.9.0", "0.9.0"]), "VectorCraft 0.9.0 → 0.9.0: komande su iste\n");
    let out = stderr(&s.ork(&["app", "vectorcraft", "diff", "0.8.0", "0.10.0"]));
    assert!(
        out.contains("za VectorCraft 0.8.0 nema sačuvanih komandi (sačuvane verzije: 0.10.0, 0.9.0)")
            || out.contains("(sačuvane verzije: 0.9.0, 0.10.0)"),
        "{out}"
    );

    // `--refresh` needs the running app.
    let out = stderr(&s.ork(&["app", "vectorcraft", "commands", "--refresh"]));
    assert!(out.contains("VectorCraft 0.10.0: komande nisu pročitane (VectorCraft ne radi"), "{out}");
    let _ = ports;
}

#[test]
fn an_update_is_noticed_on_the_next_connection() {
    let (s, apps, ports) = sandbox_with_apps();
    let bundle = make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    s.ok(&["apps", "start", "vectorcraft"]);
    s.ok(&["app", "vectorcraft", "inspect"]);
    s.ok(&["apps", "stop", "vectorcraft"]);

    // Updated and opened outside Orkestar on the same port (as with `ork apps always-on`).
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
    assert!(out.contains("izmena   shape.star  Star"), "{out}");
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
PhotoCraft 0.7.0: 3 od 12 komandi (filter „file.close“; čitanje 0, izmena 0, rizično 3)";
    assert!(out.starts_with(expected), "{out}");
    assert!(out.contains("rizično  file.closeOthers  Close Others — odbacuje nesačuvane izmene: preko engine.execute ne pita\n"), "{out}");
    // `--refresh` reads it again from the running app.
    assert!(s.ok(&["app", "photocraft", "commands", "--refresh"]).starts_with("PhotoCraft 0.7.0: 12 komandi"));
    s.ok(&["apps", "stop", "photocraft"]);
}
