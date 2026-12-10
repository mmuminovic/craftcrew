//! The control channel client: one connection to one app on `127.0.0.1`, JSON lines
//! (`docs/APPS.md` › Common protocol).
//!
//! What is safe to repeat decides everything:
//! - a request that may have reached the app is never sent again by itself: a broken
//!   connection or a missing reply is [`ControlError::MaybeApplied`] ("the operation may have
//!   been carried out — check the document");
//! - a connection that could not be made (or `auth` that failed) is
//!   [`ControlError::NotSent`]: nothing happened in the app;
//! - [`ControlClient::call_read`], for methods that only read, may try once more on a fresh
//!   connection.
//!
//! A connection the app has closed is noticed before sending and replaced, so it never turns an
//! edit into `MaybeApplied`: before each request, whatever already waits on the connection is
//! read without blocking. An end of stream, or an error line without `id` (LightCraft 0.12+ sends
//! one when it closes a connection idle for 5 minutes), means the app gave the connection up;
//! PhotoCraft (30 s) and FigCraft (60 s) close idle connections without a word, so for them the
//! connection is also replaced after `IDLE_RECONNECT`. Replies whose `id` is not the request's
//! (late answers to an earlier request) are skipped, before sending and while waiting.
//!
//! Work that takes minutes is never waited for on one reply (every channel answers `timeout`
//! after 60 to 120 s while the work goes on). It is started and then followed
//! ([`crate::catalog::Follow`]): PhotoCraft's jobs through its method `jobs.list`, FilmCraft's
//! through its command `jobs.list`, EffectCraft's render queue through `renderQueue.list`, and a
//! SoundCraft bounce through the file it writes. Following only reads, so nothing is sent twice;
//! [`ControlClient::call_following`] reports each look at a running job, and
//! [`ControlClient::wait`] picks up a job that is already running.

use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use craftcrew_proto::CraftApp;
use serde_json::{Map, Value, json};

use crate::catalog::{Dialect, Follow, TokenStyle, entry, follow, follows};
use crate::probe::{is_auth_failure, request_with};

/// How long a request waits for its reply: below the apps' own 60 s deadline, so this
/// client's error is the one the caller sees.
pub const REPLY_TIMEOUT: Duration = Duration::from_secs(55);
/// How long a long job (`"wait": false`) is followed through `jobs.list`.
pub const JOB_TIMEOUT: Duration = Duration::from_secs(600);
/// The reply deadline for an app whose channel waits up to 120 s itself (a bake in TextureCraft,
/// MaterialCraft), so its own timeout answers first.
pub const LONG_REPLY_TIMEOUT: Duration = Duration::from_secs(125);
/// The reply deadline for a command that answers only when it is done (a SoundCraft bounce):
/// past the app's own 90 s, so its `timeout` answers first and says the work goes on.
pub const SLOW_REPLY_TIMEOUT: Duration = Duration::from_secs(95);
/// How long the video and audio apps' jobs are followed unless the settings say otherwise.
pub const LONG_JOB_TIMEOUT: Duration = Duration::from_secs(60 * 60);
/// A file a long command writes counts as finished when it has not grown for this long (an
/// encoder may pause between writes; where the app has jobs, their state is asked instead).
pub const FILE_QUIET: Duration = Duration::from_secs(3);
/// How long a request is sent again while the app answers that it is still starting, and how
/// often.
pub const STARTING_WAIT: Duration = Duration::from_secs(30);
const STARTING_RETRY: Duration = Duration::from_millis(250);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const JOB_POLL: Duration = Duration::from_millis(250);
/// A job that is not in the list yet (or no longer) is looked for this long before that counts.
const JOB_GRACE: Duration = Duration::from_secs(5);
/// A job at 100% whose file is there and no longer grows counts as done after this long, even
/// when the app never says it ended.
const FULL_GRACE: Duration = Duration::from_secs(20);
/// At most one progress report in this time.
const PROGRESS_EVERY: Duration = Duration::from_secs(1);
/// Reconnect before a call once a connection has been idle this long, for apps that close idle
/// connections (PhotoCraft after 30 s).
const IDLE_RECONNECT: Duration = Duration::from_secs(25);
/// Methods that take `"wait"` where the app runs long commands as jobs.
const WAIT_METHODS: &[&str] = &["engine.execute", "ui.menu.invoke", "ui.dialog.confirm", "app.save"];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ControlError {
    /// Nothing reached the app: safe to try again.
    #[error("{}: the request was not sent ({reason})", .app.display_name())]
    NotSent { app: CraftApp, reason: String },
    /// The request may have been carried out; only the user (or a read) can tell.
    #[error("{}: {method} — the connection broke before the reply ({reason}); the operation may have been carried out — check the document", .app.display_name())]
    MaybeApplied { app: CraftApp, method: String, reason: String },
    /// The app answered with an error.
    #[error("{}: {method}: {message}", .app.display_name())]
    AppError { app: CraftApp, method: String, message: String },
    /// A long job is still running after the time it is followed for. `job`: its id, or what is
    /// followed instead (`the render queue`, a file).
    #[error("{}: {method}: {job} is still running after {secs} s; it goes on in the app ({how})", .app.display_name())]
    JobTimeout { app: CraftApp, method: String, job: String, secs: u64, how: String },
    /// Whoever asked stopped waiting (the task was cancelled); the job itself was left alone.
    #[error("{}: {method}: no longer followed ({job} may still be running in the app)", .app.display_name())]
    JobLeft { app: CraftApp, method: String, job: String },
}

/// One look at long work that is still running.
#[derive(Debug, Clone, PartialEq)]
pub struct JobProgress {
    pub app: CraftApp,
    /// The command (or method) that started it; `app_wait` when it was picked up later.
    pub command: String,
    /// The app's id for it, when it has one.
    pub job: Option<String>,
    /// How far it is, 0 to 1, when the app says.
    pub fraction: Option<f64>,
    pub elapsed: Duration,
}

impl JobProgress {
    /// How far it is as a whole percentage, when the app says.
    pub fn percent(&self) -> Option<u64> {
        let percent = (self.fraction?.clamp(0.0, 1.0) * 100.0).round();
        format!("{percent:.0}").parse().ok()
    }

    /// "FilmCraft: file.exportMedia 42% (job 3, 35 s)".
    pub fn text(&self) -> String {
        let percent = self.percent().map(|p| format!(" {p}%")).unwrap_or_default();
        let job = self.job.as_ref().map(|j| format!("job {j}, ")).unwrap_or_default();
        format!("{}: {}{percent} ({job}{} s)", self.app.display_name(), self.command, self.elapsed.as_secs())
    }
}

/// What is told about a running job at each look; `false` stops following it.
pub type OnProgress<'a> = &'a dyn Fn(&JobProgress) -> bool;

/// What one look at a job or a queue item says.
#[derive(Debug, Clone, PartialEq)]
enum Seen {
    Running(Option<f64>),
    /// Waiting for its turn (a queue item).
    Waiting,
    Done(Value),
    Failed(String),
    Cancelled,
    /// Neither waiting nor worked on (a queue item that is not queued).
    Idle,
}

/// A job (or queue item) as the apps report one: `state` or `status` as a word, else the flags
/// `done` / `error` / `cancelled`; `progress` as a fraction or a percentage.
fn seen(job: &Value) -> Seen {
    let word = ["state", "status"].iter().find_map(|k| job.get(*k).and_then(Value::as_str));
    let word: String = word.unwrap_or_default().chars().filter(char::is_ascii_alphabetic).collect::<String>().to_ascii_lowercase();
    let message = || {
        ["error", "message", "result", "reason"]
            .iter()
            .find_map(|k| job.get(*k).and_then(Value::as_str))
            .map_or_else(|| if word.is_empty() { "failed".to_owned() } else { word.clone() }, str::to_owned)
    };
    let flag = |key: &str| job.get(key).and_then(Value::as_bool) == Some(true);
    let result = || job.get("result").filter(|r| !r.is_null()).cloned().unwrap_or_else(|| job.clone());
    let fraction = || {
        let number = ["progress", "fraction", "percent"].iter().find_map(|k| job.get(*k).and_then(Value::as_f64).map(|n| (*k, n)));
        match number {
            Some(("percent", n)) => Some(n / 100.0),
            Some((_, n)) if n > 1.0 => Some(n / 100.0),
            Some((_, n)) => Some(n),
            None => {
                let done = ["frame", "framesDone", "done"].iter().find_map(|k| job.get(*k).and_then(Value::as_f64))?;
                let total = ["frames", "totalFrames", "total"].iter().find_map(|k| job.get(*k).and_then(Value::as_f64)).filter(|t| *t > 0.0)?;
                Some(done / total)
            }
        }
    };
    // `finished: true` (FilmCraft's jobs) or a result next to full progress is the end, whatever
    // word stays in `state`: unless that word says the job failed or was stopped.
    let failed_word = matches!(word.as_str(), "failed" | "error" | "errored" | "cancelled" | "canceled" | "stopped" | "userstopped" | "aborted");
    let has_result = job.get("result").is_some_and(|r| r.is_object() || r.is_string());
    if !failed_word && (flag("finished") || (has_result && fraction().is_some_and(|f| f >= 1.0))) {
        if flag("cancelled") || flag("canceled") {
            return Seen::Cancelled;
        }
        if job.get("error").is_some_and(Value::is_string) {
            return Seen::Failed(message());
        }
        return Seen::Done(result());
    }
    match word.as_str() {
        "done" | "finished" | "complete" | "completed" | "succeeded" | "success" | "ok" | "rendered" => Seen::Done(result()),
        "failed" | "error" | "errored" => Seen::Failed(message()),
        "cancelled" | "canceled" | "stopped" | "userstopped" | "aborted" => Seen::Cancelled,
        "queued" | "pending" | "waiting" | "ready" => Seen::Waiting,
        "unqueued" | "needsoutput" | "idle" | "skipped" => Seen::Idle,
        "" if flag("cancelled") || flag("canceled") => Seen::Cancelled,
        "" if job.get("error").is_some_and(Value::is_string) => Seen::Failed(message()),
        "" if flag("done") || flag("finished") => Seen::Done(result()),
        _ => Seen::Running(fraction()),
    }
}

/// The entries of a list reply: under `key`, or the reply itself when it is the list.
fn entries<'a>(list: &'a Value, keys: &[&str]) -> &'a [Value] {
    keys.iter().find_map(|k| list.get(*k).and_then(Value::as_array)).or_else(|| list.as_array()).map_or(&[], Vec::as_slice)
}

/// An id as text: jobs are numbers in PhotoCraft and may be words elsewhere.
fn id_text(id: &Value) -> String {
    id.as_str().map_or_else(|| id.to_string(), str::to_owned)
}

/// How often a job is looked at: often at first (most end in seconds), then less.
fn poll_interval(elapsed: Duration) -> Duration {
    match elapsed.as_secs() {
        0..5 => JOB_POLL,
        5..60 => Duration::from_secs(1),
        60..120 => Duration::from_secs(2),
        _ => Duration::from_secs(5),
    }
}

impl ControlError {
    /// A transport failure (not an answer from the app).
    pub fn is_transport(&self) -> bool {
        matches!(self, ControlError::NotSent { .. } | ControlError::MaybeApplied { .. })
    }
}

struct Conn {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    last_used: Instant,
}

/// One app's control channel. Not shared between threads: the daemon keeps one per app behind a
/// lock, so requests to one app go one at a time, as the app handles them anyway.
pub struct ControlClient {
    app: CraftApp,
    port: u16,
    /// The app's token; `None` for an app that wants one means CraftCrew has none.
    token: Option<String>,
    /// How the app takes it (the catalog's, unless a test says otherwise).
    style: Option<TokenStyle>,
    /// The method names of its channel (the catalog's, unless a test says otherwise).
    dialect: Dialect,
    conn: Option<Conn>,
    /// Connections made so far.
    connections: u64,
    next_id: u64,
    reply_timeout: Duration,
    /// The deadline for the reply of a command that answers only when it is done.
    slow_reply_timeout: Duration,
    /// The deadline of the request being sent, when it is not `reply_timeout`.
    this_reply: Option<Duration>,
    job_timeout: Duration,
    file_quiet: Duration,
    /// How long a request is sent again while the app answers that it is still starting.
    starting_wait: Duration,
}

impl ControlClient {
    pub fn new(app: CraftApp, port: u16, token: Option<String>) -> Self {
        let (style, dialect) = (entry(app).token, entry(app).dialect);
        let reply_timeout = if dialect == Dialect::CommandRun { LONG_REPLY_TIMEOUT } else { REPLY_TIMEOUT };
        let job_timeout = if crate::catalog::long_jobs(app) { LONG_JOB_TIMEOUT } else { JOB_TIMEOUT };
        Self {
            app,
            port,
            token,
            style,
            dialect,
            conn: None,
            connections: 0,
            next_id: 1,
            reply_timeout,
            slow_reply_timeout: SLOW_REPLY_TIMEOUT.max(reply_timeout),
            this_reply: None,
            job_timeout,
            file_quiet: FILE_QUIET,
            starting_wait: STARTING_WAIT,
        }
    }

    /// Speak `dialect` instead of the catalog's (for tests of a dialect no app has yet).
    pub fn with_dialect(mut self, dialect: Dialect) -> Self {
        self.dialect = dialect;
        self
    }

    /// Authenticate as `style` says instead of as the catalog does (for tests of a style no app
    /// has yet).
    pub fn with_token_style(mut self, style: Option<TokenStyle>) -> Self {
        self.style = style;
        self
    }

    pub fn with_reply_timeout(mut self, timeout: Duration) -> Self {
        self.reply_timeout = timeout;
        self
    }

    /// How long a job is followed before the answer is that it still runs.
    pub fn with_job_timeout(mut self, timeout: Duration) -> Self {
        self.job_timeout = timeout;
        self
    }

    pub fn set_job_timeout(&mut self, timeout: Duration) {
        self.job_timeout = timeout;
    }

    pub fn job_timeout(&self) -> Duration {
        self.job_timeout
    }

    /// The reply deadline of a command that answers only when it is done.
    pub fn with_slow_reply_timeout(mut self, timeout: Duration) -> Self {
        self.slow_reply_timeout = timeout;
        self
    }

    /// How long a followed file must not grow to count as finished.
    pub fn with_file_quiet(mut self, quiet: Duration) -> Self {
        self.file_quiet = quiet;
        self
    }

    /// How long a request is sent again while the app answers that it is still starting.
    pub fn with_starting_wait(mut self, wait: Duration) -> Self {
        self.starting_wait = wait;
        self
    }

    pub fn app(&self) -> CraftApp {
        self.app
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// How many connections (authenticated, where the app wants it) this client has made. A
    /// change across a call means the app was reached anew, maybe restarted or updated.
    pub fn connections(&self) -> u64 {
        self.connections
    }

    /// Drop the connection; the next call connects again.
    pub fn disconnect(&mut self) {
        self.conn = None;
    }

    /// Send a request that may change something. Never sent twice: after a transport failure
    /// the result is [`ControlError::MaybeApplied`] (or `NotSent` if nothing left). A long
    /// command is started and followed instead of waited for past the reply deadline
    /// ([`ControlClient::call_following`]).
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, ControlError> {
        self.call_following(method, params, &|_| true)
    }

    /// [`ControlClient::call`], telling `on` about each look at a job that is still running.
    ///
    /// - Where the app runs long commands as jobs of the channel (PhotoCraft), the request gets
    ///   `"wait": false` unless the caller set `wait`, and the job is followed through `jobs.list`.
    /// - A long command of the catalog ([`crate::catalog::follow`]) that takes `wait` among its
    ///   own parameters is sent with `"wait": false` whatever the caller wrote but `false` itself
    ///   (then the caller follows it: the reply is given as it is), and followed through the app's
    ///   job list or render queue.
    /// - A long command that only answers when done gets a longer reply deadline, and when the
    ///   app's own deadline answers `timeout`, the file it writes is followed.
    pub fn call_following(&mut self, method: &str, params: Value, on: OnProgress) -> Result<Value, ControlError> {
        let command = if method == "engine.execute" { params.get("command").and_then(Value::as_str).map(str::to_owned) } else { None };
        if let Some(command) = command
            && let Some(how) = follow(self.app, &command)
        {
            return self.long(&command, params, how, on);
        }
        let mut params = params;
        let as_job = entry(self.app).jobs
            && WAIT_METHODS.contains(&method)
            && match &mut params {
                Value::Object(map) if !map.contains_key("wait") => {
                    map.insert("wait".into(), Value::Bool(false));
                    true
                }
                Value::Null => {
                    params = json!({"wait": false});
                    true
                }
                _ => false,
            };
        let reply = self.exchange(method, &params)?;
        match (as_job, reply.get("pending"), reply.get("job")) {
            (true, Some(Value::Bool(true)), Some(job)) if !job.is_null() => {
                let job = job.clone();
                self.follow_job(method, &job, &reply, None, self.job_timeout, on)
            }
            _ => Ok(reply),
        }
    }

    /// A long command of the catalog: started without waiting, then followed.
    fn long(&mut self, command: &str, mut params: Value, how: Follow, on: OnProgress) -> Result<Value, ControlError> {
        let inner = |params: &Value, key: &str| params.get("params").and_then(|p| p.get(key)).cloned();
        if how == Follow::Reply {
            let path = inner(&params, "path").and_then(|p| p.as_str().map(str::to_owned));
            self.this_reply = Some(self.slow_reply_timeout);
            let reply = self.exchange("engine.execute", &params);
            self.this_reply = None;
            // The app's deadline, or ours: the command was taken and goes on. Only its file tells.
            let late = match &reply {
                Err(ControlError::AppError { message, .. }) => message.to_ascii_lowercase().starts_with("timeout"),
                Err(ControlError::MaybeApplied { reason, .. }) => reason.starts_with("no reply"),
                _ => false,
            };
            return match (late, path) {
                (true, Some(path)) => {
                    log::info!("{}: {command} goes on past the reply deadline; following {path}", self.app.display_name());
                    let bytes = self.follow_file(command, Path::new(&path), Instant::now(), self.job_timeout, on)?;
                    Ok(
                        json!({"path": path, "bytes": bytes, "followed": "the reply deadline passed while the app was still writing; the file was followed until it stopped growing"}),
                    )
                }
                _ => reply,
            };
        }
        // `wait` is the command's own parameter here. `false` from the caller: it follows the job itself.
        let own = inner(&params, "wait") == Some(Value::Bool(false));
        match params.get_mut("params") {
            Some(Value::Object(map)) => {
                map.insert("wait".into(), Value::Bool(false));
            }
            Some(Value::Null) | None => {
                if let Some(map) = params.as_object_mut() {
                    map.insert("params".into(), json!({"wait": false}));
                }
            }
            // Not parameters the app would take either: sent as written.
            Some(_) => return self.exchange("engine.execute", &params),
        }
        let reply = self.exchange("engine.execute", &params)?;
        if own {
            return Ok(reply);
        }
        match how {
            Follow::Jobs => match reply.get("job").filter(|j| !j.is_null()).cloned() {
                Some(job) => self.follow_job(command, &job, &reply, Some("jobs.list"), self.job_timeout, on),
                // Nothing was started (an export only added to the queue): the reply is all there is.
                None => Ok(reply),
            },
            Follow::RenderQueue => self.follow_queue(command, &reply, self.job_timeout, on),
            Follow::Reply => Ok(reply),
        }
    }

    /// Follow work that already runs in the app (started with `"wait": false`, or still running
    /// when it was last followed), for at most `limit`: the job `job` where the app has jobs, the
    /// render queue where it has one, and then (or instead) the file `path` until it stopped
    /// growing. Only reads; `on` is told about each look.
    pub fn wait(&mut self, job: Option<&Value>, path: Option<&Path>, limit: Duration, on: OnProgress) -> Result<Value, ControlError> {
        const WAIT: &str = "app_wait";
        let started = Instant::now();
        let how = follows(self.app);
        let mut result = match (how, job) {
            (Some(Follow::RenderQueue), _) => Some(self.follow_queue(WAIT, &Value::Null, limit, on)?),
            (Some(Follow::Jobs), Some(job)) => Some(self.follow_job(WAIT, job, &Value::Null, Some("jobs.list"), limit, on)?),
            (None, Some(job)) if entry(self.app).jobs => Some(self.follow_job(WAIT, job, &Value::Null, None, limit, on)?),
            (_, Some(_)) => {
                return Err(ControlError::AppError {
                    app: self.app,
                    method: WAIT.into(),
                    message: "this app has no jobs to ask about; pass `path`, the file the command writes".into(),
                });
            }
            (_, None) => None,
        };
        if let Some(path) = path {
            let bytes = self.follow_file(WAIT, path, started, limit, on)?;
            let file = json!({"path": path, "bytes": bytes});
            result = Some(match result {
                Some(Value::Object(mut map)) => {
                    map.insert("file".into(), file);
                    Value::Object(map)
                }
                Some(other) => json!({"result": other, "file": file}),
                None => file,
            });
        }
        result.ok_or_else(|| ControlError::AppError {
            app: self.app,
            method: WAIT.into(),
            message: "nothing to wait for: pass `job` (the id the command answered with) or `path` (the file it writes)".into(),
        })
    }

    /// Send a request that only reads: after a transport failure it is tried once more on a
    /// fresh connection.
    pub fn call_read(&mut self, method: &str, params: Value) -> Result<Value, ControlError> {
        match self.exchange(method, &params) {
            Err(e) if e.is_transport() => {
                self.conn = None;
                self.exchange(method, &params)
            }
            other => other,
        }
    }

    /// Look at the job list until `job` is done, at most `limit`. `list`: the command that
    /// lists jobs (FilmCraft), or `None` for the channel's method `jobs.list` (PhotoCraft).
    /// `started`: what the command answered when it started the job (its `path`, for a job that
    /// is gone from the list when it ends).
    fn follow_job(
        &mut self,
        what: &str,
        job: &Value,
        started: &Value,
        list: Option<&str>,
        limit: Duration,
        on: OnProgress,
    ) -> Result<Value, ControlError> {
        let id = id_text(job);
        let began = Instant::now();
        let mut told: Option<Instant> = None;
        let mut listed = false;
        // Since when the job has been at 100%, and its file's size then.
        let mut full: Option<(Instant, Option<u64>)> = None;
        let path = started.get("path").and_then(Value::as_str).map(str::to_owned);
        let size = |p: &Option<String>| p.as_deref().and_then(|p| std::fs::metadata(p).ok()).filter(|m| m.is_file() && m.len() > 0).map(|m| m.len());
        let app = self.app;
        let failed = |message: String| ControlError::AppError { app, method: what.to_owned(), message };
        while began.elapsed() < limit {
            let reply = match list {
                Some(command) => self.call_read("engine.execute", json!({"command": command, "params": {}}))?,
                None => self.call_read("jobs.list", json!({}))?,
            };
            let info = entries(&reply, &["jobs", "items"]).iter().find(|j| ["id", "job"].iter().any(|k| j.get(*k).is_some_and(|v| id_text(v) == id)));
            match info.map(seen) {
                Some(Seen::Done(result)) => {
                    // The file the job wrote, as the command named it when it started.
                    return Ok(match (result, started.get("path")) {
                        (Value::Object(mut map), Some(path)) if !map.contains_key("path") => {
                            map.insert("path".into(), path.clone());
                            Value::Object(map)
                        }
                        (result, _) => result,
                    });
                }
                Some(Seen::Failed(message)) => return Err(failed(message)),
                Some(Seen::Cancelled) => return Err(failed(format!("job {id} was cancelled"))),
                Some(Seen::Running(fraction)) => {
                    listed = true;
                    if fraction.is_some_and(|f| f >= 0.999) {
                        let now = size(&path);
                        match full {
                            Some((since, before)) if before == now && now.is_some() && since.elapsed() >= FULL_GRACE => {
                                log::info!(
                                    "{}: {what}: job {id} at 100% for {} s with its file complete; taken as done",
                                    app.display_name(),
                                    since.elapsed().as_secs()
                                );
                                return Ok(
                                    json!({"job": job, "path": path, "bytes": now, "note": "the job stayed at 100% and its file stopped growing; taken as done"}),
                                );
                            }
                            Some((_, before)) if before == now => {}
                            _ => full = Some((Instant::now(), now)),
                        }
                    } else {
                        full = None;
                    }
                    self.report(what, Some(&id), fraction, began, &mut told, on)?;
                }
                Some(Seen::Waiting | Seen::Idle) => {
                    listed = true;
                    self.report(what, Some(&id), None, began, &mut told, on)?;
                }
                // Gone from the list (or never in it): only the file it was to write can tell.
                None if listed || began.elapsed() >= JOB_GRACE => {
                    let written =
                        started.get("path").and_then(Value::as_str).filter(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0));
                    return match written {
                        Some(path) => Ok(json!({"job": job, "path": path, "note": "the job is no longer in the app's job list; its file is there"})),
                        None => Err(failed(format!("job {id} is not in the app's job list, so how it ended is not known; check its output"))),
                    };
                }
                None => {}
            }
            std::thread::sleep(poll_interval(began.elapsed()).min(limit.saturating_sub(began.elapsed())).max(Duration::from_millis(10)));
        }
        Err(ControlError::JobTimeout {
            app: self.app,
            method: what.to_owned(),
            job: format!("job {id}"),
            secs: limit.as_secs(),
            how: format!("its state is in `jobs.list`, and `jobs.cancel` with `job` {job} stops it"),
        })
    }

    /// Look at EffectCraft's render queue until nothing in it renders, at most `limit`. The
    /// answer is the queue as it ended (every item with its output and status); an item that
    /// failed, or a render that was stopped, is an error.
    fn follow_queue(&mut self, what: &str, started: &Value, limit: Duration, on: OnProgress) -> Result<Value, ControlError> {
        let began = Instant::now();
        let mut told: Option<Instant> = None;
        let mut rendered = false;
        let mut quiet_since: Option<Instant> = None;
        let app = self.app;
        let failed = |message: String| ControlError::AppError { app, method: what.to_owned(), message };
        while began.elapsed() < limit {
            let queue = self.call_read("engine.execute", json!({"command": "renderQueue.list", "params": {}}))?;
            let items: Vec<Seen> = entries(&queue, &["items", "queue", "renderQueue"]).iter().map(seen).collect();
            let fraction = items.iter().find_map(|i| if let Seen::Running(f) = i { *f } else { None });
            let running = queue.get("rendering").and_then(Value::as_bool).unwrap_or_else(|| items.iter().any(|i| matches!(i, Seen::Running(_))));
            if running {
                rendered = true;
                quiet_since = None;
                self.report(what, None, fraction, began, &mut told, on)?;
            } else {
                if let Some(Seen::Failed(message)) = items.iter().find(|i| matches!(i, Seen::Failed(_))) {
                    return Err(failed(format!("the render failed: {message}")));
                }
                if items.iter().any(|i| matches!(i, Seen::Cancelled)) {
                    return Err(failed("the render was stopped before it finished".into()));
                }
                let waiting = items.iter().any(|i| matches!(i, Seen::Waiting));
                // Between two items, or before the first, nothing renders for a moment.
                let quiet = *quiet_since.get_or_insert_with(Instant::now);
                if !waiting || quiet.elapsed() >= JOB_GRACE {
                    let mut answer = if queue.is_object() { queue } else { json!({"items": queue}) };
                    if waiting {
                        answer["note"] = json!("nothing is rendering, but some items are still queued: the render did not take them");
                    } else if !rendered && items.is_empty() {
                        answer["note"] = json!("the render queue is empty");
                    }
                    if let (Some(map), Some(first)) = (answer.as_object_mut(), started.as_object()) {
                        for (key, value) in first {
                            map.entry(key.clone()).or_insert_with(|| value.clone());
                        }
                    }
                    return Ok(answer);
                }
            }
            std::thread::sleep(poll_interval(began.elapsed()).min(limit.saturating_sub(began.elapsed())).max(Duration::from_millis(10)));
        }
        Err(ControlError::JobTimeout {
            app: self.app,
            method: what.to_owned(),
            job: "the render queue".into(),
            secs: limit.as_secs(),
            how: "its state is in `renderQueue.list`, and `renderQueue.stop` stops it".into(),
        })
    }

    /// Wait until `path` is a file that is not empty and has not grown for the quiet time, at
    /// most `limit` from `began`; its size.
    fn follow_file(&mut self, what: &str, path: &Path, began: Instant, limit: Duration, on: OnProgress) -> Result<u64, ControlError> {
        let mut told: Option<Instant> = None;
        let mut last: Option<(u64, Instant)> = None;
        loop {
            let size = std::fs::metadata(path).ok().filter(|m| m.is_file()).map(|m| m.len()).filter(|n| *n > 0);
            match (size, last) {
                (Some(size), Some((before, since))) if size == before => {
                    if since.elapsed() >= self.file_quiet {
                        return Ok(size);
                    }
                }
                (Some(size), _) => last = Some((size, Instant::now())),
                (None, _) => last = None,
            }
            if began.elapsed() >= limit {
                return Err(ControlError::JobTimeout {
                    app: self.app,
                    method: what.to_owned(),
                    job: path.display().to_string(),
                    secs: limit.as_secs(),
                    how: if size.is_some() { "the file is still being written".into() } else { "the file is not there yet".into() },
                });
            }
            self.report(what, None, None, began, &mut told, on)?;
            std::thread::sleep(JOB_POLL.min(self.file_quiet).max(Duration::from_millis(10)));
        }
    }

    /// Tell `on` that the work still runs (at most once in [`PROGRESS_EVERY`]); it may stop the
    /// following.
    fn report(
        &self,
        what: &str,
        job: Option<&str>,
        fraction: Option<f64>,
        began: Instant,
        told: &mut Option<Instant>,
        on: OnProgress,
    ) -> Result<(), ControlError> {
        // As often as the job is looked at, and never more than once a second.
        if told.is_some_and(|t| t.elapsed() < poll_interval(began.elapsed()).max(PROGRESS_EVERY)) {
            return Ok(());
        }
        *told = Some(Instant::now());
        let progress = JobProgress { app: self.app, command: what.to_owned(), job: job.map(str::to_owned), fraction, elapsed: began.elapsed() };
        if on(&progress) {
            Ok(())
        } else {
            Err(ControlError::JobLeft {
                app: self.app,
                method: what.to_owned(),
                job: job.map_or_else(|| "the work".to_owned(), |j| format!("job {j}")),
            })
        }
    }

    fn not_sent(&self, reason: impl Into<String>) -> ControlError {
        ControlError::NotSent { app: self.app, reason: reason.into() }
    }

    /// A working connection: the current one unless the app closed it (or, for apps that close
    /// idle connections, it has been idle long enough that it may); else a new, authenticated
    /// one.
    fn connection(&mut self) -> Result<&mut Conn, ControlError> {
        let closes_idle = entry(self.app).closes_idle;
        if let Some(c) = self.conn.as_mut() {
            let gone = match given_up(&mut c.reader) {
                Gone::No => closes_idle && c.last_used.elapsed() >= IDLE_RECONNECT,
                Gone::Said(error) => {
                    log::info!("{} closed the idle connection: {error}", self.app.display_name());
                    true
                }
                Gone::Closed => true,
            };
            if gone {
                self.conn = None;
            }
        }
        if self.conn.is_none() {
            let conn = self.connect()?;
            self.conn = Some(conn);
            self.connections += 1;
        }
        self.conn.as_mut().ok_or_else(|| ControlError::NotSent { app: self.app, reason: "no connection".into() })
    }

    fn connect(&self) -> Result<Conn, ControlError> {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT)
            .map_err(|e| self.not_sent(format!("no connection to 127.0.0.1:{}: {e}", self.port)))?;
        let setup = |e: std::io::Error| self.not_sent(e.to_string());
        stream.set_nodelay(true).map_err(setup)?;
        stream.set_write_timeout(Some(self.reply_timeout)).map_err(setup)?;
        stream.set_read_timeout(Some(self.reply_timeout)).map_err(setup)?;
        let mut conn = Conn { reader: BufReader::new(stream.try_clone().map_err(setup)?), writer: stream, last_used: Instant::now() };
        if self.style.is_some_and(TokenStyle::auth_first) {
            let token = self.token.as_deref().ok_or_else(|| self.not_sent("the app requires a token, and CraftCrew has none"))?;
            let line = format!("{}\n", json!({"id": "auth", "method": "auth", "params": {"token": token}}));
            conn.writer.write_all(line.as_bytes()).map_err(|e| self.not_sent(format!("auth: {e}")))?;
            match read_reply(&mut conn.reader, &json!("auth")) {
                Ok(Reply::Ok(_)) => {}
                Ok(Reply::Err(message) | Reply::Refused(message)) => return Err(self.not_sent(format!("token refused: {message}"))),
                Err(e) => return Err(self.not_sent(format!("auth: {e}"))),
            }
        } else if let (Some(TokenStyle::AuthFirstEnvOptional), Some(token)) = (self.style, self.token.as_deref()) {
            let line = format!("{}\n", json!({"id": "auth", "method": "auth", "params": {"token": token}}));
            conn.writer.write_all(line.as_bytes()).map_err(|e| self.not_sent(format!("auth: {e}")))?;
            match read_reply(&mut conn.reader, &json!("auth")) {
                Ok(Reply::Ok(_)) => {}
                // A version from before the token: it takes requests without one.
                Ok(Reply::Err(message) | Reply::Refused(message)) if crate::probe::no_auth_method(&message) => {
                    log::info!("{} has no `auth` (a version from before the token): {message}", self.app.display_name());
                }
                Ok(Reply::Err(message) | Reply::Refused(message)) => return Err(self.not_sent(format!("token refused: {message}"))),
                Err(e) => return Err(self.not_sent(format!("auth: {e}"))),
            }
        }
        Ok(conn)
    }

    /// One request, one reply. When the app's answer is that it already closed a reused
    /// connection for being idle (its error line arrived just after our request went out), the
    /// request was never read, so it goes once more on a new connection.
    ///
    /// An app whose channel listens before it is ready answers "… is still starting; send the
    /// request again": the request was not run, so it is sent again, for at most
    /// `starting_wait`.
    fn exchange(&mut self, method: &str, params: &Value) -> Result<Value, ControlError> {
        let began = Instant::now();
        loop {
            let outcome = self.exchange_live(method, params);
            match &outcome {
                Err(ControlError::AppError { message, .. }) if crate::probe::is_starting(message) && began.elapsed() < self.starting_wait => {
                    if began.elapsed() < STARTING_RETRY {
                        log::info!("{} is still starting; {method} is sent again until it is ready", self.app.display_name());
                    }
                    std::thread::sleep(STARTING_RETRY);
                }
                _ => return outcome,
            }
        }
    }

    fn exchange_live(&mut self, method: &str, params: &Value) -> Result<Value, ControlError> {
        let reused = self.conn.is_some();
        match self.exchange_once(method, params) {
            Err(ControlError::NotSent { reason, .. }) if reused && is_idle_close(&reason) => {
                log::info!("{} closed the idle connection: {reason}; sending on a new one", self.app.display_name());
                self.conn = None;
                self.exchange_once(method, params)
            }
            other => other,
        }
    }

    fn exchange_once(&mut self, method: &str, params: &Value) -> Result<Value, ControlError> {
        let (method, translated) = wire(self.dialect, method, params);
        let params = translated.as_ref().unwrap_or(params);
        let id = self.next_id;
        self.next_id += 1;
        let app = self.app;
        let field = self.style.and_then(TokenStyle::request_field);
        // A refusal for the token is checked when the app wants it in every request, or first
        // when there is one (the request went without it).
        let every = field.is_some() || self.style == Some(TokenStyle::AuthFirstEnvOptional);
        let line = format!("{}\n", request_with(json!(id), method, params, field.zip(self.token.as_deref())));
        let deadline = self.this_reply.unwrap_or(self.reply_timeout);
        let conn = self.connection()?;
        conn.last_used = Instant::now();
        // The reader is a clone of this socket: the deadline holds for the reply.
        if let Err(e) = conn.writer.set_read_timeout(Some(deadline)) {
            return Err(ControlError::NotSent { app, reason: e.to_string() });
        }
        let sent = write_counting(&mut conn.writer, line.as_bytes());
        let outcome = match sent {
            Err((0, e)) => Err(ControlError::NotSent { app, reason: e.to_string() }),
            Err((_, e)) => Err(ControlError::MaybeApplied { app, method: method.to_owned(), reason: e.to_string() }),
            Ok(()) => match read_reply(&mut conn.reader, &json!(id)) {
                Ok(Reply::Ok(result)) => Ok(result),
                // An app that keeps our `id` on a token refusal (CADCraft) closes the connection
                // too: the request was not taken.
                Ok(Reply::Err(message)) if every && is_auth_failure(&message) => Err(ControlError::NotSent {
                    app,
                    reason: if self.token.is_some() {
                        format!("token refused: {message}")
                    } else {
                        format!("the app requires a token, and CraftCrew has none: {message}")
                    },
                }),
                Ok(Reply::Err(message)) => Err(ControlError::AppError { app, method: method.to_owned(), message }),
                // An error without our id (connection limit, line too long): the request was
                // not taken.
                Ok(Reply::Refused(message)) if every && is_auth_failure(&message) => Err(ControlError::NotSent {
                    app,
                    reason: if self.token.is_some() {
                        format!("token refused: {message}")
                    } else {
                        format!("the app requires a token, and CraftCrew has none: {message}")
                    },
                }),
                Ok(Reply::Refused(message)) => Err(ControlError::NotSent { app, reason: message }),
                // A reset, not a regular close: the app closed the connection with our request
                // still unread (an app that read the whole line closes with FIN). That is also
                // how a refusal at the connection limit can end when the request crosses it.
                Err(ReadError::Reset) => Err(ControlError::NotSent { app, reason: ReadError::Reset.to_string() }),
                Err(ReadError::Timeout) => {
                    Err(ControlError::MaybeApplied { app, method: method.to_owned(), reason: format!("no reply for {} s", deadline.as_secs()) })
                }
                Err(e) => Err(ControlError::MaybeApplied { app, method: method.to_owned(), reason: e.to_string() }),
            },
        };
        match &outcome {
            // A late reply may still come on this connection; it will be skipped by id. Any other
            // transport failure leaves the connection unusable.
            Err(ControlError::MaybeApplied { reason, .. }) if reason.starts_with("no reply") => {}
            Err(e) if e.is_transport() => self.conn = None,
            _ => {
                if let Some(c) = self.conn.as_mut() {
                    c.last_used = Instant::now();
                }
            }
        }
        outcome
    }
}

/// The method and params as `dialect` names them (`None`: the params as they are).
pub fn wire<'a>(dialect: Dialect, method: &'a str, params: &Value) -> (&'a str, Option<Value>) {
    match (dialect, method) {
        (Dialect::CommandRun, "engine.execute") => {
            let mut run = json!({"id": params.get("command").cloned().unwrap_or(Value::Null)});
            if let Some(p) = params.get("params") {
                run["params"] = p.clone();
            }
            ("command.run", Some(run))
        }
        (Dialect::CommandRun, "engine.commands") => ("command.list", None),
        // A menu choice is `{command}` here; PhotoCraft, TextureCraft and MaterialCraft document
        // `{id}`, the others take either: the request carries both.
        (_, "ui.menu.invoke") => match (params.get("command"), params.get("id")) {
            (Some(command @ Value::String(_)), None) => {
                let mut both = params.clone();
                both["id"] = command.clone();
                (method, Some(both))
            }
            _ => (method, None),
        },
        _ => (method, None),
    }
}

enum Gone {
    No,
    /// The app sent an error without `id` between requests: it gave the connection up.
    Said(String),
    /// End of stream, or the socket failed.
    Closed,
}

/// Whether the app has given the connection up, from what waits on it before a request: lines
/// already in the reader's buffer first, then what the socket has, read without blocking.
/// Replies to earlier requests are skipped; an incomplete line is left where it is.
fn given_up(reader: &mut BufReader<TcpStream>) -> Gone {
    if reader.get_ref().set_nonblocking(true).is_err() {
        return Gone::Closed;
    }
    let gone = drain(reader);
    if reader.get_ref().set_nonblocking(false).is_err() { Gone::Closed } else { gone }
}

fn drain(reader: &mut BufReader<TcpStream>) -> Gone {
    loop {
        let buffered = reader.buffer();
        if let Some(end) = buffered.iter().position(|b| *b == b'\n') {
            let line = buffered.get(..end).map(<[u8]>::to_vec).unwrap_or_default();
            reader.consume(end + 1);
            if let Some(error) = idless_error(&line) {
                return Gone::Said(error);
            }
            continue;
        }
        if !buffered.is_empty() {
            // The rest of the line may still come: only an end of stream behind it counts.
            let mut byte = [0u8; 1];
            return match reader.get_ref().peek(&mut byte) {
                Ok(0) => Gone::Closed,
                Ok(_) => Gone::No,
                Err(e) if e.kind() == ErrorKind::WouldBlock => Gone::No,
                Err(_) => Gone::Closed,
            };
        }
        match reader.fill_buf() {
            Ok([]) => return Gone::Closed,
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::WouldBlock => return Gone::No,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Gone::Closed,
        }
    }
}

/// An app's word that it closes a connection for being idle (LightCraft: `control connection idle
/// read timed out; closing the connection`).
fn is_idle_close(message: &str) -> bool {
    let m = message.to_ascii_lowercase();
    m.contains("idle") && (m.contains("clos") || m.contains("timed out"))
}

/// The error of an `{"ok": false, "error": …}` line without `id` (or with `id: null`).
fn idless_error(line: &[u8]) -> Option<String> {
    let reply = serde_json::from_slice::<Map<String, Value>>(line).ok()?;
    let idless = matches!(reply.get("id"), None | Some(Value::Null));
    (idless && reply.get("ok").and_then(Value::as_bool) == Some(false))
        .then(|| reply.get("error").and_then(Value::as_str).unwrap_or("error").to_owned())
}

/// `write_all` that says how much went out before an error.
fn write_counting(w: &mut TcpStream, buf: &[u8]) -> Result<(), (usize, std::io::Error)> {
    let mut written = 0;
    while written < buf.len() {
        match w.write(buf.get(written..).unwrap_or_default()) {
            Ok(0) => return Err((written, std::io::Error::new(ErrorKind::WriteZero, "the connection does not take data"))),
            Ok(n) => written += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err((written, e)),
        }
    }
    w.flush().map_err(|e| (written, e))
}

enum Reply {
    Ok(Value),
    Err(String),
    /// An error not tied to the request (no `id`).
    Refused(String),
}

#[derive(Debug)]
enum ReadError {
    Timeout,
    Closed,
    Reset,
    Io(std::io::Error),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReadError::Timeout => write!(f, "no reply"),
            ReadError::Closed => write!(f, "the app closed the connection"),
            ReadError::Reset => write!(f, "the app broke the connection before it read the request"),
            ReadError::Io(e) => write!(f, "{e}"),
        }
    }
}

/// Read lines until the reply with `id`; others are skipped.
fn read_reply(reader: &mut BufReader<TcpStream>, id: &Value) -> Result<Reply, ReadError> {
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => return Err(ReadError::Closed),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Err(ReadError::Timeout),
            Err(e) if e.kind() == ErrorKind::ConnectionReset => return Err(ReadError::Reset),
            Err(e) if matches!(e.kind(), ErrorKind::ConnectionAborted | ErrorKind::BrokenPipe) => return Err(ReadError::Closed),
            Err(e) => return Err(ReadError::Io(e)),
        }
        let Ok(reply) = serde_json::from_str::<Map<String, Value>>(&line) else { continue };
        let ok = reply.get("ok").and_then(Value::as_bool);
        let error = || reply.get("error").and_then(Value::as_str).unwrap_or("error").to_owned();
        match reply.get("id") {
            Some(got) if got == id => {
                return Ok(match ok {
                    Some(true) => Reply::Ok(reply.get("result").cloned().unwrap_or(Value::Null)),
                    _ => Reply::Err(error()),
                });
            }
            None | Some(Value::Null) if ok == Some(false) => return Ok(Reply::Refused(error())),
            _ => {}
        }
    }
}

/// Width and height from a PNG's IHDR chunk.
pub fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    if png.get(..8)? != b"\x89PNG\r\n\x1a\n" || png.get(12..16)? != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(png.get(16..20)?.try_into().ok()?);
    let h = u32::from_be_bytes(png.get(20..24)?.try_into().ok()?);
    Some((w, h))
}

/// Standard base64 (with or without padding) to bytes; `None` for anything else.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let clean: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let data = clean.strip_suffix(b"==").or_else(|| clean.strip_suffix(b"=")).unwrap_or(&clean);
    let mut out = Vec::with_capacity(data.len() * 3 / 4);
    for chunk in data.chunks(4) {
        let mut n = 0u32;
        for (i, c) in chunk.iter().enumerate() {
            n |= value(*c)? << (18 - 6 * i);
        }
        let bytes = n.to_be_bytes();
        out.extend(bytes.get(1..chunk.len()).unwrap_or_default());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FilmCraft's export job as `jobs.list` gives it once it has ended (FilmCraft 0.23, the
    /// AfaBaby session of 2026-12-08): `finished` and a result, whatever else it carries. Read as
    /// still running, the export was followed at "100%" for the whole hour.
    #[test]
    fn a_finished_job_is_done_whatever_its_state_word_says() {
        let job = json!({"done": 900, "etaSeconds": null, "finished": true, "id": 1, "label": "Export draft1.mp4", "offlineMedia": [],
                         "progress": 1.0, "result": {"bytes": 13451459, "path": "/s/draft1.mp4"}, "state": "exporting"});
        assert_eq!(seen(&job), Seen::Done(json!({"bytes": 13451459, "path": "/s/draft1.mp4"})));
        // A result next to full progress, with no flag at all.
        let job = json!({"id": 2, "progress": 1.0, "result": {"path": "/s/b.mp4"}, "status": "encoding"});
        assert_eq!(seen(&job), Seen::Done(json!({"path": "/s/b.mp4"})));
        // Still running: no result yet, or not finished.
        assert_eq!(seen(&json!({"id": 3, "progress": 1.0, "result": null, "finished": false})), Seen::Running(Some(1.0)));
        assert_eq!(seen(&json!({"id": 4, "progress": 0.4, "finished": false})), Seen::Running(Some(0.4)));
        // Finished, but failed or stopped.
        assert_eq!(seen(&json!({"id": 5, "finished": true, "error": "disk full"})), Seen::Failed("disk full".into()));
        assert_eq!(seen(&json!({"id": 6, "finished": true, "state": "cancelled"})), Seen::Cancelled);
    }

    #[test]
    fn base64_round_trip() {
        for (raw, enc) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64_decode(enc).unwrap(), raw.as_bytes(), "{enc}");
        }
        assert_eq!(base64_decode("Zm9v\nYmFy").unwrap(), b"foobar");
        assert_eq!(base64_decode("Zm9v!"), None);
    }

    #[test]
    fn errors_say_what_happened() {
        let e = ControlError::MaybeApplied { app: CraftApp::VectorCraft, method: "engine.execute".into(), reason: "x".into() };
        assert!(e.to_string().ends_with("the operation may have been carried out — check the document"), "{e}");
        let e = ControlError::NotSent { app: CraftApp::PhotoCraft, reason: "y".into() };
        assert_eq!(e.to_string(), "PhotoCraft: the request was not sent (y)");
        assert!(e.is_transport());
        assert!(!ControlError::AppError { app: CraftApp::FilmCraft, method: "m".into(), message: "z".into() }.is_transport());
    }
}
