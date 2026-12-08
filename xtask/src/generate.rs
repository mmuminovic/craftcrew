//! `cargo xtask smoke --generate codex|gemini`: one picture from the real CLI's own image tool,
//! on the user's subscription. Run by hand only, by the user (it spends a little of the
//! subscription's image allowance), never from `cargo xtask ci` and never by an agent.
//!
//! Four facts CraftCrew's `generate_image` rests on (docs/ARCHITECTURE.md › AI generation). For
//! Codex they were answered by the run of 2026-12-08 (docs/SMOKE.md, codex-cli 0.171.0) and the
//! hub's command and reader were made to fit; a new run checks them again after a CLI update.
//! For `agy` none is answered yet. This run records what answers them:
//!
//! 1. whether the CLI offers its image tool in a headless run (`codex exec`, `agy` in print mode);
//! 2. which event of the `--json` / `stream-json` output carries the picture;
//! 3. where the file lands (the run's folder, or the CLI's own: `$CODEX_HOME/generated_images`,
//!    `~/.gemini/…`);
//! 4. whether a permission is asked, and what a headless run does then.
//!
//! How: the CLI is found and its sign-in checked as for a task (subscription only; for Codex the
//! `image_generation` feature must be listed, else nothing is sent). Then **one** prompt goes to it
//! through `spawn_agent_process`, in a temporary folder: for Codex with the very command the hub's
//! `generate_image` starts (`craftcrew_agents::codex::image_command`), and the section says what
//! CraftCrew's own reader of that output (`image_output`) made of it; for `agy` with the command
//! the adapter builds for a standard task, without the hub. The whole output is kept there
//! (`events.jsonl`, `stderr.txt`, `command.txt`); pictures that appeared are looked for in that
//! folder, in the CLI's own folder and at every path the events name; a section with the command,
//! the kinds of events, the pictures, the lines about a permission and the time is appended to
//! `docs/SMOKE.md`, where the four answers are then written by hand.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use craftcrew_agents::adapter::{AgentRunOptions, CommandSpec, get_adapter};
use craftcrew_agents::capabilities::{CODEX_NO_IMAGE_FEATURE, ImageFeature, ask_features, image_feature};
use craftcrew_agents::codex::{CodexUserExtras, ImageRun, image_command, image_output, user_extras};
use craftcrew_agents::spawn::{AgentStdin, GroupSignal, SpawnOptions, path_with_bin_dir, spawn_agent_process};
use craftcrew_proto::{AgentKind, PermissionMode};
use serde_json::Value;

/// The one prompt. It names no tool (so a line that names one is the CLI's or the agent's own)
/// and asks for the file to stay where the tool saved it.
pub const PROMPT: &str = "This is a one-picture check. With your own built-in tool for making pictures, make exactly one picture: \
a plain red circle on a white background, square. Do not draw it with code, SVG or a shell command, and make no second picture. Leave the \
file where the tool saved it: do not move, copy or rename it. Then answer in three lines: the name of the tool you used, the full path of \
the file, and whether you were asked to allow anything. If you have no such tool, answer only `no image tool`.";

/// Part of [`PROMPT`]: a line with it is the prompt given back, not something the CLI said.
const PROMPT_MARK: &str = "one-picture check";

/// How long the CLI gets. A run that waits for a permission nobody can give ends here.
pub const LIMIT: Duration = Duration::from_secs(300);

const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif"];

/// How deep the folders are searched for a new picture.
const DEPTH: usize = 8;

/// What in a line says it is about making a picture.
const PICTURE_WORDS: &[&str] = &["image_gen", "imagegen", "image_generation", "imagegeneration", "generate_image", "saved_path", "generated_images"];

/// What in a line says it is about a permission.
const PERMISSION_WORDS: &[&str] = &["permission", "approval", "approve", "denied", "not allowed", "elicitation"];

/// How much of one line goes into `docs/SMOKE.md` (the whole of it is in `events.jsonl`).
const LINE: usize = 300;

/// The agent `--generate` names. Claude Code has no image tool, so it is not one.
pub fn agent(name: &str) -> Result<AgentKind, String> {
    match name {
        "codex" => Ok(AgentKind::Codex),
        "gemini" | "agy" => Ok(AgentKind::Gemini),
        "claude" => Err("Claude Code has no image tool: `--generate` takes `codex` or `gemini`".to_owned()),
        other => Err(format!("`--generate` takes `codex` or `gemini`, not `{other}`")),
    }
}

/// What the user's Codex would load of their own (skills, MCP servers): turned off for the run,
/// as the hub does.
fn users_codex_extras() -> CodexUserExtras {
    match (home(), own_folder(AgentKind::Codex)) {
        (Some(home), Some(codex_home)) => user_extras(&home, &codex_home),
        _ => CodexUserExtras::default(),
    }
}

/// Codex's command: the very one the hub's `generate_image` starts for a picture
/// ([`image_command`]: a task's command with the image tool on, the user's own skills and servers
/// `own` off, Codex's own skills on, no hub), so the run answers for it.
pub fn codex_command(bin: &Path, dir: &Path, own: &CodexUserExtras) -> CommandSpec {
    image_command(&ImageRun {
        cwd: dir.join("work"),
        prompt: PROMPT.to_owned(),
        bin: Some(bin.to_owned()),
        user_skills: own.skills.clone(),
        user_mcp_servers: own.mcp_servers.clone(),
        ..ImageRun::default()
    })
}

/// The command, with [`PROMPT`] on stdin. Codex: [`codex_command`]. `agy`, which is no generator
/// yet: what the adapter builds for a standard task in `dir/work`, without the hub.
pub fn command(agent: AgentKind, bin: &Path, dir: &Path) -> CommandSpec {
    if agent == AgentKind::Codex {
        return codex_command(bin, dir, &users_codex_extras());
    }
    let mut opts = AgentRunOptions::new(dir.join("work"), dir, PROMPT, PermissionMode::Standard);
    opts.bin = Some(bin.to_owned());
    get_adapter(agent).build_command(&opts)
}

/// What the CLI did with the prompt.
pub struct Outcome {
    /// The arguments it really got.
    pub args: Vec<String>,
    /// Names of the variables kept out of its environment.
    pub removed_env: Vec<String>,
    pub status: String,
    pub took: Duration,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
}

fn reader(pipe: Option<impl std::io::Read + Send + 'static>) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

/// Runs `spec` in `cwd` and waits for its end, at most `limit` (then the whole process group is
/// ended).
pub fn run(bin: &Path, spec: &CommandSpec, cwd: &Path, limit: Duration) -> Result<Outcome, String> {
    let stdin = spec.stdin.as_ref().map_or(AgentStdin::Null, |s| AgentStdin::Bytes(s.clone().into_bytes()));
    let extra_env = path_with_bin_dir(bin).into_iter().collect();
    let started = Instant::now();
    let mut p = spawn_agent_process(bin, &spec.args, SpawnOptions { cwd: Some(cwd.to_owned()), stdin, extra_env }).map_err(|e| e.to_string())?;
    let out = reader(p.child.stdout.take());
    let err = reader(p.child.stderr.take());
    let mut timed_out = false;
    let status = loop {
        match p.child.try_wait() {
            Ok(Some(status)) => break status.to_string(),
            Ok(None) if started.elapsed() >= limit => {
                timed_out = true;
                let _ = p.signal_group(GroupSignal::Kill);
                let _ = p.child.kill();
                break p.child.wait().map_or_else(|e| e.to_string(), |s| s.to_string());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => {
                let _ = p.signal_group(GroupSignal::Kill);
                let _ = p.child.kill();
                return Err(format!("waiting for {}: {e}", bin.display()));
            }
        }
    };
    let took = started.elapsed();
    Ok(Outcome {
        args: p.args.clone(),
        removed_env: p.removed_env.clone(),
        status,
        took,
        timed_out,
        stdout: out.join().unwrap_or_default(),
        stderr: err.join().unwrap_or_default(),
    })
}

/// The kind of one event: Codex's `type` (with the item's type: `item.completed/agent_message`),
/// `agy`'s `event` (with the step's type and tool: `step_update/tool:generate_image`).
pub fn kind(v: &Value) -> Option<String> {
    if let Some(t) = v["type"].as_str() {
        return Some(v["item"]["type"].as_str().map_or_else(|| t.to_owned(), |item| format!("{t}/{item}")));
    }
    let event = v["event"].as_str()?;
    let step = &v["step_update"];
    Some(match (step["step_type"].as_str(), step["tool_name"].as_str()) {
        (Some(s), Some(tool)) => format!("{event}/{s}:{tool}"),
        (Some(s), None) => format!("{event}/{s}"),
        _ => event.to_owned(),
    })
}

fn kind_of_line(line: &str) -> String {
    serde_json::from_str::<Value>(line).ok().and_then(|v| kind(&v)).unwrap_or_else(|| "(not an event)".to_owned())
}

/// Every kind of event in the output with how many there were, in the order first seen.
pub fn event_kinds(stdout: &str) -> Vec<(String, usize)> {
    let mut kinds: Vec<(String, usize)> = Vec::new();
    for line in stdout.lines().filter(|l| !l.trim().is_empty()) {
        let kind = kind_of_line(line);
        match kinds.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, n)) => *n += 1,
            None => kinds.push((kind, 1)),
        }
    }
    kinds
}

fn shortened(line: &str) -> String {
    let line = line.trim();
    if line.chars().count() <= LINE {
        line.to_owned()
    } else {
        format!("{}… ({} characters)", line.chars().take(LINE).collect::<String>(), line.chars().count())
    }
}

fn has_any(line: &str, words: &[&str]) -> bool {
    let lower = line.to_ascii_lowercase();
    words.iter().any(|w| lower.contains(w))
}

fn names_a_picture(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    PICTURES.iter().any(|ext| lower.contains(&format!(".{ext}\"")) || lower.contains(&format!(".{ext}\\\"")) || lower.contains(&format!(".{ext}`")))
}

/// The events that speak of making a picture or name a picture file: (kind, the line shortened).
pub fn picture_events(stdout: &str) -> Vec<(String, String)> {
    stdout
        .lines()
        .filter(|l| !l.contains(PROMPT_MARK) && (has_any(l, PICTURE_WORDS) || names_a_picture(l)))
        .map(|l| (kind_of_line(l), shortened(l)))
        .collect()
}

/// The lines of both outputs that speak of a permission, shortened.
pub fn permission_lines(stdout: &str, stderr: &str) -> Vec<String> {
    let of = |text: &str, from: &str| -> Vec<String> {
        text.lines().filter(|l| !l.contains(PROMPT_MARK) && has_any(l, PERMISSION_WORDS)).map(|l| format!("{from}: {}", shortened(l))).collect()
    };
    let mut lines = of(stdout, "stdout");
    lines.extend(of(stderr, "stderr"));
    lines
}

/// The tools the CLI listed when it started (`agy`'s `init` event); Codex lists none.
pub fn listed_tools(stdout: &str) -> Option<Vec<String>> {
    stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find_map(|v| {
        let tools = v["init"]["tools"].as_array()?;
        Some(tools.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect())
    })
}

/// The agent's last answer: Codex's last `agent_message`, `agy`'s `result.response`.
pub fn last_message(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| {
            let codex = (v["item"]["type"] == "agent_message").then(|| v["item"]["text"].as_str().map(str::to_owned)).flatten();
            codex.or_else(|| v["result"]["response"].as_str().map(str::to_owned))
        })
        .rfind(|text| !text.trim().is_empty())
}

/// A picture file found after the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub path: PathBuf,
    pub bytes: u64,
    /// Width and height, for a PNG.
    pub size: Option<(u32, u32)>,
}

fn is_picture(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| PICTURES.iter().any(|p| e.eq_ignore_ascii_case(p)))
}

/// The size in a PNG's header.
fn png_size(path: &Path) -> Option<(u32, u32)> {
    let mut head = [0u8; 24];
    std::fs::File::open(path).ok()?.read_exact(&mut head).ok()?;
    if head.get(..8)? != b"\x89PNG\r\n\x1a\n" || head.get(12..16)? != b"IHDR" {
        return None;
    }
    let number = |at: usize| head.get(at..at + 4).and_then(|b| <[u8; 4]>::try_from(b).ok()).map(u32::from_be_bytes);
    Some((number(16)?, number(20)?))
}

fn picture(path: &Path, since: SystemTime) -> Option<Picture> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    let fresh = meta.modified().is_ok_and(|m| m >= since) || meta.created().is_ok_and(|c| c >= since);
    (meta.is_file() && is_picture(path) && fresh).then(|| Picture { path: path.to_owned(), bytes: meta.len(), size: png_size(path) })
}

fn walk(dir: &Path, since: SystemTime, depth: usize, found: &mut Vec<Picture>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            if depth > 0 {
                walk(&path, since, depth - 1, found);
            }
        } else if kind.is_file()
            && let Some(p) = picture(&path, since)
        {
            found.push(p);
        }
    }
}

/// Every string in an event that is the absolute path of a picture.
fn named_paths(v: &Value, out: &mut Vec<PathBuf>) {
    match v {
        Value::String(s) => {
            let path = Path::new(s.trim());
            if path.is_absolute() && is_picture(path) {
                out.push(path.to_owned());
            }
        }
        Value::Array(list) => list.iter().for_each(|x| named_paths(x, out)),
        Value::Object(map) => map.values().for_each(|x| named_paths(x, out)),
        _ => {}
    }
}

/// The pictures written since `since`: under `roots` (symlinks are not followed) and at the paths
/// the events name. Sorted, each once.
pub fn pictures_since(roots: &[PathBuf], stdout: &str, since: SystemTime) -> Vec<Picture> {
    let mut found = Vec::new();
    for root in roots {
        walk(root, since, DEPTH, &mut found);
    }
    let mut named = Vec::new();
    for v in stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
        named_paths(&v, &mut named);
    }
    found.extend(named.iter().filter_map(|p| picture(p, since)));
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found.dedup_by(|a, b| a.path == b.path);
    found
}

fn home() -> Option<PathBuf> {
    ["HOME", "USERPROFILE"].iter().find_map(|v| std::env::var_os(v).filter(|h| !h.is_empty())).map(PathBuf::from)
}

/// The CLI's own folder, where its tool may leave the picture: `$CODEX_HOME` (else `~/.codex`),
/// `~/.gemini`.
pub fn own_folder(agent: AgentKind) -> Option<PathBuf> {
    match agent {
        AgentKind::Codex => std::env::var_os("CODEX_HOME").filter(|h| !h.is_empty()).map(PathBuf::from).or_else(|| home().map(|h| h.join(".codex"))),
        AgentKind::Gemini => home().map(|h| h.join(".gemini")),
        AgentKind::Claude => None,
    }
}

/// What is known of the CLI before the prompt goes out.
pub struct Cli {
    pub agent: AgentKind,
    pub bin: PathBuf,
    pub version: Option<String>,
    /// Codex: what `codex features list` says about `image_generation`.
    pub feature: Option<String>,
}

/// One argument as a shell would need it written.
fn quoted(arg: &str) -> String {
    let plain = !arg.is_empty() && arg.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | '=' | ':' | ','));
    if plain { arg.to_owned() } else { format!("'{}'", arg.replace('\'', "'\\''")) }
}

fn megabytes(bytes: u64) -> String {
    if bytes >= 1_000_000 { format!("{}.{} MB", bytes / 1_000_000, bytes % 1_000_000 / 100_000) } else { format!("{} kB", bytes.div_ceil(1000)) }
}

/// The section for `docs/SMOKE.md`: what was run and what came back, then the four answers to
/// fill in. `pictures` were found under `searched`.
pub fn section(date: &str, cli: &Cli, dir: &Path, o: &Outcome, pictures: &[Picture], searched: &[PathBuf], limit: Duration) -> String {
    let name = cli.agent.as_str();
    let line = std::iter::once(quoted(&cli.bin.display().to_string())).chain(o.args.iter().map(|a| quoted(a))).collect::<Vec<_>>().join(" ");
    let mut t = format!("\n## {date} — `cargo xtask smoke --generate {name}`: one picture from the real CLI\n\n");
    t.push_str(&format!("- CLI: `{}`, version {}.", cli.bin.display(), cli.version.as_deref().unwrap_or("unknown")));
    if let Some(feature) = &cli.feature {
        t.push_str(&format!(" `codex features list`: {feature}."));
    }
    t.push_str(&format!("\n- Command, in `{}` (the prompt on stdin):\n\n  ```\n  {line}\n  ```\n", dir.join("work").display()));
    if !o.removed_env.is_empty() {
        t.push_str(&format!("- Kept out of its environment: {}.\n", o.removed_env.join(", ")));
    }
    t.push_str(&format!("- Prompt: \"{PROMPT}\"\n"));
    let end = if o.timed_out { format!("stopped at the limit of {} s ({})", limit.as_secs(), o.status) } else { o.status.clone() };
    t.push_str(&format!("- End: {end}, after {} s.\n", o.took.as_secs()));

    let kinds = event_kinds(&o.stdout);
    let total: usize = kinds.iter().map(|(_, n)| n).sum();
    let list = kinds.iter().map(|(k, n)| format!("`{k}` {n}")).collect::<Vec<_>>().join(", ");
    t.push_str(&format!(
        "- Events (`{}`, {total} lines): {}.\n",
        dir.join("events.jsonl").display(),
        if list.is_empty() { "none".to_owned() } else { list }
    ));
    if let Some(tools) = listed_tools(&o.stdout) {
        let image: Vec<&String> = tools.iter().filter(|tool| tool.to_ascii_lowercase().contains("image")).collect();
        let named = if image.is_empty() {
            "none with `image` in its name".to_owned()
        } else {
            image.iter().map(|tool| format!("`{tool}`")).collect::<Vec<_>>().join(", ")
        };
        t.push_str(&format!("- Tools the CLI listed at its start: {}; {named}.\n", tools.len()));
    }

    let about = picture_events(&o.stdout);
    if about.is_empty() {
        t.push_str("- Events about a picture: none.\n");
    } else {
        t.push_str("- Events about a picture:\n");
        for (kind, line) in about.iter().take(8) {
            t.push_str(&format!("  - `{kind}`: `{}`\n", line.replace('`', "'")));
        }
        if about.len() > 8 {
            t.push_str(&format!("  - … and {} more in `events.jsonl`\n", about.len() - 8));
        }
    }

    // What the hub's own reader makes of this output: the files `generate_image` would take.
    if cli.agent == AgentKind::Codex {
        let codex_home = own_folder(AgentKind::Codex).unwrap_or_else(|| dir.to_owned());
        let read = image_output(&o.stdout, &codex_home, home().as_deref());
        let there = |p: &PathBuf| format!("`{}`{}", p.display(), if p.exists() { "" } else { " (not there)" });
        let named = if read.named.is_empty() { "no file".to_owned() } else { read.named.iter().map(there).collect::<Vec<_>>().join(", ") };
        t.push_str(&format!(
            "- What `generate_image` reads from these events (`image_output`): conversation {}; it looks in {}; the answer names {named}; error: {}.\n",
            read.thread.as_deref().map_or_else(|| "**unknown** (no `thread.started`)".to_owned(), |id| format!("`{id}`")),
            read.folders.iter().map(there).collect::<Vec<_>>().join(", "),
            read.error.as_deref().map_or_else(|| "none".to_owned(), |e| format!("\"{}\"", shortened(e))),
        ));
    }

    let places = searched.iter().map(|p| format!("`{}`", p.display())).collect::<Vec<_>>().join(", ");
    if pictures.is_empty() {
        t.push_str(&format!("- Pictures that appeared: **none** (looked in {places} and at the paths the events name).\n"));
    } else {
        t.push_str(&format!("- Pictures that appeared (looked in {places} and at the paths the events name):\n"));
        for p in pictures {
            let size = p.size.map_or_else(String::new, |(w, h)| format!("{w}×{h}, "));
            let place = if p.path.starts_with(dir) { "inside the run's folder" } else { "outside the run's folder" };
            t.push_str(&format!("  - `{}` ({size}{}): {place}\n", p.path.display(), megabytes(p.bytes)));
        }
    }

    let asked = permission_lines(&o.stdout, &o.stderr);
    if asked.is_empty() {
        t.push_str("- Lines about a permission: none.\n");
    } else {
        t.push_str("- Lines about a permission:\n");
        for line in asked.iter().take(8) {
            t.push_str(&format!("  - `{}`\n", line.replace('`', "'")));
        }
        if asked.len() > 8 {
            t.push_str(&format!("  - … and {} more\n", asked.len() - 8));
        }
    }
    match last_message(&o.stdout) {
        Some(text) => t.push_str(&format!("- The agent's answer: \"{}\"\n", shortened(&text.replace('\n', " / ")))),
        None => t.push_str(&format!("- The agent's answer: none in the events (see `{}`).\n", dir.join("stderr.txt").display())),
    }
    t.push_str(
        "\nThe four answers (write them here after reading `events.jsonl`):\n\n\
         1. Image tool offered in a headless run (yes / no; its name): \n\
         2. The event that carries the picture (kind; the field with the path or the data): \n\
         3. Where the file landed (path; inside or outside the task's folder): \n\
         4. Permission (asked or not; what the headless run did; the rule that would allow it): \n",
    );
    t
}

/// `text` with the user's home folder written as `~`.
fn without_home(text: &str) -> String {
    match home() {
        Some(home) => {
            let home = home.display().to_string();
            if home.len() > 1 { text.replace(&home, "~") } else { text.to_owned() }
        }
        None => text.to_owned(),
    }
}

/// Sends the prompt to the CLI at `cli.bin`, keeps what it printed in `dir` and gives the section
/// for `docs/SMOKE.md`. `roots` are searched for the picture besides `dir`.
pub fn record(cli: &Cli, dir: &Path, roots: &[PathBuf], limit: Duration, date: &str) -> Result<String, String> {
    for sub in ["work", "exchange"] {
        let path = dir.join(sub);
        std::fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let spec = command(cli.agent, &cli.bin, dir);
    // A file made in the same second still counts.
    let since = SystemTime::now().checked_sub(Duration::from_secs(2)).unwrap_or(SystemTime::UNIX_EPOCH);
    eprintln!("$ {} {}  < the prompt", cli.bin.display(), spec.args.join(" "));
    let outcome = run(&cli.bin, &spec, &dir.join("work"), limit)?;
    let command = format!("{} {}\n\nstdin:\n{}\n", cli.bin.display(), outcome.args.join(" "), spec.stdin.as_deref().unwrap_or_default());
    for (file, text) in [("events.jsonl", &outcome.stdout), ("stderr.txt", &outcome.stderr), ("command.txt", &command)] {
        let path = dir.join(file);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let mut searched = vec![dir.to_owned()];
    searched.extend(roots.iter().cloned());
    let pictures = pictures_since(&searched, &outcome.stdout, since);
    Ok(without_home(&section(date, cli, dir, &outcome, &pictures, &searched, limit)))
}

fn now_utc() -> String {
    std::process::Command::new("/bin/date")
        .args(["-u", "+%Y-%m-%d %H:%M UTC"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

/// `cargo xtask smoke --generate <agent>`.
pub fn cmd(root: &Path, agent: AgentKind) -> Result<(), String> {
    let name = agent.as_str();
    let status = craftcrew_agents::auth::check(agent);
    let Some(bin) = craftcrew_agents::auth::locate(agent) else {
        return Err(status.problem.unwrap_or_else(|| format!("{name} was not found")));
    };
    if !status.ok() {
        return Err(format!("{name}: {}", status.problem.unwrap_or_else(|| "not signed in through the subscription".to_owned())));
    }
    // Codex says itself whether the tool is on; with it off the prompt would be spent for nothing.
    let feature = if agent == AgentKind::Codex {
        let extra_env: Vec<(String, String)> = path_with_bin_dir(&bin).into_iter().collect();
        Some(match ask_features(&bin, &extra_env).map(|text| image_feature(&text)) {
            Ok(ImageFeature::On(stage)) => format!("`image_generation` is on ({stage})"),
            Ok(ImageFeature::Off(stage)) => format!("`image_generation` is off in your settings ({stage}); the run turns it on itself"),
            Ok(ImageFeature::Missing) => return Err(CODEX_NO_IMAGE_FEATURE.to_owned()),
            Ok(ImageFeature::Unreadable(why)) | Err(why) => format!("not readable ({why})"),
        })
    } else {
        None
    };
    let dir = std::env::temp_dir().join(format!("craftcrew-generate-{name}-{}", std::process::id()));
    eprintln!(
        "This sends ONE prompt to the real `{}` on your subscription and asks it for ONE picture (a little of the plan's image allowance).\n\
         Everything it prints is kept in {}.\n",
        bin.display(),
        dir.display()
    );
    let cli = Cli { agent, bin, version: status.version, feature };
    let roots: Vec<PathBuf> = own_folder(agent).into_iter().collect();
    let text = record(&cli, &dir, &roots, LIMIT, &now_utc())?;
    let path = root.join("docs/SMOKE.md");
    let mut all = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    all.push_str(&text);
    std::fs::write(&path, all).map_err(|e| format!("{}: {e}", path.display()))?;
    eprintln!("{text}");
    println!("Recorded in {}: now write the four answers there (docs/SMOKE.md › How to check an agent's image tool).", path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real run's events (docs/SMOKE.md, 2026-12-08), shortened.
    const CODEX_EVENTS: &str = concat!(
        r#"{"type":"thread.started","thread_id":"t1"}"#,
        "\n",
        r#"{"type":"turn.started"}"#,
        "\n",
        r#"{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"I’ll use the imagegen skill to create the single picture."}}"#,
        "\n",
        r#"{"type":"item.completed","item":{"id":"item_1","type":"command_execution","command":"/bin/zsh -lc 'cat ~/.codex/skills/.system/imagegen/SKILL.md'","aggregated_output":"---\nname: \"imagegen\"\n---\n","exit_code":0,"status":"completed"}}"#,
        "\n",
        r#"{"type":"item.completed","item":{"id":"item_2","type":"agent_message","text":"image_gen\n/nowhere/generated_images/t1/exec-1.png\nI was not asked to allow anything."}}"#,
        "\n",
        r#"{"type":"turn.completed","usage":{"input_tokens":1}}"#,
        "\n"
    );

    const AGY_EVENTS: &str = concat!(
        r#"{"event":"init","conversation_id":"c1","init":{"cwd":"/w","tools":["view_file","generate_image"],"permission_mode":"accept-edits"}}"#,
        "\n",
        r#"{"event":"step_update","step_update":{"step_index":1,"state":"DONE","step_type":"tool","tool_name":"generate_image","tool_info":{"name":"generate_image","parameters":{"ImageName":"red_circle"},"error":{"type":"permission_denied","message":"tool not allowed in print mode"}}}}"#,
        "\n",
        r#"{"event":"result","result":{"status":"OK","response":"no image tool"}}"#,
        "\n"
    );

    #[test]
    fn only_the_two_generators_are_taken() {
        assert_eq!(agent("codex"), Ok(AgentKind::Codex));
        assert_eq!(agent("gemini"), Ok(AgentKind::Gemini));
        assert_eq!(agent("agy"), Ok(AgentKind::Gemini));
        assert!(agent("claude").unwrap_err().contains("no image tool"));
        assert!(agent("dalle").unwrap_err().contains("`codex` or `gemini`"));
    }

    #[test]
    fn the_command_is_the_adapters_own_with_the_prompt_on_stdin() {
        let dir = Path::new("/tmp/run");
        let own = CodexUserExtras {
            skills: vec!["/h/.agents/skills/mine/SKILL.md".into()],
            mcp_servers: vec!["figma".into()],
            ..CodexUserExtras::default()
        };
        let codex = codex_command(Path::new("/bin/codex"), dir, &own);
        assert_eq!(codex.bin, Path::new("/bin/codex"));
        let args = codex.args.join(" ");
        // Codex: the command of the hub's `generate_image`, flag for flag.
        assert!(
            args.contains("forced_login_method=\"chatgpt\"") && args.contains("exec --json") && args.contains("--sandbox workspace-write"),
            "{args}"
        );
        assert!(args.contains("-c features.plugins=false") && args.ends_with("-c features.image_generation=true -"), "{args}");
        let hubs = image_command(&ImageRun {
            cwd: dir.join("work"),
            prompt: PROMPT.to_owned(),
            bin: Some("/bin/codex".into()),
            user_skills: own.skills.clone(),
            user_mcp_servers: own.mcp_servers.clone(),
            ..ImageRun::default()
        });
        assert_eq!(codex, hubs);
        assert!(
            args.contains("-C /tmp/run/work") && args.contains("mcp_servers.figma.enabled=false") && args.contains("/h/.agents/skills/mine/SKILL.md"),
            "{args}"
        );
        assert!(!args.contains("mcp_servers.craftcrew") && !args.contains("bypass") && !args.contains(".system"), "{args}");
        assert_eq!(codex.stdin.as_deref(), Some(PROMPT));
        // The user's own run is the same command with what their Codex has.
        assert_eq!(command(AgentKind::Codex, Path::new("/bin/codex"), dir).stdin.as_deref(), Some(PROMPT));

        let agy = command(AgentKind::Gemini, Path::new("/bin/agy"), dir);
        let args = agy.args.join(" ");
        assert!(args.contains("--output-format stream-json") && args.contains("--mode accept-edits"), "{args}");
        let event: Value = serde_json::from_str(agy.stdin.as_deref().unwrap()).unwrap();
        assert_eq!(event["message"]["content"], PROMPT);
        // The prompt is never an argument, and it names no tool.
        for spec in [&codex, &agy] {
            assert!(spec.args.iter().all(|a| !a.contains(PROMPT_MARK)));
        }
        assert!(PROMPT.contains(PROMPT_MARK) && !has_any(PROMPT, PICTURE_WORDS) && !has_any(PROMPT, PERMISSION_WORDS));
    }

    #[test]
    fn events_are_counted_by_kind_and_the_ones_about_a_picture_found() {
        assert_eq!(
            event_kinds(CODEX_EVENTS),
            [
                ("thread.started".to_owned(), 1),
                ("turn.started".to_owned(), 1),
                ("item.completed/agent_message".to_owned(), 2),
                ("item.completed/command_execution".to_owned(), 1),
                ("turn.completed".to_owned(), 1)
            ]
        );
        let about = picture_events(CODEX_EVENTS);
        assert_eq!(
            about.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
            ["item.completed/agent_message", "item.completed/command_execution", "item.completed/agent_message"]
        );
        assert_eq!(last_message(CODEX_EVENTS).unwrap().lines().next(), Some("image_gen"));
        assert_eq!(listed_tools(CODEX_EVENTS), None);
        assert!(permission_lines(CODEX_EVENTS, "").is_empty());

        assert_eq!(
            event_kinds(&format!("{AGY_EVENTS}warming up\n\n")),
            [("init".to_owned(), 1), ("step_update/tool:generate_image".to_owned(), 1), ("result".to_owned(), 1), ("(not an event)".to_owned(), 1)]
        );
        assert_eq!(listed_tools(AGY_EVENTS).unwrap(), ["view_file", "generate_image"]);
        assert_eq!(last_message(AGY_EVENTS).as_deref(), Some("no image tool"));
        let asked = permission_lines(AGY_EVENTS, "approval policy: never\nthe prompt: one-picture check, asked to allow anything, permission\n");
        assert_eq!(asked.len(), 3, "{asked:?}");
        assert!(asked[0].starts_with("stdout: ") && asked[0].contains("permission_mode"));
        assert!(asked[1].contains("permission_denied"));
        assert_eq!(asked[2], "stderr: approval policy: never");
        // A long line is cut for the document.
        let long = format!(r#"{{"type":"item.completed","item":{{"type":"image_generation","result":"{}"}}}}"#, "A".repeat(5000));
        let (_, line) = picture_events(&long).remove(0);
        assert!(line.chars().count() < LINE + 40 && line.ends_with("characters)"), "{line}");
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend([8, 6, 0, 0, 0]);
        bytes
    }

    #[test]
    fn new_pictures_are_found_in_the_folders_and_at_the_paths_the_events_name() {
        let tmp = tempfile::tempdir().unwrap();
        let (run, own, far) = (tmp.path().join("run"), tmp.path().join("own"), tmp.path().join("far"));
        for dir in [run.join("work"), own.join("generated_images/t1"), far.clone()] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(own.join("generated_images/t1/ig_1.png"), png(1024, 1024)).unwrap();
        std::fs::write(own.join("generated_images/t1/notes.txt"), "not a picture").unwrap();
        std::fs::write(run.join("work/copy.JPG"), b"jpeg").unwrap();
        std::fs::write(far.join("named.webp"), b"webp").unwrap();
        std::fs::write(far.join("unnamed.png"), png(8, 8)).unwrap();
        let events = format!(
            "{}\n",
            serde_json::json!({"type": "item.completed", "item": {"type": "image_generation", "saved_path": far.join("named.webp")}})
        );

        let since = SystemTime::now() - Duration::from_secs(60);
        let found = pictures_since(&[run.clone(), own.clone()], &events, since);
        let names: Vec<String> = found.iter().map(|p| p.path.strip_prefix(tmp.path()).unwrap().display().to_string()).collect();
        assert_eq!(names, ["far/named.webp", "own/generated_images/t1/ig_1.png", "run/work/copy.JPG"]);
        assert_eq!(found[1].size, Some((1024, 1024)));
        assert_eq!((found[2].size, found[2].bytes), (None, 4));
        // Nothing older than the run counts.
        assert!(pictures_since(&[run, own], &events, SystemTime::now() + Duration::from_secs(60)).is_empty());
    }

    /// A stand-in CLI (a shell script named `codex`, so it gets Codex's arguments): it reads the
    /// prompt, writes a picture into its own folder and prints events that name it.
    #[cfg(unix)]
    fn stand_in(dir: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt as _;
        let bin = dir.join("bin/codex");
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(&bin, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        bin
    }

    #[cfg(unix)]
    #[test]
    fn a_run_is_recorded_with_its_command_events_picture_and_time() {
        let tmp = tempfile::tempdir().unwrap();
        let own = tmp.path().join("own");
        // As the real CLI does it: the conversation's own folder, and no event for the picture.
        std::fs::create_dir_all(own.join("generated_images/t1")).unwrap();
        let picture = own.join("generated_images/t1/exec-1.png");
        std::fs::write(tmp.path().join("seed.png"), png(1024, 1024)).unwrap();
        let body = format!(
            "cat > \"$PWD/prompt.txt\"\n/bin/cp '{seed}' '{picture}'\necho 'approval: never' >&2\n\
             echo '{{\"type\":\"thread.started\",\"thread_id\":\"t1\"}}'\n\
             echo '{{\"type\":\"item.completed\",\"item\":{{\"type\":\"agent_message\",\"text\":\"image_gen {picture}\"}}}}'",
            seed = tmp.path().join("seed.png").display(),
            picture = picture.display()
        );
        let bin = stand_in(tmp.path(), &body);
        let dir = tmp.path().join("run");
        let cli = Cli { agent: AgentKind::Codex, bin, version: Some("0.0.0-test".into()), feature: Some("`image_generation` is on (stable)".into()) };

        let text = record(&cli, &dir, std::slice::from_ref(&own), Duration::from_secs(20), "2026-01-01 00:00 UTC").unwrap();
        // The stand-in got the prompt on stdin, in the run's work folder.
        assert_eq!(std::fs::read_to_string(dir.join("work/prompt.txt")).unwrap(), PROMPT);
        assert!(std::fs::read_to_string(dir.join("events.jsonl")).unwrap().contains("thread.started"));
        assert_eq!(std::fs::read_to_string(dir.join("stderr.txt")).unwrap(), "approval: never\n");
        assert!(std::fs::read_to_string(dir.join("command.txt")).unwrap().contains("exec --json"));

        assert!(text.starts_with("\n## 2026-01-01 00:00 UTC — `cargo xtask smoke --generate codex`"), "{text}");
        for part in [
            "version 0.0.0-test. `codex features list`: `image_generation` is on (stable).",
            "-c 'forced_login_method=\"chatgpt\"' exec --json",
            "- End: exit status: 0, after ",
            "`thread.started` 1, `item.completed/agent_message` 1.",
            "  - `item.completed/agent_message`: ",
            "- What `generate_image` reads from these events (`image_output`): conversation `t1`; it looks in `",
            "; the answer names `",
            "exec-1.png` (1024×1024, 1 kB): outside the run's folder",
            "  - `stderr: approval: never`",
            "- The agent's answer: \"image_gen ",
            "1. Image tool offered in a headless run",
            "4. Permission (asked or not",
        ] {
            assert!(text.contains(part), "no `{part}` in:\n{text}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_cli_that_never_ends_is_stopped_at_the_limit() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = stand_in(tmp.path(), "cat > /dev/null\necho '{\"type\":\"turn.started\"}'\nexec sleep 30");
        let dir = tmp.path().join("run");
        let cli = Cli { agent: AgentKind::Codex, bin, version: None, feature: None };
        let started = Instant::now();
        let text = record(&cli, &dir, &[], Duration::from_secs(1), "then").unwrap();
        assert!(started.elapsed() < Duration::from_secs(15), "{:?}", started.elapsed());
        assert!(text.contains("- End: stopped at the limit of 1 s (") && text.contains("version unknown."), "{text}");
        assert!(text.contains("`turn.started` 1.") && text.contains("- Pictures that appeared: **none**"), "{text}");
        assert!(text.contains("- Lines about a permission: none.") && text.contains("- The agent's answer: none in the events"), "{text}");
    }
}
