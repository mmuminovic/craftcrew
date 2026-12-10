//! The ways with tokens of the newer apps (`docs/APPS.md` › Common protocol), against
//! `fake-craft` given each way through `FAKE_AUTH`: the control client and the probe.
// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::Duration;

use craftcrew_craft::catalog::{AppToken, TokenDir, TokenStyle};
use craftcrew_craft::control::{ControlClient, ControlError};
use craftcrew_craft::probe::{Auth, probe};
use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::ChannelState;
use craftcrew_testkit::{FakeCraftConfig, SpawnAuth};
use serde_json::json;

const T: Duration = Duration::from_secs(2);
const DIRS: &[TokenDir] = &[TokenDir::Env("XDG_RUNTIME_DIR"), TokenDir::Home(".cache")];

#[test]
fn auth_first_with_the_token_from_the_environment() {
    let fake = FakeCraftConfig::new(CraftApp::VectorCraft).auth(SpawnAuth::FirstEnv { var: "GRIDCRAFT_CONTROL_TOKEN".into() }).spawn().unwrap();
    let token = fake.token().unwrap().to_owned();
    assert_eq!(probe(fake.port(), Auth::with_style(Some(TokenStyle::AuthFirstEnv), Some(&token)), T), ChannelState::Responds);
    assert_eq!(probe(fake.port(), Auth::with_style(Some(TokenStyle::AuthFirstEnv), Some("wrong")), T), ChannelState::TokenRejected);
    assert_eq!(probe(fake.port(), Auth::with_style(Some(TokenStyle::AuthFirstEnv), None), T), ChannelState::TokenMissing);

    let mut c = ControlClient::new(CraftApp::VectorCraft, fake.port(), Some(token)).with_token_style(Some(TokenStyle::AuthFirstEnv));
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["app"], "vectorcraft");
    let methods: Vec<String> = fake.requests().unwrap().iter().filter_map(|r| r["method"].as_str().map(str::to_owned)).collect();
    assert_eq!(methods.iter().rev().take(2).collect::<Vec<_>>(), ["ui.inspect", "auth"], "auth first: {methods:?}");
}

#[test]
fn vectorcraft_sends_its_token_first_when_there_is_one() {
    let fake = FakeCraftConfig::new(CraftApp::VectorCraft).auth(SpawnAuth::FirstEnv { var: "VECTORCRAFT_CONTROL_TOKEN".into() }).spawn().unwrap();
    let token = fake.token().unwrap().to_owned();
    // The catalog's way: `auth {token}` first.
    let mut c = ControlClient::new(CraftApp::VectorCraft, fake.port(), Some(token.clone()));
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["app"], "vectorcraft");
    let methods: Vec<String> = fake.requests().unwrap().iter().filter_map(|r| r["method"].as_str().map(str::to_owned)).collect();
    assert_eq!(methods.iter().rev().take(2).collect::<Vec<_>>(), ["ui.inspect", "auth"], "auth first: {methods:?}");
    // Without a token the app's refusal says what is missing, and nothing was run.
    let mut none = ControlClient::new(CraftApp::VectorCraft, fake.port(), None);
    match none.call_read("ui.inspect", json!({})) {
        Err(ControlError::NotSent { reason, .. }) => assert!(reason.starts_with("the app requires a token, and CraftCrew has none"), "{reason}"),
        other => panic!("{other:?}"),
    }
    // A VectorCraft from before the token takes the requests, whether a token comes first or not.
    let old = FakeCraftConfig::new(CraftApp::VectorCraft).spawn().unwrap();
    assert_eq!(ControlClient::new(CraftApp::VectorCraft, old.port(), Some(token)).call_read("ui.inspect", json!({})).unwrap()["app"], "vectorcraft");
    assert_eq!(ControlClient::new(CraftApp::VectorCraft, old.port(), None).call_read("ui.inspect", json!({})).unwrap()["app"], "vectorcraft");
}

#[test]
fn a_token_the_app_writes_itself_in_another_field() {
    let fake = FakeCraftConfig::new(CraftApp::VectorCraft).auth(SpawnAuth::AppFile { field: "key".into(), keeps_id: false }).spawn().unwrap();
    let token = fake.token().unwrap().to_owned();
    let file = fake.token_file().unwrap().to_owned();
    assert!(file.ends_with(format!("app-token-{}", fake.port())), "{}", file.display());

    // CraftCrew finds the file where the catalog says the app writes it.
    let dir = file.parent().unwrap().to_str().unwrap().to_owned();
    let own = AppToken { field: "key", dirs: DIRS, name: "app-token-{port}" };
    let env = |k: &str| (k == "XDG_RUNTIME_DIR").then(|| dir.clone());
    assert_eq!(own.path(fake.port(), &env).as_deref(), Some(file.as_path()));

    let style = Some(TokenStyle::AppFile(own));
    assert_eq!(probe(fake.port(), Auth::with_style(style, Some(&token)), T), ChannelState::Responds);
    assert_eq!(probe(fake.port(), Auth::with_style(style, Some("wrong")), T), ChannelState::TokenRejected);
    assert_eq!(probe(fake.port(), Auth::with_style(style, None), T), ChannelState::TokenMissing);

    let mut c = ControlClient::new(CraftApp::VectorCraft, fake.port(), Some(token.clone())).with_token_style(style);
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["app"], "vectorcraft");
    let sent = fake.requests().unwrap();
    let last = sent.last().unwrap();
    assert_eq!((last["key"].as_str(), last.get("token")), (Some(token.as_str()), None), "the token goes in `key`: {last}");
}

#[test]
fn a_refusal_that_keeps_the_id_is_not_an_app_error() {
    let fake = FakeCraftConfig::new(CraftApp::VectorCraft).auth(SpawnAuth::AppFile { field: "token".into(), keeps_id: true }).spawn().unwrap();
    let style = Some(TokenStyle::AppFile(AppToken { field: "token", dirs: DIRS, name: "app-token-{port}" }));
    assert_eq!(probe(fake.port(), Auth::with_style(style, Some("wrong")), T), ChannelState::TokenRejected);
    let mut c = ControlClient::new(CraftApp::VectorCraft, fake.port(), Some("wrong".into())).with_token_style(style);
    match c.call("engine.execute", json!({"command": "file.new", "params": {}})) {
        Err(ControlError::NotSent { reason, .. }) => assert!(reason.starts_with("token refused: unauthorized"), "{reason}"),
        other => panic!("{other:?}"),
    }
    // A change refused for its token was never taken.
    assert!(fake.requests().unwrap().iter().all(|r| r["method"] != "engine.execute" || r["token"] == "wrong"));
}

#[test]
fn every_request_in_the_token_field_from_the_environment() {
    let fake = FakeCraftConfig::new(CraftApp::VectorCraft)
        .auth(SpawnAuth::Every { field: "token".into(), var: "SOLIDCRAFT_CONTROL_TOKEN".into() })
        .spawn()
        .unwrap();
    let token = fake.token().unwrap().to_owned();
    let mut c = ControlClient::new(CraftApp::VectorCraft, fake.port(), Some(token.clone())).with_token_style(Some(TokenStyle::EveryRequest));
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["app"], "vectorcraft");
    assert_eq!(fake.requests().unwrap().last().unwrap()["token"].as_str(), Some(token.as_str()));
}
