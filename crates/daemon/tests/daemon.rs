// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use craftcrew_core::paths::Paths;
use craftcrew_daemon::{DaemonError, LockState, builtin, lock_state, run};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{DaemonStatus, PROTOCOL_VERSION};
use serde_json::{Value, json};

struct Running {
    _tmp: tempfile::TempDir,
    paths: Paths,
    thread: Option<JoinHandle<Result<(), DaemonError>>>,
}

impl Running {
    fn start() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let paths = Paths::new(tmp.path().join("home"), tmp.path().join("CraftCrew"));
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
    assert_eq!(
        status.methods,
        [
            "agents.capabilities",
            "agents.install",
            "agents.limits",
            "agents.models",
            "agents.sign_in",
            "app.call",
            "app.commands",
            "app.diff",
            "app.inspect",
            "app.read_commands",
            "app.review",
            "app.screenshot",
            "app.whats_new",
            "approvals.decide",
            "approvals.list",
            "apps.always_on",
            "apps.list",
            "apps.new_token",
            "apps.restart",
            "apps.start",
            "apps.status",
            "apps.stop",
            "apps.stop_started",
            "audit.list",
            "config.all",
            "config.get",
            "config.path",
            "config.set",
            "config.unset",
            "deps.check",
            "deps.install",
            "deps.list",
            "deps.prepare",
            "doctor",
            "exchange.clean",
            "hello",
            "hub.call",
            "hub.list",
            "images.batch",
            "media.info",
            "media.play",
            "media.playing",
            "media.poster",
            "media.stop",
            "permissions.resolve",
            "phases.cancel",
            "phases.decide",
            "phases.get",
            "phases.set_auto",
            "phases.start_next",
            "recipes.cancel",
            "recipes.get",
            "recipes.list",
            "recipes.pick",
            "recipes.preview",
            "recipes.resume",
            "recipes.run",
            "recipes.runs",
            "recipes.save",
            "recipes.validate",
            "sessions.answer",
            "sessions.create",
            "sessions.delete",
            "sessions.get",
            "sessions.handoff",
            "sessions.list",
            "sessions.rename",
            "sessions.results",
            "sessions.send",
            "sessions.set_mode",
            "sessions.set_narrator",
            "sessions.set_skills",
            "shutdown",
            "skills.check",
            "skills.discover",
            "skills.import",
            "skills.list",
            "skills.preview",
            "skills.problems",
            "status",
            "tasks.cancel",
            "tasks.cancel_all",
            "tasks.continue",
            "tasks.enqueue",
            "tasks.events",
            "tasks.get",
            "tasks.history",
            "tasks.list",
            "tasks.resume",
            "tasks.stats",
            "templates.get",
            "templates.list",
            "templates.problems",
            "transfer",
            "transfer.options",
            "tts.clear_key",
            "tts.languages",
            "tts.models",
            "tts.preview",
            "tts.preview_stop",
            "tts.say",
            "tts.set_key",
            "tts.status",
            "tts.voices",
            "updates.apply",
            "updates.list",
            "updates.prepare",
            "updates.self",
            "updates.self_apply"
        ]
    );

    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&d.paths.socket()), 0o600);
    assert_eq!(mode(d.paths.home()), 0o700);
    assert!(craftcrew_daemon::lock_file(&d.paths).is_file());

    let e = c.request("nope", Value::Null).unwrap_err();
    assert_eq!(e.to_string(), "unknown method \"nope\"");
    // `hello` is never refused over the version: the reply says which one the daemon speaks.
    let future = Client::connect(&d.paths.socket()).unwrap();
    let said = future.request("hello", json!({"protocol": 99, "client": "future"})).unwrap();
    assert_eq!(said["protocol"], PROTOCOL_VERSION);
    let e = future.request("config.get", json!({"key": "default_agent"})).unwrap_err();
    assert!(e.to_string().contains("speaks protocol 99"), "{e}");
    let e = c.request("config.get", json!({})).unwrap_err();
    assert!(e.to_string().starts_with("invalid params for config.get"), "{e}");

    d.stop().unwrap();
    assert!(!d.paths.socket().exists(), "the socket is removed on stop");
    // A child process another test thread is starting at this moment can hold the lock file
    // for an instant; the lock is free right after (as `craftcrew daemon --stop` waits for).
    let start = Instant::now();
    while lock_state(&d.paths) != LockState::Free {
        assert!(start.elapsed() < Duration::from_secs(2), "lock still held");
        std::thread::sleep(Duration::from_millis(10));
    }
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
    let e = c.request("config.set", json!({"key": "default_permission", "value": "sometimes"})).unwrap_err();
    // The message itself comes from `craftcrew_core::config`.
    assert!(e.to_string().contains("sometimes") && e.to_string().contains("default_permission"), "{e}");

    // The whole effective config at once (the Settings screen), and a key cleared again.
    c.request("config.set", json!({"key": "apps.photocraft.default_permission", "value": "read"})).unwrap();
    let all = c.request("config.all", Value::Null).unwrap();
    assert_eq!(all["config"]["default_permission"], "dangerous");
    assert_eq!(all["config"]["apps"]["photocraft"]["default_permission"], "read");
    assert_eq!(all["config"]["concurrency"]["claude"], 2);
    assert_eq!(c.request("config.unset", json!({"key": "apps.photocraft.default_permission"})).unwrap()["value"], Value::Null);
    assert_eq!(c.request("config.all", Value::Null).unwrap()["config"]["apps"]["photocraft"].get("default_permission"), None);

    // No agent is limited; PhotoCraft gets a new token, the others have none.
    let limits = c.request("agents.limits", Value::Null).unwrap();
    assert_eq!(
        limits,
        json!([{"agent": "claude", "limited_until": null}, {"agent": "codex", "limited_until": null}, {"agent": "gemini", "limited_until": null}])
    );
    let first = c.request("apps.new_token", json!({"app": "photocraft"})).unwrap();
    let path = std::path::PathBuf::from(first["path"].as_str().unwrap());
    let old = std::fs::read_to_string(&path).unwrap();
    c.request("apps.new_token", json!({"app": "photocraft"})).unwrap();
    let new = std::fs::read_to_string(&path).unwrap();
    assert!(new.trim().len() == 64 && new != old, "{old} {new}");
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(c.request("apps.new_token", json!({"app": "vectorcraft"})).unwrap_err().to_string().contains("has no control channel token"));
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
    assert_eq!(e.to_string(), format!("daemon is already running (pid {})", std::process::id()));
    // The first one is unaffected.
    d.client().request("status", Value::Null).unwrap();
}

#[test]
fn a_stale_socket_is_removed() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("home"), tmp.path().join("CraftCrew"));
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
    use craftcrew_proto::ipc::{AppStatus, Push};
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("home"), tmp.path().join("CraftCrew"));
    // A method a later task might add: announce an app to every subscriber.
    let mut registry = builtin();
    registry.add("test.announce", |d, _, _| {
        d.server.push(&Push::App(AppStatus {
            app: craftcrew_proto::CraftApp::LightCraft,
            state: craftcrew_proto::ipc::AppState::NotRunning,
            installed: true,
            path: None,
            version: Some("0.6.0".into()),
            running: false,
            pid: None,
            control_port: None,
            channel: craftcrew_proto::ipc::ChannelState::NoAnswer,
            cli_version: None,
            cli_matches: None,
            problem: None,
            started_by_craftcrew: false,
            source: craftcrew_proto::AppSource::Release,
            commit: None,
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
    assert!(matches!(push, Push::App(AppStatus { app: craftcrew_proto::CraftApp::LightCraft, .. })));
    other.request("shutdown", Value::Null).unwrap();
    thread.join().unwrap().unwrap();
}

#[test]
fn apps_list_scans_and_records_the_installed_apps() {
    use craftcrew_core::db::Db;
    use craftcrew_core::repo::list_apps;
    use craftcrew_proto::CraftApp;
    use craftcrew_proto::ipc::{AppStatus, ChannelState};

    let d = Running::start();
    let c = d.client();
    let apps_dir = d.paths.home().parent().unwrap().join("Applications");
    std::fs::create_dir_all(&apps_dir).unwrap();
    // Only fake bundles, and no default port is probed (a real app may listen there).
    c.request("config.set", json!({"key": "app_dirs", "value": apps_dir.to_str().unwrap()})).unwrap();
    for app in CraftApp::ALL {
        let port = craftcrew_testkit::unused_port();
        c.request("config.set", json!({"key": format!("apps.{app}.control_port"), "value": port.to_string()})).unwrap();
    }
    // On Linux the daemon looks for portable installs in `~/.craftcrew/apps` instead of bundles.
    let vc = if cfg!(target_os = "macos") {
        craftcrew_testkit::make_fake_app_bundle(&apps_dir, CraftApp::VectorCraft, "0.9.0").unwrap()
    } else {
        craftcrew_testkit::make_fake_portable_install(d.paths.home(), CraftApp::VectorCraft, "0.9.0").unwrap()
    };

    let all: Vec<AppStatus> = c.call("apps.list", &json!({})).unwrap();
    assert_eq!(all.len(), CraftApp::ALL.len());
    let v = &all[0];
    assert_eq!((v.app, v.installed, v.version.as_deref(), v.path.as_deref()), (CraftApp::VectorCraft, true, Some("0.9.0"), vc.to_str()));
    assert_eq!((v.running, v.channel), (false, ChannelState::NoAnswer));
    assert!(all[1..].iter().all(|s| !s.installed));

    let db = Db::open(d.paths.db_file()).unwrap();
    let rows = db.with(list_apps).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].name, rows[0].version.as_deref(), rows[0].path.as_path()), (CraftApp::VectorCraft, Some("0.9.0"), vc.as_path()));

    std::fs::remove_dir_all(&vc).unwrap();
    let all: Vec<AppStatus> = c.call("apps.list", &json!({})).unwrap();
    assert!(!all[0].installed);
    assert!(db.with(list_apps).unwrap().is_empty(), "an app that is gone leaves the table");
}

/// `hello` says which build runs and what it answers, so a client can tell its own build from
/// another and look for a method before calling it.
#[test]
fn hello_names_the_build_and_the_methods() {
    let mut d = Running::start();
    let c = d.client();
    let hello = c.hello("test").unwrap();
    assert_eq!(hello.build, craftcrew_daemon::build_id());
    let (version, hash) = hello.build.split_once('+').unwrap();
    assert_eq!(version, craftcrew_daemon::VERSION);
    assert!(hash.len() == 16 && hash.chars().all(|c| c.is_ascii_hexdigit()), "{}", hello.build);
    let status: DaemonStatus = c.call("status", &json!({})).unwrap();
    assert_eq!(hello.methods, status.methods);
    assert_eq!(status.build, hello.build);
    assert!(hello.has_method("shutdown") && hello.has_method("tasks.list") && !hello.has_method("no.such"));
    d.stop().unwrap();
}

/// A client of another protocol version gets a protocol error at once (not a timeout), is
/// answered only `status` and `shutdown`, and can stop the daemon.
#[test]
fn a_client_of_another_protocol_version_can_see_and_stop_the_daemon() {
    let mut d = Running::start();
    let c = Client::connect(&d.paths.socket()).unwrap().with_timeout(Duration::from_secs(20));
    let started = Instant::now();
    let e = c.hello_as("craftcrew 99.0.0", PROTOCOL_VERSION + 1).unwrap_err();
    assert!(matches!(e, craftcrew_ipc::IpcError::Protocol { daemon, client } if daemon == PROTOCOL_VERSION && client == PROTOCOL_VERSION + 1), "{e}");
    assert!(started.elapsed() < Duration::from_secs(5), "an answer, not a timeout");
    assert!(e.to_string().contains("craftcrew daemon --stop"), "{e}");

    // Everything else could mean something different to it: refused, with what to do.
    let e = c.request("config.get", json!({"key": "default_permission"})).unwrap_err().to_string();
    assert!(e.contains(&format!("speaks protocol {}", PROTOCOL_VERSION + 1)) && e.contains("only `status` and `shutdown`"), "{e}");
    let e = c.request("config.set", json!({"key": "default_permission", "value": "dangerous"})).unwrap_err().to_string();
    assert!(e.contains("different versions"), "{e}");

    // Another connection, of this version, is not touched by it.
    assert!(d.client().request("config.get", json!({"key": "default_permission"})).is_ok());

    let status = c.request("status", Value::Null).unwrap();
    assert_eq!((status["pid"].as_u64(), status["protocol"].as_u64()), (Some(u64::from(std::process::id())), Some(u64::from(PROTOCOL_VERSION))));
    assert_eq!(c.request("shutdown", Value::Null).unwrap(), json!({"stopping": true}));
    d.thread.take().unwrap().join().unwrap().unwrap();
    assert!(!d.paths.socket().exists(), "the daemon stopped");
    // As above: a child another test thread starts at this moment can hold the lock for an instant.
    let start = Instant::now();
    while lock_state(&d.paths) != LockState::Free {
        assert!(start.elapsed() < Duration::from_secs(2), "lock still held");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A request longer than a line may be is answered with an error that names the limit; the
/// connection and the daemon go on.
#[test]
fn an_overlong_request_gets_an_error() {
    use std::io::{BufRead, BufReader, Write};
    let mut d = Running::start();
    let mut raw = std::os::unix::net::UnixStream::connect(d.paths.socket()).unwrap();
    let mut lines = BufReader::new(raw.try_clone().unwrap());
    let mut big = br#"{"id":5,"method":"config.set","params":{"key":"default_agent","value":""#.to_vec();
    big.extend(std::iter::repeat_n(b'a', (32 << 20) + 16));
    big.extend_from_slice(b"\"}}\n");
    raw.write_all(&big).unwrap();
    let mut line = String::new();
    lines.read_line(&mut line).unwrap();
    let answer: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(answer["id"], 5);
    assert!(answer["error"]["message"].as_str().unwrap().contains("the request is longer than 32 MiB"), "{answer}");

    raw.write_all(b"{\"id\":6,\"method\":\"status\"}\n").unwrap();
    line.clear();
    lines.read_line(&mut line).unwrap();
    let answer: Value = serde_json::from_str(&line).unwrap();
    assert_eq!((answer["id"].as_u64(), answer["result"]["pid"].as_u64()), (Some(6), Some(u64::from(std::process::id()))));
    d.stop().unwrap();
}
