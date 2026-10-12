// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use orkestar_core::paths::Paths;
use orkestar_daemon::{DaemonError, LockState, builtin, lock_state, run};
use orkestar_ipc::Client;
use orkestar_proto::ipc::{DaemonStatus, PROTOCOL_VERSION};
use serde_json::{Value, json};

struct Running {
    _tmp: tempfile::TempDir,
    paths: Paths,
    thread: Option<JoinHandle<Result<(), DaemonError>>>,
}

impl Running {
    fn start() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let paths = Paths::new(tmp.path().join("home"), tmp.path().join("Orkestar"));
        Self::start_in(tmp, paths)
    }

    fn start_in(tmp: tempfile::TempDir, paths: Paths) -> Self {
        let p = paths.clone();
        let thread = std::thread::spawn(move || run(p, builtin()));
        let start = Instant::now();
        while Client::connect(&paths.socket()).is_err() {
            assert!(start.elapsed() < Duration::from_secs(5), "daemon did not start");
            std::thread::sleep(Duration::from_millis(10));
        }
        Self { _tmp: tmp, paths, thread: Some(thread) }
    }

    fn client(&self) -> Client {
        let c = Client::connect(&self.paths.socket()).unwrap();
        c.hello("test").unwrap();
        c
    }

    /// Ask it to stop and wait for `run` to return.
    fn stop(&mut self) -> Result<(), DaemonError> {
        self.client().request("shutdown", Value::Null).unwrap();
        self.thread.take().unwrap().join().unwrap()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if self.thread.is_some() {
            let _ = self.stop();
        }
    }
}

#[test]
fn hello_status_and_permissions() {
    let mut d = Running::start();
    let c = d.client();
    let hello = c.hello("test").unwrap();
    assert_eq!((hello.protocol, hello.pid), (PROTOCOL_VERSION, std::process::id()));

    let status: DaemonStatus = c.call("status", &json!({})).unwrap();
    assert_eq!(status.pid, std::process::id());
    assert_eq!(status.socket, d.paths.socket().display().to_string());
    assert!(status.connections >= 1 && status.uptime_ms >= 0);
    assert_eq!(status.methods, ["config.get", "config.path", "config.set", "hello", "shutdown", "status"]);

    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&d.paths.socket()), 0o600);
    assert_eq!(mode(d.paths.home()), 0o700);
    assert!(orkestar_daemon::lock_file(&d.paths).is_file());

    let e = c.request("nope", Value::Null).unwrap_err();
    assert_eq!(e.to_string(), "nepoznata metoda „nope“");
    let e = c.request("hello", json!({"protocol": 99, "client": "budućnost"})).unwrap_err();
    assert!(e.to_string().contains("govori protokol 99"), "{e}");
    let e = c.request("config.get", json!({})).unwrap_err();
    assert!(e.to_string().starts_with("neispravni parametri za config.get"), "{e}");

    d.stop().unwrap();
    assert!(!d.paths.socket().exists(), "the socket is removed on stop");
    assert_eq!(lock_state(&d.paths), LockState::Free);
}

#[test]
fn config_goes_through_the_daemon() {
    let d = Running::start();
    let c = d.client();
    let path = c.request("config.path", Value::Null).unwrap();
    assert_eq!(path["path"], d.paths.config_file().display().to_string());
    assert_eq!(c.request("config.get", json!({"key": "default_permission"})).unwrap()["value"], "standard");
    assert_eq!(c.request("config.set", json!({"key": "default_permission", "value": "dangerous"})).unwrap()["value"], "dangerous");
    assert_eq!(c.request("config.get", json!({"key": "apps.photocraft.control_port"})).unwrap()["value"], Value::Null);
    let e = c.request("config.set", json!({"key": "default_permission", "value": "ponekad"})).unwrap_err();
    assert!(e.to_string().starts_with("neispravna vrednost „ponekad“ za „default_permission“"), "{e}");
}

#[test]
fn three_clients_at_once() {
    let d = Arc::new(Running::start());
    let keys = ["concurrency.global", "concurrency.claude", "concurrency.codex"];
    let workers: Vec<_> = keys
        .iter()
        .enumerate()
        .map(|(n, key)| {
            let d = Arc::clone(&d);
            let key = (*key).to_owned();
            std::thread::spawn(move || {
                let c = d.client();
                for i in 1..=30u32 {
                    let status: DaemonStatus = c.call("status", &json!({})).unwrap();
                    assert!(status.connections >= 1);
                    let value = (n as u32 + 1) * 100 + i;
                    c.request("config.set", json!({"key": key, "value": value.to_string()})).unwrap();
                    assert_eq!(c.request("config.get", json!({"key": key})).unwrap()["value"], value.to_string());
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    // No update was lost: each client's last value is in the file.
    let c = d.client();
    for (n, key) in keys.iter().enumerate() {
        assert_eq!(c.request("config.get", json!({"key": key})).unwrap()["value"], ((n + 1) * 100 + 30).to_string());
    }
}

#[test]
fn a_second_daemon_refuses_to_start() {
    let d = Running::start();
    assert_eq!(lock_state(&d.paths), LockState::Held { pid: Some(std::process::id()) });
    let e = run(d.paths.clone(), builtin()).unwrap_err();
    assert!(matches!(e, DaemonError::AlreadyRunning { pid: Some(p) } if p == std::process::id()), "{e:?}");
    assert_eq!(e.to_string(), format!("daemon već radi (pid {})", std::process::id()));
    // The first one is unaffected.
    d.client().request("status", Value::Null).unwrap();
}

#[test]
fn a_stale_socket_is_removed() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("home"), tmp.path().join("Orkestar"));
    paths.ensure_home().unwrap();
    // A socket file left behind by a daemon that died.
    drop(UnixListener::bind(paths.socket()).unwrap());
    assert!(paths.socket().exists());
    assert!(Client::connect(&paths.socket()).is_err());
    let mut d = Running::start_in(tmp, paths);
    d.client().request("status", Value::Null).unwrap();
    d.stop().unwrap();
}

#[test]
fn removing_the_socket_stops_the_daemon() {
    let mut d = Running::start();
    std::fs::remove_file(d.paths.socket()).unwrap();
    let thread = d.thread.take().unwrap();
    let start = Instant::now();
    while !thread.is_finished() {
        assert!(start.elapsed() < Duration::from_secs(5), "daemon still running");
        std::thread::sleep(Duration::from_millis(50));
    }
    thread.join().unwrap().unwrap();
}

#[test]
fn pushes_reach_subscribed_clients() {
    use orkestar_proto::ipc::{AppStatus, Push};
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("home"), tmp.path().join("Orkestar"));
    // A method a later task might add: announce an app to every subscriber.
    let mut registry = builtin();
    registry.add("test.announce", |d, _, _| {
        d.server.push(&Push::App(AppStatus {
            app: orkestar_proto::CraftApp::LightCraft,
            installed: true,
            version: Some("0.6.0".into()),
            running: false,
            control_port: None,
            connected: false,
        }));
        Ok(Value::Null)
    });
    let p = paths.clone();
    let thread = std::thread::spawn(move || run(p, registry));
    let start = Instant::now();
    let listener = loop {
        if let Ok(c) = Client::connect(&paths.socket()) {
            break c;
        }
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(10));
    };
    let rx = listener.subscribe().unwrap();
    let other = Client::connect(&paths.socket()).unwrap();
    other.request("test.announce", Value::Null).unwrap();
    let push = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(matches!(push, Push::App(AppStatus { app: orkestar_proto::CraftApp::LightCraft, .. })));
    other.request("shutdown", Value::Null).unwrap();
    thread.join().unwrap().unwrap();
}
