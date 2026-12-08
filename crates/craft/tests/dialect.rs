//! The `command.run` channel (TextureCraft, MaterialCraft; `docs/APPS.md` › Common protocol):
//! the control client turns CraftCrew's `engine.*` into it, against `fake-craft` speaking it.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craftcrew_craft::capabilities::{fetch, parse};
use craftcrew_craft::catalog::Dialect;
use craftcrew_craft::control::{ControlClient, ControlError, base64_decode, png_size, wire};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::FakeCraftConfig;
use serde_json::{Value, json};

fn client(port: u16) -> ControlClient {
    ControlClient::new(CraftApp::VectorCraft, port, None).with_dialect(Dialect::CommandRun)
}

#[test]
fn engine_requests_go_as_command_run() {
    let fake = FakeCraftConfig::new(CraftApp::VectorCraft).command_run(true).spawn().unwrap();
    let mut c = client(fake.port());
    c.call("engine.execute", json!({"command": "file.new", "params": {"width": 64}})).unwrap();
    let commands = fetch(&mut c).unwrap();
    assert!(!parse(CraftApp::VectorCraft, &commands).is_empty(), "the list reads like engine.commands: {commands}");

    let sent: Vec<Value> = fake.requests().unwrap();
    let methods: Vec<&str> = sent.iter().filter_map(|r| r["method"].as_str()).collect();
    assert_eq!(methods, ["command.run", "command.list"]);
    assert_eq!(sent[0]["params"], json!({"id": "file.new", "params": {"width": 64}}));

    // Without the translation the app does not know the method.
    let mut plain = ControlClient::new(CraftApp::VectorCraft, fake.port(), None);
    match plain.call_read("engine.commands", json!({})) {
        Err(ControlError::AppError { message, .. }) => assert_eq!(message, "unknown method `engine.commands`"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_screenshot_comes_back_as_base64() {
    let fake = FakeCraftConfig::new(CraftApp::VectorCraft).command_run(true).spawn().unwrap();
    let reply = client(fake.port()).call_read("ui.screenshot", json!({"path": "/nowhere/x.png"})).unwrap();
    let png = base64_decode(reply["png"].as_str().unwrap()).unwrap();
    assert_eq!(png_size(&png), Some((8, 6)));
    assert!(!std::path::Path::new("/nowhere/x.png").exists());
}

#[test]
fn only_engine_methods_are_renamed() {
    let (m, p) = wire(Dialect::CommandRun, "engine.execute", &json!({"command": "layer.add", "params": {}}));
    assert_eq!((m, p), ("command.run", Some(json!({"id": "layer.add", "params": {}}))));
    assert_eq!(wire(Dialect::CommandRun, "engine.commands", &json!({"filter": "x"})), ("command.list", None));
    assert_eq!(wire(Dialect::CommandRun, "ui.menu.invoke", &json!({"id": "ui.quit"})), ("ui.menu.invoke", None));
    assert_eq!(wire(Dialect::Engine, "engine.execute", &json!({})), ("engine.execute", None));
    // A menu choice named by `command` also carries `id`, the key these apps document.
    for dialect in [Dialect::CommandRun, Dialect::Engine] {
        let (m, p) = wire(dialect, "ui.menu.invoke", &json!({"command": "file.new", "wait": false}));
        assert_eq!((m, p), ("ui.menu.invoke", Some(json!({"command": "file.new", "id": "file.new", "wait": false}))));
    }
}
