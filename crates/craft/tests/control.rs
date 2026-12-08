// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use craftcrew_craft::control::{ControlClient, ControlError, JobProgress};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::{FakeCraftConfig, spawn_fake_craft};
use serde_json::{Value, json};

/// A scripted channel: each connection gets `script(n, line)` for every request line read, and
/// the connection is closed when it returns `None`. Counts the request lines.
struct Mock {
    port: u16,
    requests: Arc<AtomicUsize>,
}

impl Mock {
    fn start(script: impl Fn(usize, &Value) -> Option<Vec<String>> + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&requests);
        let script = Arc::new(script);
        std::thread::spawn(move || {
            for (n, stream) in listener.incoming().enumerate() {
                let Ok(stream) = stream else { continue };
                let (counter, script) = (Arc::clone(&counter), Arc::clone(&script));
                std::thread::spawn(move || serve(n, stream, &counter, &*script));
            }
        });
        Self { port, requests }
    }

    fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }
}

fn serve(n: usize, stream: TcpStream, counter: &AtomicUsize, script: &dyn Fn(usize, &Value) -> Option<Vec<String>>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut out = stream;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return;
        }
        counter.fetch_add(1, Ordering::SeqCst);
        let request: Value = serde_json::from_str(&line).unwrap();
        match script(n, &request) {
            Some(replies) => {
                for r in replies {
                    if writeln!(out, "{r}").is_err() {
                        return;
                    }
                }
            }
            None => return,
        }
    }
}

fn ok(id: &Value, result: Value) -> String {
    json!({"id": id, "ok": true, "result": result}).to_string()
}

#[test]
fn speaks_the_protocol_with_a_fake_app() {
    let fake = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
    let mut c = ControlClient::new(CraftApp::VectorCraft, fake.port(), None);
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["app"], "vectorcraft");
    let r = c.call("engine.execute", json!({"command": "shape.rectangle", "params": {"x": 1}})).unwrap();
    assert_eq!(r["command"], "shape.rectangle");
    let e = c.call("engine.execute", json!({"command": "nope"})).unwrap_err();
    assert_eq!(e, ControlError::AppError { app: CraftApp::VectorCraft, method: "engine.execute".into(), message: "unknown command `nope`".into() });
    // One connection for all of it.
    let conns: Vec<u64> = fake.log().unwrap().iter().filter_map(|e| e["conn"].as_u64()).collect();
    assert!(conns.windows(2).all(|w| w[0] == w[1]), "{conns:?}");
}

#[test]
fn photocraft_authenticates_on_every_connection() {
    let fake = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
    let token = fake.token().unwrap().to_owned();
    let mut c = ControlClient::new(CraftApp::PhotoCraft, fake.port(), Some(token));
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["app"], "photocraft");
    c.disconnect();
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["app"], "photocraft");
    let methods: Vec<String> = fake.requests().unwrap().iter().filter_map(|r| r["method"].as_str().map(str::to_owned)).collect();
    assert_eq!(methods, ["auth", "ui.inspect", "auth", "ui.inspect"]);

    let e = ControlClient::new(CraftApp::PhotoCraft, fake.port(), None).call("ui.inspect", json!({})).unwrap_err();
    assert!(matches!(&e, ControlError::NotSent { reason, .. } if reason.contains("has none")), "{e}");
    let e = ControlClient::new(CraftApp::PhotoCraft, fake.port(), Some("0".repeat(64))).call("ui.inspect", json!({})).unwrap_err();
    assert!(e.to_string().starts_with("PhotoCraft: the request was not sent (token refused"), "{e}");
}

#[test]
fn filmcraft_sends_its_token_in_every_request() {
    let fake = FakeCraftConfig::new(CraftApp::FilmCraft).token(true).spawn().unwrap();
    let token = fake.token().unwrap().to_owned();
    let mut c = ControlClient::new(CraftApp::FilmCraft, fake.port(), Some(token.clone()));
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["app"], "filmcraft");
    c.call("engine.execute", json!({"command": "sequence.addEdit", "params": {}})).unwrap();
    let sent: Vec<(String, String)> = fake
        .requests()
        .unwrap()
        .iter()
        .map(|r| (r["method"].as_str().unwrap_or_default().to_owned(), r["token"].as_str().unwrap_or_default().to_owned()))
        .collect();
    assert_eq!(sent, [("ui.inspect".to_owned(), token.clone()), ("engine.execute".to_owned(), token)], "no `auth` request");

    let e = ControlClient::new(CraftApp::FilmCraft, fake.port(), None).call("engine.execute", json!({})).unwrap_err();
    assert!(matches!(&e, ControlError::NotSent { reason, .. } if reason.contains("has none")), "{e}");
    let e = ControlClient::new(CraftApp::FilmCraft, fake.port(), Some("0".repeat(64))).call("engine.execute", json!({})).unwrap_err();
    assert!(e.to_string().starts_with("FilmCraft: the request was not sent (token refused"), "{e}");
}

#[test]
fn a_connection_the_app_closed_is_replaced_before_sending() {
    let fake = FakeCraftConfig::new(CraftApp::FilmCraft).idle_ms(200).spawn().unwrap();
    let mut c = ControlClient::new(CraftApp::FilmCraft, fake.port(), None);
    c.call("engine.execute", json!({"command": "file.newProject", "params": {"name": "A"}})).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    // The app dropped the idle connection; the edit goes out on a new one, exactly once.
    c.call("engine.execute", json!({"command": "sequence.addEdit", "params": {}})).unwrap();
    assert_eq!(fake.executed().unwrap().len(), 2);
    let conns: Vec<u64> = fake.log().unwrap().iter().filter_map(|e| e["conn"].as_u64()).collect();
    assert_eq!(conns.len(), 2);
    assert_ne!(conns[0], conns[1]);
    assert_eq!(c.connections(), 2, "the daemon sees that the app was reached anew");
}

#[test]
fn an_idle_close_announced_without_id_is_seen_before_sending() {
    // LightCraft 0.12+: an error line without `id`, then the close. The edit goes out once, at
    // once, on a new connection: `call` does not try again, so a stale send would fail.
    let fake = FakeCraftConfig::new(CraftApp::LightCraft).idle_ms(200).spawn().unwrap();
    let mut c = ControlClient::new(CraftApp::LightCraft, fake.port(), None);
    c.call("engine.execute", json!({"command": "photo.rate", "params": {"rating": 3}})).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    c.call("engine.execute", json!({"command": "photo.rate", "params": {"rating": 3}})).unwrap();
    assert_eq!(fake.executed().unwrap().len(), 2);
    assert_eq!(c.connections(), 2);
}

/// Accept one connection on `listener`, with a reader over it.
fn accept(listener: &TcpListener) -> (BufReader<TcpStream>, TcpStream) {
    let (stream, _) = listener.accept().unwrap();
    (BufReader::new(stream.try_clone().unwrap()), stream)
}

fn read_request(reader: &mut BufReader<TcpStream>) -> Value {
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    serde_json::from_str(&line).unwrap()
}

#[test]
fn an_idle_close_line_already_buffered_counts_before_the_socket_closes() {
    // The reply and the idle-close line come in one write, and the socket is still open: the line
    // sits in the client's buffer, where a peek at the socket does not see it.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        let (mut reader, mut out) = accept(&listener);
        let req = read_request(&mut reader);
        let idle = json!({"ok": false, "error": "control connection idle read timed out; closing the connection"});
        write!(out, "{}\n{idle}\n", ok(&req["id"], json!("first"))).unwrap();
        let (mut reader2, mut out2) = accept(&listener);
        let req = read_request(&mut reader2);
        writeln!(out2, "{}", ok(&req["id"], json!("second"))).unwrap();
        released.recv().unwrap();
        drop(out);
    });
    let mut c = ControlClient::new(CraftApp::LightCraft, port, None);
    assert_eq!(c.call("engine.execute", json!({})).unwrap(), "first");
    assert_eq!(c.call("engine.execute", json!({})).unwrap(), "second");
    assert_eq!(c.connections(), 2);
    release.send(()).unwrap();
    server.join().unwrap();
}

#[test]
fn a_late_reply_waiting_before_sending_keeps_the_connection() {
    // The first request times out; its late reply and half of another line wait on the
    // connection when the second request goes out. Neither means the app closed it.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (timed_out, wait_timeout) = std::sync::mpsc::channel::<()>();
    let (written, wait_written) = std::sync::mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        let (mut reader, mut out) = accept(&listener);
        read_request(&mut reader);
        wait_timeout.recv().unwrap();
        write!(out, "{}\n{{\"ok\": false, \"error\": \"half\", ", ok(&json!(1), json!("late"))).unwrap();
        written.send(()).unwrap();
        let req = read_request(&mut reader);
        write!(out, "\"id\": 1}}\n{}\n", ok(&req["id"], json!("on time"))).unwrap();
        // Keep the connection until the client is done.
        let _ = reader.read_line(&mut String::new());
    });
    let mut c = ControlClient::new(CraftApp::VectorCraft, port, None).with_reply_timeout(Duration::from_millis(200));
    let e = c.call("engine.execute", json!({})).unwrap_err();
    assert!(matches!(&e, ControlError::MaybeApplied { reason, .. } if reason.contains("no reply")), "{e:?}");
    timed_out.send(()).unwrap();
    wait_written.recv().unwrap();
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(c.call("engine.execute", json!({})).unwrap(), "on time");
    assert_eq!(c.connections(), 1, "the same connection");
    c.disconnect();
    server.join().unwrap();
}

#[test]
fn nothing_listening_means_not_sent() {
    // A port free a moment ago may meanwhile be taken by some other process; whatever answers,
    // nothing was sent. Some port stays silent.
    let refused = (0..5).any(|_| {
        let e = ControlClient::new(CraftApp::LightCraft, craftcrew_testkit::unused_port(), None).call("engine.execute", json!({})).unwrap_err();
        assert!(matches!(e, ControlError::NotSent { .. }), "{e:?}");
        e.to_string().starts_with("LightCraft: the request was not sent (no connection to 127.0.0.1:")
    });
    assert!(refused);
}

#[test]
fn an_edit_is_never_sent_twice() {
    // The first connection takes the request and drops; later ones answer.
    let mock = Mock::start(|n, req| (n > 0).then(|| vec![ok(&req["id"], json!("done"))]));
    let mut c = ControlClient::new(CraftApp::DesignCraft, mock.port, None);
    let e = c.call("engine.execute", json!({"command": "frame.create"})).unwrap_err();
    assert!(matches!(e, ControlError::MaybeApplied { .. }), "{e:?}");
    assert!(e.to_string().ends_with("the operation may have been carried out — check the document"), "{e}");
    assert_eq!(mock.requests(), 1, "not resent");
    // The next call reconnects.
    assert_eq!(c.call("engine.execute", json!({})).unwrap(), "done");
}

#[test]
fn a_read_is_tried_once_more() {
    let mock = Mock::start(|n, req| (n > 0).then(|| vec![ok(&req["id"], json!({"tool": "selection"}))]));
    let mut c = ControlClient::new(CraftApp::DesignCraft, mock.port, None);
    assert_eq!(c.call_read("ui.inspect", json!({})).unwrap()["tool"], "selection");
    assert_eq!(mock.requests(), 2);

    // But only once.
    let never = Mock::start(|_, _| None);
    let e = ControlClient::new(CraftApp::DesignCraft, never.port, None).call_read("ui.inspect", json!({})).unwrap_err();
    assert!(matches!(e, ControlError::MaybeApplied { .. }), "{e:?}");
    assert_eq!(never.requests(), 2);
}

#[test]
fn replies_to_other_requests_are_skipped() {
    // A reply to someone else's id and a line that is not JSON come first.
    let mock = Mock::start(|_, req| Some(vec![ok(&json!(999), json!("theirs")), "not json".into(), ok(&req["id"], json!("mine"))]));
    let mut c = ControlClient::new(CraftApp::EffectCraft, mock.port, None);
    assert_eq!(c.call("engine.execute", json!({})).unwrap(), "mine");
    assert_eq!(c.call("engine.execute", json!({})).unwrap(), "mine");
}

#[test]
fn no_reply_in_time_is_maybe_applied_and_the_late_reply_is_skipped() {
    // The first request is answered late (after the next one arrives), the second at once.
    let mock = Mock::start(|_, req| {
        let id = req["id"].as_u64().unwrap();
        if id == 1 { Some(vec![]) } else { Some(vec![ok(&json!(1), json!("late")), ok(&req["id"], json!("on time"))]) }
    });
    let mut c = ControlClient::new(CraftApp::VectorCraft, mock.port, None).with_reply_timeout(Duration::from_millis(300));
    let e = c.call("engine.execute", json!({})).unwrap_err();
    assert!(matches!(&e, ControlError::MaybeApplied { reason, .. } if reason.contains("no reply")), "{e:?}");
    assert_eq!(c.call("engine.execute", json!({})).unwrap(), "on time");
    assert_eq!(mock.requests(), 2);
}

/// A channel that answers every connection with one id-less refusal line and closes it; with
/// `read_first` it reads the request before closing.
fn refusing(read_first: bool) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut s = stream.unwrap();
            let _ = writeln!(s, "{}", json!({"ok": false, "error": "too many control connections"}));
            if read_first {
                let _ = BufReader::new(&s).read_line(&mut String::new());
            }
        }
    });
    port
}

#[test]
fn a_refusal_without_id_means_not_sent() {
    let e = ControlClient::new(CraftApp::VectorCraft, refusing(true), None).call("engine.execute", json!({})).unwrap_err();
    assert_eq!(e, ControlError::NotSent { app: CraftApp::VectorCraft, reason: "too many control connections".into() });

    // As VectorCraft does at its limit: the line, then close, without reading. The request may
    // cross the close and be answered by a reset, which drops the line; it was not taken either way.
    let port = refusing(false);
    for _ in 0..20 {
        let e = ControlClient::new(CraftApp::VectorCraft, port, None).call("engine.execute", json!({})).unwrap_err();
        assert!(
            matches!(&e, ControlError::NotSent { reason, .. } if reason == "too many control connections" || reason.contains("before it read")),
            "{e:?}"
        );
    }
}

#[test]
fn long_photocraft_commands_run_as_jobs() {
    let fake = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
    let mut c = ControlClient::new(CraftApp::PhotoCraft, fake.port(), fake.token().map(str::to_owned));
    let r = c.call("engine.execute", json!({"command": "file.new", "params": {"width": 10}})).unwrap();
    assert_eq!(r["command"], "file.new", "the job's result, not `{{job, pending}}`");
    let requests = fake.requests().unwrap();
    let execute = requests.iter().find(|r| r["method"] == "engine.execute").unwrap();
    assert_eq!(execute["params"]["wait"], false);
    assert!(requests.iter().any(|r| r["method"] == "jobs.list"));
    let e = c.call("engine.execute", json!({"command": "nope"})).unwrap_err();
    assert!(matches!(&e, ControlError::AppError { message, .. } if message == "unknown command `nope`"), "{e:?}");
    // An explicit `wait` is left alone.
    let r = c.call("engine.execute", json!({"command": "file.close", "wait": true})).unwrap();
    assert_eq!(r["command"], "file.close");
}

/// A fake video app whose long work takes `job_ms`, and a client whose reply deadline is
/// shorter than that: waiting on one reply would end as `MaybeApplied`.
fn slow(app: CraftApp, job_ms: u64) -> (craftcrew_testkit::FakeCraft, ControlClient) {
    let fake = FakeCraftConfig::new(app).env("FAKE_JOB_MS", &job_ms.to_string()).env("FAKE_REPLY_DEADLINE_MS", "1500").spawn().unwrap();
    let client = ControlClient::new(app, fake.port(), fake.token().map(str::to_owned))
        .with_reply_timeout(Duration::from_millis(1000))
        .with_slow_reply_timeout(Duration::from_millis(2000))
        .with_file_quiet(Duration::from_millis(600));
    (fake, client)
}

/// The requests that ran `command` through `engine.execute`.
fn executed(fake: &craftcrew_testkit::FakeCraft, command: &str) -> Vec<Value> {
    fake.requests().unwrap().into_iter().filter(|r| r["method"] == "engine.execute" && r["params"]["command"] == command).collect()
}

#[test]
fn a_filmcraft_export_longer_than_the_reply_deadline_is_followed_as_a_job() {
    let (fake, mut c) = slow(CraftApp::FilmCraft, 3000);
    let movie = fake.dir().join("film.mp4");
    let seen: Mutex<Vec<JobProgress>> = Mutex::new(Vec::new());
    let began = Instant::now();
    // The caller asks to wait: it is still started as a job.
    let r = c
        .call_following("engine.execute", json!({"command": "file.exportMedia", "params": {"path": movie, "format": "h264", "wait": true}}), &|p| {
            seen.lock().unwrap().push(p.clone());
            true
        })
        .unwrap();
    assert!(began.elapsed() >= Duration::from_millis(2900), "{:?}", began.elapsed());
    assert_eq!(r["path"], movie.to_str().unwrap(), "{r}");
    assert_eq!(r["command"], "file.exportMedia", "the job's result: {r}");
    assert_eq!(std::fs::read_to_string(&movie).unwrap(), "fake-craft filmcraft file.exportMedia\n", "the whole file, not its first bytes");

    let sent = executed(&fake, "file.exportMedia");
    assert_eq!(sent.len(), 1, "never sent twice: {sent:?}");
    assert_eq!(sent[0]["params"]["params"]["wait"], false);
    assert!(executed(&fake, "jobs.list").len() >= 3);

    let seen = seen.into_inner().unwrap();
    assert!(seen.len() >= 2, "{seen:?}");
    assert!(seen.iter().all(|p| p.app == CraftApp::FilmCraft && p.command == "file.exportMedia" && p.job.as_deref() == Some("1")), "{seen:?}");
    let last = seen.last().unwrap();
    assert!(last.fraction.is_some_and(|f| f > 0.2 && f < 1.0), "{last:?}");
    assert!(last.text().starts_with("FilmCraft: file.exportMedia "), "{}", last.text());
}

#[test]
fn a_cancelled_or_failed_job_is_an_error() {
    let (fake, mut c) = slow(CraftApp::FilmCraft, 20_000);
    let movie = fake.dir().join("film.mp4");
    let (port, token) = (fake.port(), fake.token().map(str::to_owned));
    let cancel = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        let mut other = ControlClient::new(CraftApp::FilmCraft, port, token);
        other.call("engine.execute", json!({"command": "jobs.cancel", "params": {"job": 1}})).unwrap();
    });
    let e = c.call("engine.execute", json!({"command": "file.exportMedia", "params": {"path": movie}})).unwrap_err();
    cancel.join().unwrap();
    assert!(
        matches!(&e, ControlError::AppError { method, message, .. } if method == "file.exportMedia" && message == "job 1 was cancelled"),
        "{e:?}"
    );
    assert_eq!(executed(&fake, "file.exportMedia").len(), 1);

    let failing = FakeCraftConfig::new(CraftApp::FilmCraft).env("FAKE_JOB_MS", "400").env("FAKE_JOB_FAIL", "encoder: disk full").spawn().unwrap();
    let mut c = ControlClient::new(CraftApp::FilmCraft, failing.port(), failing.token().map(str::to_owned));
    let e = c.call("engine.execute", json!({"command": "file.exportMedia", "params": {"path": failing.dir().join("x.mp4")}})).unwrap_err();
    assert!(matches!(&e, ControlError::AppError { message, .. } if message == "encoder: disk full"), "{e:?}");
}

#[test]
fn a_job_the_caller_starts_itself_is_picked_up_by_wait() {
    let (fake, mut c) = slow(CraftApp::FilmCraft, 2500);
    let movie = fake.dir().join("own.mp4");
    // `wait: false` from the caller: the reply is the job, at once.
    let began = Instant::now();
    let started = c.call("engine.execute", json!({"command": "file.exportMedia", "params": {"path": movie, "wait": false}})).unwrap();
    assert!(began.elapsed() < Duration::from_millis(1000), "{:?}", began.elapsed());
    assert_eq!((started["job"].as_u64(), started["poll"].as_str()), (Some(1), Some("jobs.list")), "{started}");
    assert_eq!(executed(&fake, "jobs.list").len(), 0);

    // Too short a wait says the job goes on, and how to follow it.
    let e = c.wait(Some(&started["job"]), None, Duration::from_millis(600), &|_| true).unwrap_err();
    assert!(matches!(&e, ControlError::JobTimeout { job, .. } if job == "job 1"), "{e:?}");
    assert!(e.to_string().contains("jobs.cancel"), "{e}");

    let r = c.wait(Some(&started["job"]), Some(&movie), Duration::from_secs(20), &|_| true).unwrap();
    assert_eq!(r["command"], "file.exportMedia", "{r}");
    assert_eq!(r["file"]["bytes"], 38, "{r}");
    assert_eq!(executed(&fake, "file.exportMedia").len(), 1);

    // Whoever follows may stop following; the job is left alone.
    let other = fake.dir().join("left.mp4");
    let e = c.call_following("engine.execute", json!({"command": "file.exportMedia", "params": {"path": other}}), &|_| false).unwrap_err();
    assert!(matches!(&e, ControlError::JobLeft { job, .. } if job == "job 2"), "{e:?}");
    let jobs = c.call_read("engine.execute", json!({"command": "jobs.list", "params": {}})).unwrap();
    assert_eq!(jobs["jobs"][1]["state"], "running", "{jobs}");
}

#[test]
fn an_effectcraft_render_is_started_and_followed_through_its_queue() {
    let (fake, mut c) = slow(CraftApp::EffectCraft, 2500);
    let movie = fake.dir().join("intro.mp4");
    c.call("engine.execute", json!({"command": "renderQueue.add", "params": {"format": "h264", "output": movie}})).unwrap();
    let looks = AtomicUsize::new(0);
    let began = Instant::now();
    let r = c
        .call_following("engine.execute", json!({"command": "renderQueue.render", "params": {"wait": true}}), &|p| {
            assert_eq!((p.command.as_str(), p.job.as_deref()), ("renderQueue.render", None));
            looks.fetch_add(1, Ordering::SeqCst);
            true
        })
        .unwrap();
    assert!(began.elapsed() >= Duration::from_millis(2400), "{:?}", began.elapsed());
    assert_eq!((r["rendering"].as_bool(), r["items"][0]["status"].as_str()), (Some(false), Some("done")), "{r}");
    assert_eq!(r["items"][0]["output"], movie.to_str().unwrap());
    assert_eq!(std::fs::read_to_string(&movie).unwrap(), "fake-craft effectcraft renderQueue.add\n");
    let sent = executed(&fake, "renderQueue.render");
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0]["params"]["params"]["wait"], false);
    assert!(looks.load(Ordering::SeqCst) >= 2);

    // A render that is stopped is an error, and so is one that fails.
    let second = fake.dir().join("second.mp4");
    c.call("engine.execute", json!({"command": "renderQueue.add", "params": {"output": second}})).unwrap();
    let (port, token) = (fake.port(), fake.token().map(str::to_owned));
    let stop = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        ControlClient::new(CraftApp::EffectCraft, port, token).call("engine.execute", json!({"command": "renderQueue.stop", "params": {}})).unwrap();
    });
    let e = c.call("engine.execute", json!({"command": "renderQueue.render"})).unwrap_err();
    stop.join().unwrap();
    assert!(matches!(&e, ControlError::AppError { message, .. } if message == "the render was stopped before it finished"), "{e:?}");

    let failing = FakeCraftConfig::new(CraftApp::EffectCraft).env("FAKE_JOB_MS", "300").env("FAKE_JOB_FAIL", "out of memory").spawn().unwrap();
    let mut c = ControlClient::new(CraftApp::EffectCraft, failing.port(), failing.token().map(str::to_owned));
    c.call("engine.execute", json!({"command": "renderQueue.add", "params": {"output": failing.dir().join("x.mp4")}})).unwrap();
    let e = c.call("engine.execute", json!({"command": "renderQueue.render", "params": {}})).unwrap_err();
    assert!(matches!(&e, ControlError::AppError { message, .. } if message == "the render failed: out of memory"), "{e:?}");
}

/// An app whose channel listens before it is ready refuses every request with "still starting;
/// send the request again". The client does that: the first call is answered, not failed.
#[test]
fn a_request_to_an_app_that_is_still_starting_is_sent_again() {
    let fake = FakeCraftConfig::new(CraftApp::FilmCraft).env("FAKE_STARTING_MS", "3000").spawn().unwrap();
    let began = Instant::now();
    let mut client = ControlClient::new(CraftApp::FilmCraft, fake.port(), None);
    let list = client.call_read("engine.commands", json!({})).unwrap();
    assert!(began.elapsed() >= Duration::from_millis(2500), "it waited for the app: {:?}", began.elapsed());
    assert!(list.as_array().is_some_and(|c| !c.is_empty()), "the command list was read: {list}");
    // A change goes through the same way, and runs once.
    let slow = FakeCraftConfig::new(CraftApp::FilmCraft).env("FAKE_STARTING_MS", "1200").spawn().unwrap();
    let mut client = ControlClient::new(CraftApp::FilmCraft, slow.port(), None);
    client.call("engine.execute", json!({"command": "sequence.addEdit", "params": {"time": 1}})).unwrap();
    let state = client.call_read("ui.inspect", json!({})).unwrap();
    assert_eq!(state["document"]["commands"].as_array().map(Vec::len), Some(1), "{state}");
    // An app that never gets ready: the wait has an end, and the error is the app's own.
    let never = FakeCraftConfig::new(CraftApp::VectorCraft).env("FAKE_STARTING_MS", "600000").spawn().unwrap();
    let mut client = ControlClient::new(CraftApp::VectorCraft, never.port(), None).with_starting_wait(Duration::from_millis(600));
    let began = Instant::now();
    let err = client.call_read("ui.inspect", json!({})).unwrap_err();
    assert!(matches!(&err, ControlError::AppError { message, .. } if message.contains("still starting")), "{err}");
    assert!(began.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_soundcraft_bounce_outlives_the_reply_deadline() {
    // Shorter than the long reply deadline: the reply itself comes.
    let (fake, mut c) = slow(CraftApp::SoundCraft, 1300);
    let mix = fake.dir().join("mix.wav");
    let r = c.call("engine.execute", json!({"command": "file.bounce_mix", "params": {"path": mix, "format": "wav"}})).unwrap();
    assert_eq!(r["command"], "file.bounce_mix", "{r}");

    // Longer than the app's own deadline: it answers `timeout`, and the file is followed.
    let (fake, mut c) = slow(CraftApp::SoundCraft, 3000);
    let mix = fake.dir().join("long.wav");
    let began = Instant::now();
    let r = c.call("engine.execute", json!({"command": "file.bounce_mix", "params": {"path": mix, "format": "wav"}})).unwrap();
    assert!(began.elapsed() >= Duration::from_millis(2900), "{:?}", began.elapsed());
    assert_eq!((r["path"].as_str(), r["bytes"].as_u64()), (mix.to_str(), Some(38)), "{r}");
    assert_eq!(std::fs::read_to_string(&mix).unwrap(), "fake-craft soundcraft file.bounce_mix\n");
    assert_eq!(executed(&fake, "file.bounce_mix").len(), 1);
}
