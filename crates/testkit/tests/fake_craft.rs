// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use craftcrew_proto::CraftApp;
use craftcrew_testkit::png::png_size;
use craftcrew_testkit::{FakeCraft, FakeCraftConfig, fake_craft_bin, fixture_commands, make_fake_app_bundle, spawn_fake_craft};
use serde_json::{Value, json};

/// A raw control-channel connection (the real client is a separate task).
struct Conn {
    reader: BufReader<TcpStream>,
    out: TcpStream,
    next_id: u64,
    /// The field and token every request carries (an app that makes its own, WordCraft).
    every: Option<(String, String)>,
}

impl Conn {
    fn raw(addr: &str) -> Self {
        let stream = TcpStream::connect(addr).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        Self { reader: BufReader::new(stream.try_clone().unwrap()), out: stream, next_id: 1, every: None }
    }

    /// Connected and, when the fake wants it, authenticated.
    fn open(fake: &FakeCraft) -> Self {
        let mut c = Self::raw(&fake.addr());
        if let (Some(own), Some(token)) = (craftcrew_testkit::fake_craft::Profile::of(fake.app()).own_token, fake.token()) {
            c.every = Some((own.field.to_owned(), token.to_owned()));
        } else if let (Some(_), Some(token)) = (craftcrew_testkit::fake_craft::request_token_env(fake.app()), fake.token()) {
            // FilmCraft 0.13+, SolidCraft: the token in every request.
            c.every = Some(("token".to_owned(), token.to_owned()));
        } else if let Some(token) = fake.token() {
            let r = c.call("auth", json!({"token": token}));
            assert_eq!(r["result"]["authenticated"], true, "{r}");
        }
        c
    }

    fn send_bytes(&mut self, bytes: &[u8]) {
        self.out.write_all(bytes).unwrap();
    }

    fn send(&mut self, value: &Value) {
        self.send_bytes(format!("{value}\n").as_bytes());
    }

    /// The next reply, or `None` once the server closed the connection.
    fn reply(&mut self) -> Option<Value> {
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) => None,
            Ok(_) => Some(serde_json::from_str(&line).unwrap()),
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => None,
            Err(e) => panic!("read: {e}"),
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let mut request = json!({"id": id, "method": method, "params": params});
        if let Some((field, token)) = &self.every {
            request[field.as_str()] = json!(token);
        }
        self.send(&request);
        let reply = self.reply().expect("connection closed");
        assert_eq!(reply["id"], id, "{reply}");
        reply
    }

    fn result(&mut self, method: &str, params: Value) -> Value {
        let reply = self.call(method, params);
        assert_eq!(reply["ok"], true, "{method}: {reply}");
        reply["result"].clone()
    }

    fn closed(&mut self) -> bool {
        self.reply().is_none()
    }
}

#[test]
fn inspect_commands_and_execute() {
    let fake = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
    assert!(fake.port() > 0);
    let mut c = Conn::open(&fake);

    let state = c.result("ui.inspect", json!({}));
    assert_eq!((state["app"].as_str(), state["version"].as_str(), state["fake"].as_bool()), (Some("vectorcraft"), Some("0.9.0"), Some(true)));

    let commands = c.result("engine.commands", json!({}));
    assert_eq!(commands, Value::Array(fixture_commands(CraftApp::VectorCraft)));
    let filtered = c.result("engine.commands", json!({"filter": "document.export"}));
    let ids: Vec<&str> = filtered.as_array().unwrap().iter().filter_map(|c| c["id"].as_str()).collect();
    assert_eq!(ids, ["document.export", "document.exportPdf"]);

    let r = c.result("engine.execute", json!({"command": "shape.rectangle", "params": {"x": 1, "y": 2, "width": 3, "height": 4}}));
    assert_eq!(r["command"], "shape.rectangle");
    let r = c.call("engine.execute", json!({"command": "no.such", "params": {}}));
    assert_eq!((r["ok"].as_bool(), r["error"].as_str()), (Some(false), Some("unknown command `no.such`")));
    let r = c.call("engine.execute", json!({}));
    assert_eq!(r["error"], "missing `command`");
    let r = c.call("ui.bogus", json!({}));
    assert_eq!(r["error"], "unknown method `ui.bogus`");
    // Errors keep the connection open.
    let state = c.result("ui.inspect", json!({}));
    assert_eq!(state["document"]["dirty"], true);
    assert_eq!(state["document"]["commands"][0]["command"], "shape.rectangle");
}

#[test]
fn every_app_answers_with_its_fixture() {
    for app in CraftApp::ALL {
        let fake = spawn_fake_craft(*app).unwrap();
        let mut c = Conn::open(&fake);
        // The `command.run` channel lists with `command.list`.
        let list = if craftcrew_testkit::fake_craft::Profile::of(*app).command_run { "command.list" } else { "engine.commands" };
        assert_eq!(c.result(list, json!({})), Value::Array(fixture_commands(*app)), "{app}");
        assert_eq!(c.result("ui.inspect", json!({}))["app"], app.as_str());
    }
}

/// Long work in the video and audio apps (`FAKE_JOB_MS`): FilmCraft's jobs, EffectCraft's render
/// queue, SoundCraft's blocking bounce and the reply deadline it runs past.
#[test]
fn exports_renders_and_bounces_take_their_time() {
    let ex = |command: &str, params: Value| json!({"command": command, "params": params});
    let slow = |app: CraftApp| FakeCraftConfig::new(app).env("FAKE_JOB_MS", "800").env("FAKE_REPLY_DEADLINE_MS", "300").spawn().unwrap();
    let wait_for = |c: &mut Conn, list: &str, done: &dyn Fn(&Value) -> bool| {
        let began = Instant::now();
        loop {
            let state = c.result("engine.execute", ex(list, json!({})));
            if done(&state) {
                return state;
            }
            assert!(began.elapsed() < Duration::from_secs(10), "{state}");
            std::thread::sleep(Duration::from_millis(50));
        }
    };

    // FilmCraft: a job, answered at once; its file grows and is whole at the end.
    let film = slow(CraftApp::FilmCraft);
    let mut c = Conn::open(&film);
    let movie = film.dir().join("out.mp4");
    let started = c.result("engine.execute", ex("file.exportMedia", json!({"path": movie})));
    assert_eq!(started, json!({"job": 1, "path": movie, "poll": "jobs.list", "cancel": "jobs.cancel"}));
    let jobs = c.result("engine.execute", ex("jobs.list", json!({})));
    assert_eq!((jobs["jobs"][0]["id"].as_u64(), jobs["jobs"][0]["state"].as_str()), (Some(1), Some("running")), "{jobs}");
    assert!(std::fs::read_to_string(&movie).unwrap().starts_with("partial"));
    let jobs = wait_for(&mut c, "jobs.list", &|s| s["jobs"][0]["state"] == "done");
    assert_eq!(
        (jobs["jobs"][0]["progress"].as_f64(), jobs["jobs"][0]["result"]["command"].as_str()),
        (Some(1.0), Some("file.exportMedia")),
        "{jobs}"
    );
    assert_eq!(std::fs::read_to_string(&movie).unwrap(), "fake-craft filmcraft file.exportMedia\n");
    // Waiting for it runs into the reply deadline while the job goes on; a cancelled job stays cancelled.
    let waited = c.call("engine.execute", ex("file.exportMedia", json!({"path": film.dir().join("two.mp4"), "wait": true})));
    assert_eq!((waited["ok"].as_bool(), waited["error"].as_str()), (Some(false), Some("timeout")), "{waited}");
    assert_eq!(c.result("engine.execute", ex("jobs.cancel", json!({"job": 2})))["cancelled"], true);
    std::thread::sleep(Duration::from_millis(900));
    let jobs = c.result("engine.execute", ex("jobs.list", json!({})));
    assert_eq!(jobs["jobs"][1]["state"], "cancelled", "{jobs}");
    assert!(std::fs::read_to_string(film.dir().join("two.mp4")).unwrap().starts_with("partial"));
    let gone = c.call("engine.execute", ex("jobs.cancel", json!({"job": 9})));
    assert_eq!(gone["error"], "no such job", "{gone}");

    // EffectCraft: the queue renders its items one after another.
    let effect = slow(CraftApp::EffectCraft);
    let mut c = Conn::open(&effect);
    let empty = c.call("engine.execute", ex("renderQueue.render", json!({"wait": false})));
    assert_eq!(empty["error"], "nothing to render: the queue has no queued items", "{empty}");
    let (one, two) = (effect.dir().join("one.mp4"), effect.dir().join("two.mp4"));
    assert_eq!(c.result("engine.execute", ex("renderQueue.add", json!({"output": one})))["status"], "queued");
    c.result("engine.execute", ex("renderQueue.add", json!({"output": two})));
    assert_eq!(c.result("engine.execute", ex("renderQueue.render", json!({"wait": false}))), json!({"started": true, "items": 2}));
    let queue = c.result("engine.execute", ex("renderQueue.list", json!({})));
    assert_eq!(
        (queue["rendering"].as_bool(), queue["items"][0]["status"].as_str(), queue["items"][1]["status"].as_str()),
        (Some(true), Some("rendering"), Some("queued")),
        "{queue}"
    );
    let queue = wait_for(&mut c, "renderQueue.list", &|s| s["rendering"] == false);
    assert_eq!((queue["items"][0]["status"].as_str(), queue["items"][1]["status"].as_str()), (Some("done"), Some("done")), "{queue}");
    assert_eq!(std::fs::read_to_string(&two).unwrap(), "fake-craft effectcraft renderQueue.add\n");
    // Waiting, the default, runs into the reply deadline too.
    c.result("engine.execute", ex("renderQueue.add", json!({"output": effect.dir().join("three.mp4")})));
    let waited = c.call("engine.execute", ex("renderQueue.render", json!({})));
    assert_eq!(waited["error"], "timeout", "{waited}");
    assert_eq!(c.result("engine.execute", ex("renderQueue.stop", json!({})))["stopped"], true);
    let queue = c.result("engine.execute", ex("renderQueue.list", json!({})));
    assert_eq!((queue["rendering"].as_bool(), queue["items"][2]["status"].as_str()), (Some(false), Some("userStopped")), "{queue}");

    // SoundCraft: a bounce answers only when it is done.
    let sound = FakeCraftConfig::new(CraftApp::SoundCraft).env("FAKE_JOB_MS", "400").spawn().unwrap();
    let mut c = Conn::open(&sound);
    let mix = sound.dir().join("mix.wav");
    let began = Instant::now();
    let r = c.result("engine.execute", ex("file.bounce_mix", json!({"path": mix})));
    assert!(began.elapsed() >= Duration::from_millis(400), "{:?}", began.elapsed());
    assert_eq!((r["command"].as_str(), r["path"].as_str()), (Some("file.bounce_mix"), mix.to_str()));
    assert_eq!(std::fs::read_to_string(&mix).unwrap(), "fake-craft soundcraft file.bounce_mix\n");
}

#[test]
fn opening_saving_and_exporting_move_the_document_and_write_files() {
    let fake = spawn_fake_craft(CraftApp::FilmCraft).unwrap();
    let mut c = Conn::open(&fake);
    let project = fake.dir().join("film.fcproj");
    std::fs::write(&project, "{}").unwrap();
    c.result("engine.execute", json!({"command": "file.open", "params": {"path": project}}));
    c.result("engine.execute", json!({"command": "sequence.addEdit", "params": {}}));
    let state = c.result("ui.inspect", json!({}));
    assert_eq!((state["documents"][0]["title"].as_str(), state["document"]["dirty"].as_bool()), (Some("film.fcproj"), Some(true)));

    let frame = fake.dir().join("frame.png");
    let r = c.result("engine.execute", json!({"command": "file.exportFrame", "params": {"path": frame}}));
    assert_eq!(r["path"], frame.to_str().unwrap());
    assert_eq!(png_size(&std::fs::read(&frame).unwrap()), Some((8, 6)));
    let movie = fake.dir().join("out.mp4");
    c.result("engine.execute", json!({"command": "file.exportMedia", "params": {"path": movie, "format": "h264"}}));
    assert!(std::fs::read_to_string(&movie).unwrap().contains("file.exportMedia"));

    let saved = fake.dir().join("saved.fcproj");
    c.result("engine.execute", json!({"command": "file.saveAs", "params": {"path": saved}}));
    assert!(saved.is_file());
    let state = c.result("ui.inspect", json!({}));
    assert_eq!((state["document"]["path"].as_str(), state["document"]["dirty"].as_bool()), (saved.to_str(), Some(false)));

    let r = c.call("engine.execute", json!({"command": "file.save", "params": {"path": "/nonexistent-dir/x.fcproj"}}));
    assert!(r["error"].as_str().unwrap().starts_with("cannot write /nonexistent-dir/x.fcproj"), "{r}");
}

#[test]
fn screenshots_are_small_pngs() {
    let fake = spawn_fake_craft(CraftApp::DesignCraft).unwrap();
    let mut c = Conn::open(&fake);
    let path = fake.dir().join("shot.png");
    let r = c.result("ui.screenshot", json!({"path": path}));
    assert_eq!((r["width"].as_u64(), r["height"].as_u64()), (Some(8), Some(6)));
    assert_eq!(png_size(&std::fs::read(&path).unwrap()), Some((8, 6)));
    let r = c.result("ui.screenshot", json!({}));
    assert_eq!(r["mime"], "image/png");
    // base64 of the PNG signature.
    assert!(r["base64"].as_str().unwrap().starts_with("iVBORw0KGgo"), "{r}");
    assert_eq!(c.result("ui.inspect", json!({}))["screenshots"], 2);
}

#[test]
fn photocraft_requires_auth_on_every_connection() {
    let fake = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
    let token = fake.token().unwrap().to_owned();
    assert_eq!(std::fs::read_to_string(fake.token_file().unwrap()).unwrap().trim(), token);

    let mut c = Conn::raw(&fake.addr());
    let r = c.call("ui.inspect", json!({}));
    assert_eq!((r["ok"].as_bool(), r["error"].as_str()), (Some(false), Some("authentication required")));
    assert!(c.closed());

    let mut c = Conn::raw(&fake.addr());
    let r = c.call("auth", json!({"token": "0".repeat(64)}));
    assert_eq!(r["error"], "authentication required");
    assert!(c.closed());

    let mut c = Conn::raw(&fake.addr());
    let r = c.result("auth", json!({"token": token.to_ascii_uppercase()}));
    assert_eq!(r, json!({"authenticated": true}));
    assert_eq!(c.result("ui.inspect", json!({}))["app"], "photocraft");
}

#[test]
fn a_token_file_turns_auth_on_for_any_app() {
    let fake = FakeCraftConfig::new(CraftApp::EffectCraft).token(true).spawn().unwrap();
    let mut c = Conn::raw(&fake.addr());
    assert_eq!(c.call("engine.commands", json!({}))["error"], "authentication required");
    let mut c = Conn::open(&fake);
    assert!(c.result("engine.commands", json!({})).is_array());
}

#[test]
fn a_line_that_is_not_a_request_closes_the_connection() {
    let fake = spawn_fake_craft(CraftApp::LightCraft).unwrap();
    for (line, reason) in [
        (&b"not json\n"[..], "request is not JSON"),
        (b"[1, 2]\n", "request is not a JSON object"),
        (b"{\"id\": 1}\n", "request has no string `method`"),
        (b"{\"method\": \"ui.inspect\", \"x\": \"\xff\"}\n", "request is not valid UTF-8"),
        (b"GET / HTTP/1.1\r\n", "request is not JSON"),
    ] {
        let mut c = Conn::raw(&fake.addr());
        c.send_bytes(line);
        let r = c.reply().unwrap();
        let error = r["error"].as_str().unwrap();
        assert!(error.starts_with(reason) && error.ends_with("; closing the connection"), "{error}");
        assert_eq!((r["ok"].as_bool(), r.get("id")), (Some(false), None), "no id: {r}");
        assert!(c.closed(), "{reason}");
    }
    // Blank lines are skipped.
    let mut c = Conn::raw(&fake.addr());
    c.send_bytes(b"\n\n");
    assert_eq!(c.result("ui.inspect", json!({}))["app"], "lightcraft");
}

#[test]
fn photocraft_answers_bad_json_and_stays_open() {
    let fake = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
    let mut c = Conn::open(&fake);
    c.send_bytes(b"{oops\n");
    let r = c.reply().unwrap();
    assert_eq!((r["id"].clone(), r["ok"].as_bool()), (Value::Null, Some(false)));
    assert!(r["error"].as_str().unwrap().starts_with("bad JSON: "), "{r}");
    assert_eq!(c.result("ui.inspect", json!({}))["app"], "photocraft");
}

#[test]
fn an_overlong_line_closes_the_connection() {
    let fake = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
    let mut c = Conn::raw(&fake.addr());
    // 4 MiB of content plus one byte, without a newline, so the server reads all of it.
    c.send_bytes(&vec![b'a'; (4 << 20) + 2]);
    let r = c.reply().unwrap();
    assert_eq!(r["error"], "request line longer than 4194304 bytes; closing the connection");
    assert!(c.closed());

    // Exactly 4 MiB is still a line.
    let mut c = Conn::raw(&fake.addr());
    let pad = (4 << 20) - r#"{"method":"ui.inspect","params":{},"pad":""}"#.len();
    c.send_bytes(format!("{{\"method\":\"ui.inspect\",\"params\":{{}},\"pad\":\"{}\"}}\n", "x".repeat(pad)).as_bytes());
    assert_eq!(c.reply().unwrap()["ok"], true);

    // PhotoCraft's limit is 1 MiB with the newline.
    let pc = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
    let mut c = Conn::open(&pc);
    c.send_bytes(&vec![b'a'; (1 << 20) + 1]);
    let r = c.reply().unwrap();
    assert_eq!((r["id"].clone(), r["error"].as_str()), (Value::Null, Some("request exceeds 1048576 bytes")));
    assert!(c.closed());
}

#[test]
fn idle_connections_are_closed() {
    let fake = FakeCraftConfig::new(CraftApp::FilmCraft).idle_ms(300).spawn().unwrap();
    let mut busy = Conn::open(&fake);
    let mut idle = Conn::open(&fake);
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(700) {
        busy.result("ui.inspect", json!({}));
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(idle.closed(), "idle connection still open");
    busy.result("ui.inspect", json!({}));
}

#[test]
fn at_most_sixteen_connections() {
    let fake = spawn_fake_craft(CraftApp::EffectCraft).unwrap();
    let mut open: Vec<Conn> = (0..16).map(|_| Conn::open(&fake)).collect();
    for c in &mut open {
        c.result("ui.inspect", json!({}));
    }
    let mut extra = Conn::raw(&fake.addr());
    assert_eq!(extra.reply().unwrap(), json!({"ok": false, "error": "too many control connections"}));
    assert!(extra.closed());

    drop(open.pop());
    let start = Instant::now();
    loop {
        let mut again = Conn::raw(&fake.addr());
        again.send(&json!({"id": 1, "method": "ui.inspect"}));
        match again.reply() {
            Some(r) if r["ok"] == true => break,
            _ if start.elapsed() < Duration::from_secs(5) => std::thread::sleep(Duration::from_millis(50)),
            other => panic!("no free slot after closing one: {other:?}"),
        }
    }
}

#[test]
fn photocraft_connection_limit_message() {
    let fake = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
    let _open: Vec<Conn> = (0..16).map(|_| Conn::open(&fake)).collect();
    let mut extra = Conn::raw(&fake.addr());
    assert_eq!(extra.reply().unwrap(), json!({"id": null, "ok": false, "error": "connection limit reached"}));
}

#[test]
fn every_request_is_logged() {
    let fake = spawn_fake_craft(CraftApp::DesignCraft).unwrap();
    let mut c = Conn::open(&fake);
    c.result("engine.execute", json!({"command": "file.new", "params": {"preset": "A4"}}));
    c.result("ui.menu.invoke", json!({"id": "frame.create", "params": {"rect": [0, 0, 10, 10]}}));
    c.result("ui.click", json!({"x": 1, "y": 2}));
    let mut bad = Conn::raw(&fake.addr());
    bad.send_bytes(b"nope\n");
    assert!(bad.reply().is_some());

    let requests = fake.requests().unwrap();
    let methods: Vec<&str> = requests.iter().filter_map(|r| r["method"].as_str()).collect();
    assert_eq!(methods, ["engine.execute", "ui.menu.invoke", "ui.click"]);
    assert_eq!(requests[0]["params"]["params"]["preset"], "A4");
    assert_eq!(
        fake.executed().unwrap(),
        [("file.new".to_owned(), json!({"preset": "A4"})), ("frame.create".to_owned(), json!({"rect": [0, 0, 10, 10]}))]
    );
    let log = fake.log().unwrap();
    assert_eq!(log.len(), 4);
    assert!(log.iter().all(|e| e["ts_ms"].as_u64().is_some() && e["conn"].as_u64().is_some()));
    assert_eq!(log[3]["invalid"], "nope");
}

#[test]
fn app_quit_ends_the_process() {
    let mut fake = spawn_fake_craft(CraftApp::LightCraft).unwrap();
    let mut c = Conn::open(&fake);
    assert_eq!(c.result("app.quit", json!({})), Value::Null);
    let status = fake.wait_exit(Duration::from_secs(5)).expect("still running");
    assert!(status.success());
}

#[test]
fn a_taken_port_leaves_the_app_running_without_a_channel() {
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let mut child = Command::new(fake_craft_bin().unwrap())
        .args(["--app", "designcraft", "--control", &port.to_string()])
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut first = String::new();
    BufReader::new(child.stderr.take().unwrap()).read_line(&mut first).unwrap();
    assert!(first.starts_with(&format!("designcraft: control server failed to bind 127.0.0.1:{port}")), "{first}");
    std::thread::sleep(Duration::from_millis(200));
    assert!(child.try_wait().unwrap().is_none(), "the app must keep running");
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn fake_app_bundle() {
    let dir = tempfile::tempdir().unwrap();
    let bundle = make_fake_app_bundle(dir.path(), CraftApp::VectorCraft, "0.9.1").unwrap();
    assert_eq!(bundle, dir.path().join("VectorCraft.app"));

    let info: plist::Dictionary = plist::from_file(bundle.join("Contents/Info.plist")).unwrap();
    let get = |k: &str| info.get(k).and_then(plist::Value::as_string).unwrap().to_owned();
    assert_eq!(get("CFBundleExecutable"), "VectorCraft");
    assert_eq!(get("CFBundleIdentifier"), "ai.storyteller.vectorcraft");
    assert_eq!(get("CFBundleShortVersionString"), "0.9.1");
    assert_eq!(get("CFBundleName"), "VectorCraft");

    let exe = bundle.join("Contents/MacOS/VectorCraft");
    assert_ne!(std::fs::metadata(&exe).unwrap().permissions().mode() & 0o111, 0);
    let out = Command::new(&exe).arg("--version").output().unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "vectorcraft 0.9.1\n");

    // Started the way CraftCrew starts a real app: port from the environment.
    let log = dir.path().join("log.jsonl");
    let mut child = Command::new(&exe).env("VECTORCRAFT_CONTROL_PORT", "0").env("FAKE_CRAFT_LOG", &log).stderr(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    BufReader::new(child.stderr.take().unwrap()).read_line(&mut line).unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    let mut c = Conn::raw(&format!("127.0.0.1:{port}"));
    let state = c.result("ui.inspect", json!({}));
    assert_eq!((state["app"].as_str(), state["version"].as_str()), (Some("vectorcraft"), Some("0.9.1")));
    assert_eq!(state["pid"], child.id());
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(std::fs::read_to_string(&log).unwrap().contains("ui.inspect"));
}

/// Run `fake-craft mcp` with `messages` on stdin; its replies, one per line.
fn mcp(args: &[&str], messages: &[Value]) -> Vec<Value> {
    let mut child = Command::new(fake_craft_bin().unwrap()).arg("mcp").args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for m in messages {
        writeln!(stdin, "{m}").unwrap();
    }
    drop(stdin);
    let mut out = String::new();
    child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
    assert!(child.wait().unwrap().success());
    out.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

#[test]
fn mcp_forwards_tools_to_the_app() {
    let fake = spawn_fake_craft(CraftApp::FilmCraft).unwrap();
    let port = fake.port().to_string();
    let replies = mcp(
        &["--connect", &port, "--app", "filmcraft"],
        &[
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "command_run", "arguments": {"id": "file.newProject", "params": {"name": "Demo"}}}}),
            json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "ui_screenshot", "arguments": {}}}),
            json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "command_run", "arguments": {"id": "no.such"}}}),
        ],
    );
    assert_eq!(replies.len(), 5, "the notification gets no reply: {replies:?}");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "filmcraft-cli");
    assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(), 4);
    assert_eq!(replies[2]["result"]["isError"], false);
    assert_eq!(replies[3]["result"]["content"][0]["type"], "image");
    assert_eq!(replies[4]["result"]["isError"], true);
    assert_eq!(replies[4]["result"]["content"][0]["text"], "unknown command `no.such`");
    assert_eq!(fake.executed().unwrap(), [("file.newProject".to_owned(), json!({"name": "Demo"})), ("no.such".to_owned(), json!({}))]);
}

#[test]
fn mcp_authenticates_with_the_token_file() {
    let fake = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
    let port = fake.port().to_string();
    let token_file = fake.token_file().unwrap().to_str().unwrap().to_owned();
    let replies = mcp(
        &["--connect", &port, "--app", "photocraft", "--control-token-file", &token_file],
        &[json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "ui_inspect", "arguments": {}}})],
    );
    assert_eq!(replies[0]["result"]["isError"], false, "{replies:?}");
    let methods: Vec<String> = fake.requests().unwrap().iter().filter_map(|r| r["method"].as_str().map(str::to_owned)).collect();
    assert_eq!(methods, ["auth", "ui.inspect"]);
}
