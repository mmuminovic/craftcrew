//! The media tools of the hub (`media_tools`, `media_run`): the tools of the media tool pack
//! (`ffmpeg-skill`: FFmpeg behind checked tools) for every agent, with or without an app.
//!
//! Here is what the hub knows without the pack's server: the two definitions, which tool reads
//! and which writes ([`Role`]), and what one call would read and write ([`check`]), so the policy
//! ([`crate::policy::Policy::media`]) decides before the server is asked. The server itself is the
//! daemon's (`craftcrew_daemon::media`).
//!
//! Paths. The pack's schemas do not say which argument is a path, so:
//!
//! - an argument in [`OUTPUT_KEYS`] (or named `write_…` / `…_out`) is a file or folder the tool
//!   writes;
//! - an argument in [`INPUT_KEYS`] is one it reads, also when given relatively;
//! - any other text that is an absolute path is read, except the arguments that are text for
//!   people ([`TEXT_KEYS`]).
//!
//! A relative path of a listed argument is taken from the task's folder and sent absolute, so
//! what was checked is what runs. The pack's server keeps its own fence too (`FFMPEG_SKILL_ROOTS`).

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use craftcrew_mcp::ToolResult;
use craftcrew_proto::Risk;
use serde_json::{Value, json};

use crate::policy::{ToolEffect, lexical, resolve};

/// The hub tool that lists the media tools.
pub const TOOLS_TOOL: &str = "media_tools";
/// The hub tool that runs one.
pub const RUN_TOOL: &str = "media_run";
/// The hub tool that reads a media tool running in the background.
pub const JOB_TOOL: &str = "media_job";
/// The tool that makes pictures of a video for the agent to see.
pub const LOOK: &str = "look";
/// How long `media_job` waits for a job when the call does not say.
pub const JOB_WAIT: Duration = Duration::from_secs(30);
/// The longest one `media_job` call waits: as long as one media call may take.
pub const JOB_WAIT_MAX: Duration = Duration::from_secs(600);

/// Arguments that name a file or folder the tool writes.
pub const OUTPUT_KEYS: &[&str] =
    &["output", "plan", "audition", "edl", "timemap", "audit_log", "cache", "work", "export_timeline", "init", "out", "report", "sheet"];

/// Arguments that name a file or folder the tool reads, whatever the value looks like.
pub const INPUT_KEYS: &[&str] = &[
    "input",
    "inputs",
    "paths",
    "folder",
    "dir",
    "project",
    "compare_project",
    "reference",
    "second",
    "more_sources",
    "references",
    "source",
    "before",
    "after",
    "music",
    "effects",
    "replace",
    "video",
    "image",
    "logo",
    "insert",
    "compare",
    "srt",
    "ass",
    "words",
    "brand",
    "font_file",
    "fonts_dir",
    "emoji_assets",
    "recipe",
    "pack",
    "notes",
    "list",
    "chapters",
    "cues",
    "crop_path",
    "eq_file",
    "lut",
    "snap_source",
];

/// Arguments that are text for people, never a path, even when the text starts like one.
pub const TEXT_KEYS: &[&str] =
    &["title", "subtitle", "name", "top", "bottom", "album", "artist", "comment", "genre", "date", "find", "chapter", "track_name", "track_title"];

/// Most pictures of one look attached to its answer, and their size together.
const LOOK_IMAGES: usize = 6;
const LOOK_BYTES: u64 = 8 * 1024 * 1024;
/// Most files of one call reported as written.
const WRITTEN_MAX: usize = 40;

/// The definitions of the two hub tools (descriptions in English, for the model).
pub fn definitions() -> Vec<Value> {
    let object =
        |props: Value, required: &[&str]| json!({"type": "object", "properties": props, "required": required, "additionalProperties": false});
    vec![
        json!({"name": TOOLS_TOOL, "description": "The media tools: work on media files themselves, without an app (inspect a file, look at its frames, cut, join, fit to a length or aspect, captions, sound and loudness, graphics, delivery exports, a whole edit from one project file). Without `tool`: every tool in one line, with whether it only reads. With `tool`: its arguments and examples. Call it before media_run.",
               "inputSchema": object(json!({"tool": {"type": "string", "description": "One tool's name, for its arguments and examples."}}), &[]),
               "annotations": {"readOnlyHint": true}}),
        json!({"name": RUN_TOOL, "description": "Run one media tool: {tool, arguments}, with the arguments media_tools {tool} lists. Give absolute paths (a relative one is taken from the task folder). A tool that only reads (probe, check) works in every mode. look saves PNGs of frames in the screenshots folder and returns them as images: use it to see a video. A tool that writes makes a new file: pass `output` in the task's folders (see workspace_info: results, assets); it never writes over a file, and never changes its input. Run probe on a file before planning work on it. A call ends after ten minutes: for longer work (a long render or export) pass `background: true`, which starts it and answers at once with a job id for media_job.",
               "inputSchema": object(json!({
                   "tool": {"type": "string", "description": "The tool's name, from media_tools."},
                   "arguments": {"type": "object", "description": "The tool's arguments by name, as media_tools {tool} lists them."},
                   "background": {"type": "boolean", "description": "Start a tool that writes a file and answer at once with a job id; media_job {id} then waits for it and gives its result. The job is stopped when this task ends, so read its result before you finish. A tool that only reads or looks answers at once either way."}}), &["tool"]),
               "annotations": {"readOnlyHint": false}}),
        json!({"name": JOB_TOOL, "description": "A media tool started with media_run {background: true}: how far it is, or its result once it ended. Waits up to `wait_seconds` for the end (default 30, at most 600); while the answer says `running`, call it again. Do not start the same work a second time, and do not finish the task while a job you need still runs: it is stopped with the task.",
               "inputSchema": object(json!({
                   "id": {"type": "string", "description": "The job's id, as media_run gave it."},
                   "wait_seconds": {"type": "number", "minimum": 0, "description": "Wait at most this many seconds for the job to end (default 30, at most 600); 0 answers at once."}}), &["id"]),
               "annotations": {"readOnlyHint": true}}),
    ]
}

/// One media tool to run in the background, as the hub hands it over once the call is checked
/// and allowed.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub tool: String,
    /// The arguments as they are sent ([`Checked::arguments`]).
    pub arguments: Value,
    /// What the arguments name as outputs and as inputs, for [`written`] when it ends.
    pub outputs: Vec<PathBuf>,
    pub inputs: Vec<PathBuf>,
    /// What the run's audit record says besides its outcome (the mode, the fence, the role).
    pub audit: Value,
}

/// Where a background job is.
#[derive(Debug, Clone, PartialEq)]
pub enum JobState {
    Running,
    /// The tool answered (its answer may be that it failed), and these files were written.
    Ended {
        result: ToolResult,
        files: Vec<PathBuf>,
    },
    /// It got to no answer: stopped with its task, out of time, the server was lost.
    Failed(String),
}

/// What `media_job` is told about a job.
#[derive(Debug, Clone, PartialEq)]
pub struct JobReport {
    pub id: String,
    pub tool: String,
    pub state: JobState,
    /// How long it has run, or ran.
    pub elapsed: Duration,
    /// The last the server said about how far it is, as a line.
    pub progress: Option<String>,
}

/// The answer to `media_run {background: true}`.
pub fn job_started(id: &str, job: &Job) -> ToolResult {
    let next = format!(
        "It runs in the background. Read it with media_job {{\"id\": \"{id}\", \"wait_seconds\": 60}}, again while it says running. It is stopped when this task ends: wait for its result before you finish, and do not start the same work again."
    );
    ToolResult::text(json!({"job": id, "tool": job.tool, "state": "running", "outputs": job.outputs, "next": next}).to_string())
}

/// The answer to `media_job`: a line about the job, then (once it ended) what the tool said.
pub fn job_answer(report: JobReport) -> Result<ToolResult, String> {
    let JobReport { id, tool, state, elapsed, progress } = report;
    let mut about = json!({"job": id, "tool": tool, "elapsed_s": elapsed.as_secs()});
    match state {
        JobState::Running => {
            about["state"] = json!("running");
            if let Some(progress) = progress {
                about["progress"] = json!(progress);
            }
            about["next"] = json!("Still running: call media_job again to wait for it. Do not start the same work again.");
            Ok(ToolResult::text(about.to_string()))
        }
        JobState::Ended { result, files } => {
            about["state"] = json!(if result.is_error { "failed" } else { "done" });
            about["files"] = json!(files);
            let mut content = vec![json!({"type": "text", "text": about.to_string()})];
            content.extend(result.content);
            Ok(ToolResult { content, is_error: result.is_error })
        }
        JobState::Failed(why) => Err(format!("media job {id} ({tool}): {why}")),
    }
}

/// `wait_seconds` of `media_job`: [`JOB_WAIT`] when not given, never above [`JOB_WAIT_MAX`].
pub fn job_wait(given: Option<&Value>) -> Result<Duration, String> {
    let Some(given) = given.filter(|v| !v.is_null()) else { return Ok(JOB_WAIT) };
    match given.as_f64().filter(|s| s.is_finite() && *s >= 0.0) {
        Some(seconds) => Ok(Duration::from_secs_f64(seconds.min(JOB_WAIT_MAX.as_secs_f64()))),
        None => Err("`wait_seconds` must be a number of seconds, 0 or more".into()),
    }
}

/// What a media tool does to files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Reads media and reports; writes nothing (the server marks it `readOnlyHint`).
    Reads,
    /// Writes pictures of the media for the agent to see ([`LOOK`]).
    Looks,
    /// Writes new media or other files.
    Writes,
}

impl Role {
    /// The role of the tool `definition` (an entry of the server's `tools/list`).
    pub fn of(definition: &Value) -> Self {
        if name_of(definition) == LOOK {
            Self::Looks
        } else if definition.pointer("/annotations/readOnlyHint").and_then(Value::as_bool) == Some(true) {
            Self::Reads
        } else {
            Self::Writes
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Reads => "reads",
            Self::Looks => "looks",
            Self::Writes => "writes",
        }
    }
}

fn name_of(definition: &Value) -> &str {
    definition.get("name").and_then(Value::as_str).unwrap_or_default()
}

/// The tool called `name` among `tools`, or a sentence for the agent.
pub fn find<'a>(tools: &'a [Value], name: &str) -> Result<&'a Value, String> {
    tools.iter().find(|t| name_of(t) == name).ok_or_else(|| format!("There is no media tool `{name}`. media_tools lists them."))
}

/// `media_tools` without a tool: every tool in one line.
pub fn listing(tools: &[Value]) -> Value {
    let rows: Vec<Value> = tools
        .iter()
        .map(|t| {
            let role = Role::of(t);
            let does = t.get("description").and_then(Value::as_str).unwrap_or_default();
            // The first line says what it is; the rest is detail for `media_tools {tool}`.
            let does = crate::hub::short(does.lines().next().unwrap_or_default());
            json!({"tool": name_of(t), "does": does, "role": role.label(), "reads_only": role == Role::Reads})
        })
        .collect();
    json!({
        "tools": rows,
        "note": "media_tools {tool} gives a tool's arguments and examples; media_run {tool, arguments} runs it. reads: works in every mode. looks: PNGs into the screenshots folder. writes: a new file in the task's folders.",
    })
}

/// `media_tools {tool}`: the tool's arguments and examples.
pub fn detail(tool: &Value, examples: Option<&Value>) -> Value {
    let role = Role::of(tool);
    json!({
        "tool": name_of(tool),
        "description": tool.get("description").cloned().unwrap_or(Value::Null),
        "role": role.label(),
        "reads_only": role == Role::Reads,
        "arguments": tool.get("inputSchema").cloned().unwrap_or_else(|| json!({})),
        "examples": examples.or_else(|| tool.get("examples")).cloned().unwrap_or_else(|| json!([])),
    })
}

/// The task's folders, as the media tools see them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// Where the server works (the session's or the task's folder): a relative path is taken
    /// from here.
    pub home: PathBuf,
    /// Where the task may write: its folder, its results, assets and exchange.
    pub writable: Vec<PathBuf>,
    /// Where it may read: those, the material and the workspace.
    pub readable: Vec<PathBuf>,
    /// `<task>/screenshots`: where a look goes.
    pub screenshots: PathBuf,
    /// Named to the agent as the place for an output.
    pub results: PathBuf,
}

/// How the pack's server is started for a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Server<'a> {
    /// Its working folder.
    pub home: &'a Path,
    /// The folders it may read and write; `None`: no fence (the Dangerous mode).
    pub roots: Option<&'a [PathBuf]>,
}

impl Folders {
    /// The server for these folders, with its fence or (the Dangerous mode) without.
    pub fn server(&self, fenced: bool) -> Server<'_> {
        Server { home: &self.home, roots: fenced.then_some(self.readable.as_slice()) }
    }
}

/// The folders the server may touch for one call: what the task may read, and the folder of each
/// output outside that (a call with one reaches the server only in the Dangerous mode, which has
/// no fence, or after the user allowed it).
pub fn roots_for(folders: &Folders, checked: &Checked) -> Vec<PathBuf> {
    let mut roots = folders.readable.clone();
    for output in &checked.outputs {
        if !inside(output, &roots)
            && let Some(parent) = output.parent()
        {
            roots.push(parent.to_path_buf());
        }
    }
    roots
}

/// One call, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    /// The arguments as they are sent: listed paths absolute, a look's `output` filled in.
    pub arguments: Value,
    /// What the call would do, for the policy.
    pub effect: ToolEffect,
    /// The files and folders the arguments name as outputs.
    pub outputs: Vec<PathBuf>,
    /// The files and folders the arguments name to read.
    pub inputs: Vec<PathBuf>,
    /// The outputs in the task's folders that are files already: the call would write over them.
    pub replaces: Vec<PathBuf>,
}

impl Checked {
    /// The user was asked about this call and allowed it. When what they allowed is writing over
    /// a file that is there, the tool is told so (`overwrite`, where it takes one): it refuses
    /// to replace a file by itself, and the user is not asked a second time for the same thing.
    pub fn approved(&mut self, tool: &Value) {
        let over = matches!(&self.effect, ToolEffect::Risky { risk: Risk::Overwrite, .. }) && !self.replaces.is_empty();
        if over
            && tool.pointer("/inputSchema/properties/overwrite").is_some()
            && let Some(sent) = self.arguments.as_object_mut()
        {
            sent.insert("overwrite".to_owned(), Value::Bool(true));
        }
    }
}

/// Whether `path` is in one of `roots`, with `..` and symlinks resolved.
fn inside(path: &Path, roots: &[PathBuf]) -> bool {
    let real = resolve(&lexical(path));
    roots.iter().any(|root| real.starts_with(resolve(&lexical(root))))
}

fn is_output_key(key: &str) -> bool {
    OUTPUT_KEYS.contains(&key) || key.starts_with("write_") || key.ends_with("_out")
}

/// How strict an effect is: the strictest one of a call's arguments is the call's.
fn rank(effect: &ToolEffect) -> u8 {
    match effect {
        ToolEffect::Read => 0,
        ToolEffect::Look => 1,
        ToolEffect::Write => 2,
        ToolEffect::Risky { .. } => 3,
        ToolEffect::Fenced { .. } => 4,
    }
}

/// The first free `NN-look.png` in `dir`. Not created: the tool refuses to write over a file.
fn free_look(dir: &Path) -> PathBuf {
    let taken = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|e| e.file_name().to_str().and_then(|n| n.split('-').next()).and_then(|n| n.parse::<u32>().ok()))
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    dir.join(format!("{:02}-{LOOK}.png", taken + 1))
}

/// Work out what the call of `tool` (an entry of the server's `tools/list`) with `arguments`
/// would read and write. `fenced` is `false` in the Dangerous mode: paths are still made
/// absolute, and nothing is refused here.
///
/// `Err`: the arguments cannot be used as they are; the text tells the agent what to pass.
pub fn check(tool: &Value, arguments: &Value, folders: &Folders, fenced: bool) -> Result<Checked, String> {
    let name = name_of(tool);
    let role = Role::of(tool);
    let Some(given) = arguments.as_object() else { return Err(format!("`arguments` of `{name}` must be an object of its arguments by name.")) };
    if fenced && given.get("argv").is_some_and(|v| !v.is_null()) {
        return Err(format!(
            "Pass the arguments of `{name}` by name (media_tools {{\"tool\": \"{name}\"}} lists them): a raw `argv` cannot be checked, and is taken only in the Dangerous mode."
        ));
    }
    let absolute = |text: &str| {
        let path = Path::new(text);
        lexical(&if path.is_absolute() { path.to_path_buf() } else { folders.home.join(path) })
    };
    let mut effect = match role {
        Role::Reads => ToolEffect::Read,
        Role::Looks => ToolEffect::Look,
        Role::Writes => ToolEffect::Write,
    };
    let mut stricter = |found: ToolEffect| {
        if rank(&found) > rank(&effect) {
            effect = found;
        }
    };
    let mut sent = given.clone();
    let mut outputs: Vec<PathBuf> = Vec::new();
    let mut inputs: Vec<PathBuf> = Vec::new();
    let mut replaces: Vec<PathBuf> = Vec::new();
    for (key, value) in given {
        let texts: Vec<&str> = match value {
            Value::String(s) => vec![s.as_str()],
            Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
            _ => continue,
        };
        let output = is_output_key(key);
        let listed = output || INPUT_KEYS.contains(&key.as_str());
        let mut rewritten: Vec<Value> = Vec::new();
        for text in texts {
            let is_path = !text.trim().is_empty() && (listed || (Path::new(text).is_absolute() && !TEXT_KEYS.contains(&key.as_str())));
            if !is_path {
                rewritten.push(json!(text));
                continue;
            }
            let path = absolute(text);
            rewritten.push(json!(path));
            if output {
                let place = if role == Role::Looks { std::slice::from_ref(&folders.screenshots) } else { folders.writable.as_slice() };
                if !inside(&path, &folders.writable) {
                    stricter(ToolEffect::Risky { why: format!("`{key}` ({}) is outside this task's folders", path.display()), risk: Risk::Files });
                } else if path.is_file() {
                    stricter(ToolEffect::Risky { why: format!("it would write over the existing file {}", path.display()), risk: Risk::Overwrite });
                    replaces.push(path.clone());
                } else if !inside(&path, place) {
                    // A look outside the screenshots folder is a file like any other.
                    stricter(ToolEffect::Write);
                } else if role == Role::Reads {
                    stricter(ToolEffect::Write);
                }
                outputs.push(path);
            } else {
                if !inside(&path, &folders.readable) {
                    stricter(ToolEffect::Fenced {
                        why: format!(
                            "`{key}` ({}) is outside the folders this task may read (its own, the material and the workspace)",
                            path.display()
                        ),
                    });
                }
                inputs.push(path);
            }
        }
        // Only a listed argument is rewritten: other text stays exactly as given.
        if listed {
            let new = if value.is_array() { Value::Array(rewritten) } else { rewritten.into_iter().next().unwrap_or(Value::Null) };
            sent.insert(key.clone(), new);
        }
    }
    if given.get("overwrite").and_then(Value::as_bool) == Some(true) {
        stricter(ToolEffect::Risky { why: "`overwrite` lets it replace existing files".into(), risk: Risk::Overwrite });
    }
    let has_output = given.get("output").is_some_and(|v| !v.is_null());
    if role == Role::Looks && !has_output {
        // Without one the pictures would land next to the video.
        let path = free_look(&folders.screenshots);
        sent.insert("output".to_owned(), json!(path));
        outputs.push(path);
    }
    let takes_output = tool.pointer("/inputSchema/properties/output").is_some();
    let dry = given.get("dry_run").and_then(Value::as_bool) == Some(true);
    if fenced && role == Role::Writes && takes_output && !has_output && !dry && inputs.iter().any(|p| !inside(p, &folders.writable)) {
        return Err(format!(
            "`{name}` would write its result next to its input, which is not in this task's folders. Pass `output`: the absolute path of a new file in {} (see workspace_info: results, assets).",
            folders.results.display()
        ));
    }
    Ok(Checked { arguments: Value::Object(sent), effect, outputs, inputs, replaces })
}

/// Every text in `v`, also inside lists and objects.
fn texts<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(items) => items.iter().for_each(|i| texts(i, out)),
        Value::Object(map) => map.values().for_each(|i| texts(i, out)),
        _ => {}
    }
}

/// The files a call wrote: the outputs its arguments named and every file its answer names, as
/// far as they are files changed since `since` (taken right before the call) and not one of the
/// call's `inputs`. A look's pictures next to its `output` count too (one per frame, named after
/// it).
pub fn written(result: &ToolResult, named: &[PathBuf], inputs: &[PathBuf], since: SystemTime) -> Vec<PathBuf> {
    // File times may be coarser than the clock.
    let since = since.checked_sub(Duration::from_secs(2)).unwrap_or(since);
    let fresh = |path: &Path| path.is_file() && std::fs::metadata(path).and_then(|m| m.modified()).is_ok_and(|at| at >= since);
    let mut candidates: Vec<PathBuf> = named.to_vec();
    for path in named {
        // Frames named after the output: `<stem>…<ext>` in its folder.
        let (Some(dir), Some(stem)) = (path.parent(), path.file_stem().and_then(|s| s.to_str())) else { continue };
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        let mut siblings: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(stem)))
            .collect();
        siblings.sort();
        candidates.extend(siblings);
    }
    for block in &result.content {
        let Some(text) = block.get("text").and_then(Value::as_str) else { continue };
        match serde_json::from_str::<Value>(text) {
            Ok(document) => {
                let mut found = Vec::new();
                texts(&document, &mut found);
                candidates.extend(found.into_iter().filter(|t| Path::new(t).is_absolute()).map(PathBuf::from));
            }
            Err(_) => candidates.extend(text.lines().map(str::trim).filter(|t| Path::new(t).is_absolute()).map(PathBuf::from)),
        }
    }
    let mut files: Vec<PathBuf> = Vec::new();
    for path in candidates {
        if files.len() < WRITTEN_MAX && !files.contains(&path) && !inputs.contains(&path) && fresh(&path) {
            files.push(path);
        }
    }
    files
}

/// The pictures of a look among `files`, as image content for its answer (the first
/// [`LOOK_IMAGES`], at most [`LOOK_BYTES`] together).
pub fn look_images(files: &[PathBuf]) -> Vec<Value> {
    let mut images = Vec::new();
    let mut total = 0u64;
    for path in files.iter().filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("png"))) {
        let Ok(bytes) = std::fs::read(path) else { continue };
        total += bytes.len() as u64;
        if images.len() >= LOOK_IMAGES || total > LOOK_BYTES {
            break;
        }
        images.push(json!({"type": "image", "data": crate::hub::base64(&bytes), "mimeType": "image/png"}));
    }
    images
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(name: &str, read_only: bool) -> Value {
        json!({"name": name, "description": format!("{name}: first line.\nMore about it."),
               "inputSchema": {"type": "object", "properties": {"input": {"type": "string"}, "output": {"type": "string"}}},
               "annotations": {"readOnlyHint": read_only}})
    }

    /// A workspace with a session folder (the task's), a material folder and a folder outside.
    struct Lab {
        _tmp: tempfile::TempDir,
        root: PathBuf,
        folders: Folders,
    }

    fn lab() -> Lab {
        let tmp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(tmp.path()).unwrap();
        let home = root.join("workspace/sessions/s1");
        for dir in ["workspace/sessions/s1/screenshots", "workspace/sessions/s2", "material", "elsewhere"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        for file in ["material/clip.mp4", "workspace/sessions/s1/clip.mp4", "workspace/sessions/s1/done.mp4", "elsewhere/secret.mp4"] {
            std::fs::write(root.join(file), b"x").unwrap();
        }
        let folders = Folders {
            home: home.clone(),
            writable: vec![home.clone()],
            readable: vec![home.clone(), root.join("material"), root.join("workspace")],
            screenshots: home.join("screenshots"),
            results: home.clone(),
        };
        Lab { _tmp: tmp, root, folders }
    }

    fn effect(lab: &Lab, tool: &Value, arguments: Value) -> ToolEffect {
        check(tool, &arguments, &lab.folders, true).unwrap().effect
    }

    #[test]
    fn roles_and_the_listing() {
        let tools = [tool("probe", true), tool(LOOK, false), tool("cut", false)];
        assert_eq!(tools.iter().map(Role::of).collect::<Vec<_>>(), [Role::Reads, Role::Looks, Role::Writes]);
        let list = listing(&tools);
        assert_eq!(list["tools"][0], json!({"tool": "probe", "does": "probe: first line.", "role": "reads", "reads_only": true}));
        assert_eq!((&list["tools"][1]["role"], &list["tools"][2]["reads_only"]), (&json!("looks"), &json!(false)));
        let one = detail(&tools[2], Some(&json!([{"command": "cut.py in.mp4 --start 1"}])));
        assert_eq!(one["arguments"]["properties"]["output"], json!({"type": "string"}));
        assert_eq!(one["examples"][0]["command"], "cut.py in.mp4 --start 1");
        assert!(find(&tools, "nope").unwrap_err().contains("no media tool `nope`"));
    }

    #[test]
    fn reading_is_reading_inside_what_the_task_may_read() {
        let lab = lab();
        let probe = tool("probe", true);
        assert_eq!(effect(&lab, &probe, json!({"inputs": [lab.root.join("material/clip.mp4")]})), ToolEffect::Read);
        // A relative path is the task folder's, and is sent absolute.
        let checked = check(&probe, &json!({"inputs": ["clip.mp4"], "field": "duration"}), &lab.folders, true).unwrap();
        assert_eq!(checked.effect, ToolEffect::Read);
        assert_eq!(checked.arguments, json!({"inputs": [lab.folders.home.join("clip.mp4")], "field": "duration"}));
        // Outside: fenced, however the path is spelled.
        for path in [lab.root.join("elsewhere/secret.mp4"), lab.folders.home.join("../../../elsewhere/secret.mp4")] {
            assert!(matches!(effect(&lab, &probe, json!({"inputs": [path]})), ToolEffect::Fenced { .. }));
        }
        // An absolute path in an argument that is not listed counts; text for people does not.
        assert!(matches!(effect(&lab, &probe, json!({"profile": lab.root.join("elsewhere/p.json")})), ToolEffect::Fenced { .. }));
        assert_eq!(effect(&lab, &probe, json!({"title": "/r/videos", "profile": "sns-short"})), ToolEffect::Read);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_that_leads_out_is_outside() {
        let lab = lab();
        std::os::unix::fs::symlink(lab.root.join("elsewhere"), lab.folders.home.join("link")).unwrap();
        let probe = tool("probe", true);
        assert!(matches!(effect(&lab, &probe, json!({"inputs": ["link/secret.mp4"]})), ToolEffect::Fenced { .. }));
        let cut = tool("cut", false);
        assert!(matches!(effect(&lab, &cut, json!({"input": "clip.mp4", "output": "link/out.mp4"})), ToolEffect::Risky { risk: Risk::Files, .. }));
    }

    #[test]
    fn writing_a_new_file_in_the_tasks_folders_is_a_change_everything_else_is_risky() {
        let lab = lab();
        let cut = tool("cut", false);
        let input = lab.root.join("material/clip.mp4");
        let checked = check(&cut, &json!({"input": input, "output": "cut.mp4"}), &lab.folders, true).unwrap();
        assert_eq!((checked.effect, checked.outputs.as_slice()), (ToolEffect::Write, [lab.folders.home.join("cut.mp4")].as_slice()));
        // Over a file that is there.
        let over = effect(&lab, &cut, json!({"input": input, "output": "done.mp4"}));
        assert!(matches!(&over, ToolEffect::Risky { risk: Risk::Overwrite, why } if why.contains("done.mp4")), "{over:?}");
        assert!(matches!(effect(&lab, &cut, json!({"input": input, "output": "new.mp4", "overwrite": true})), ToolEffect::Risky { .. }));
        // In another session's folder, in the material, outside the workspace.
        for place in ["workspace/sessions/s2/out.mp4", "material/out.mp4", "elsewhere/out.mp4"] {
            let got = effect(&lab, &cut, json!({"input": input, "output": lab.root.join(place)}));
            assert!(matches!(&got, ToolEffect::Risky { risk: Risk::Files, .. }), "{place}: {got:?}");
        }
        // Every argument that names something written counts, not only `output`.
        assert!(matches!(effect(&lab, &cut, json!({"input": "clip.mp4", "write_srt": lab.root.join("elsewhere/a.srt")})), ToolEffect::Risky { .. }));
        // A read-only tool told to write is a writing call.
        assert_eq!(effect(&lab, &tool("probe", true), json!({"inputs": ["clip.mp4"], "plan": "plan.json"})), ToolEffect::Write);
    }

    #[test]
    fn a_result_next_to_an_input_outside_the_tasks_folders_needs_an_output() {
        let lab = lab();
        let cut = tool("cut", false);
        let refused = check(&cut, &json!({"input": lab.root.join("material/clip.mp4"), "start": "1"}), &lab.folders, true).unwrap_err();
        assert!(refused.contains("Pass `output`") && refused.contains(&lab.folders.results.display().to_string()), "{refused}");
        // Next to an input of its own, or with nothing written, it is fine.
        assert_eq!(effect(&lab, &cut, json!({"input": "clip.mp4", "start": "1"})), ToolEffect::Write);
        assert_eq!(effect(&lab, &cut, json!({"input": lab.root.join("material/clip.mp4"), "dry_run": true})), ToolEffect::Write);
        // A raw command line cannot be checked.
        assert!(check(&cut, &json!({"argv": ["in.mp4", "-o", "/etc/x"]}), &lab.folders, true).unwrap_err().contains("by name"));
        assert!(check(&cut, &json!("in.mp4"), &lab.folders, true).unwrap_err().contains("must be an object"));
    }

    #[test]
    fn a_look_goes_into_the_screenshots() {
        let lab = lab();
        let look = tool(LOOK, false);
        std::fs::write(lab.folders.screenshots.join("03-photocraft.png"), b"x").unwrap();
        let checked = check(&look, &json!({"input": lab.root.join("material/clip.mp4"), "tiles": "4x3"}), &lab.folders, true).unwrap();
        assert_eq!(checked.effect, ToolEffect::Look);
        let out = lab.folders.screenshots.join("04-look.png");
        assert_eq!((checked.arguments["output"].as_str(), checked.outputs.as_slice()), (out.to_str(), [out.clone()].as_slice()));
        assert!(!out.exists(), "the name is only chosen: the tool refuses to write over a file");
        // Given a place: the screenshots stay a look, another folder of the task is a file.
        assert_eq!(effect(&lab, &look, json!({"input": "clip.mp4", "output": "screenshots/sheet.png"})), ToolEffect::Look);
        assert_eq!(effect(&lab, &look, json!({"input": "clip.mp4", "output": "sheet.png"})), ToolEffect::Write);
        assert!(matches!(effect(&lab, &look, json!({"input": "clip.mp4", "output": lab.root.join("elsewhere/s.png")})), ToolEffect::Risky { .. }));
    }

    #[test]
    fn nothing_is_refused_without_the_fence() {
        let lab = lab();
        let cut = tool("cut", false);
        let checked = check(&cut, &json!({"argv": ["x"], "input": "clip.mp4"}), &lab.folders, false).unwrap();
        assert_eq!(checked.arguments["input"], json!(lab.folders.home.join("clip.mp4")));
        assert!(check(&cut, &json!({"input": lab.root.join("elsewhere/secret.mp4")}), &lab.folders, false).is_ok());
        assert_eq!(lab.folders.server(false).roots, None);
        assert_eq!(lab.folders.server(true).roots, Some(lab.folders.readable.as_slice()));
    }

    #[test]
    fn written_files_are_the_named_and_the_reported_ones_that_are_new() {
        let lab = lab();
        let since = SystemTime::now();
        let home = &lab.folders.home;
        for name in ["out.mp4", "out.srt", "screenshots/01-look.png", "screenshots/01-look_0002.png"] {
            std::fs::write(home.join(name), crate::hub::base64(b"x")).unwrap();
        }
        // An old file the answer names is not an output.
        let old = home.join("clip.mp4");
        let past = SystemTime::now() - Duration::from_secs(3600);
        std::fs::File::options().write(true).open(&old).unwrap().set_modified(past).unwrap();
        let answer =
            ToolResult::text(json!({"output": home.join("out.mp4"), "input": old, "sidecars": [home.join("out.srt")], "frames": 3}).to_string());
        assert_eq!(written(&answer, &[home.join("out.mp4")], &[], since), [home.join("out.mp4"), home.join("out.srt")]);
        // Nor is an input, however new it is.
        assert_eq!(written(&answer, &[home.join("out.mp4")], &[home.join("out.srt")], since), [home.join("out.mp4")]);
        // A look: its frames next to the output, and paths in plain text.
        let plain = ToolResult::text(format!("{}\nwrote 2 frames", home.join("screenshots/01-look_0002.png").display()));
        let files = written(&plain, &[home.join("screenshots/01-look.png")], &[], since);
        assert_eq!(files, [home.join("screenshots/01-look.png"), home.join("screenshots/01-look_0002.png")]);
        assert_eq!(look_images(&files).len(), 2);
        assert_eq!(look_images(&[home.join("out.mp4")]).len(), 0);
    }
}
