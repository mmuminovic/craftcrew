//! Batch work on image files without an agent (`images.batch`, the hub's `images_batch`, the
//! recipe step `kind = "images"`): the installed official command line program of PhotoCraft
//! or LightCraft is run over a list of files, and every result is a new file in the task's folder.
//!
//! | `op` | one input is | notes |
//! |---|---|---|
//! | `convert` | `photocraft-cli convert [--format EXT] [--quality N] <IN> <OUT>` | |
//! | `resize` | `photocraft-cli run <IN> --cmd <ID> --params <JSON> --out <OUT>` | `file.automate.fitImage` (Fit Image: inside a frame, proportions kept), or for `fill` `image.crop` with a target size, the area worked out here from the picture's own size |
//! | `develop` | `lightcraft-cli render <IN> -o <OUT> [--preset ID] [--settings FILE] [--size N] [--quality N]` | |
//! | `actions` | once for all: `photocraft-cli batch --actions <FILE> --in <DIR> --out <DIR> --error-log <FILE>` | the inputs are linked (or copied) into a folder of their own first, as the program works on a folder |
//!
//! The rules, the same for every caller:
//!
//! - **Nothing starts before everything is known** ([`plan`]): the parameters are checked, every
//!   input is found and is inside the folders the caller may read, and the program is the one of
//!   the app's installed version. Without the program the error says how to install it.
//! - **Results only under the task's folder**, in `<results>/<out>/`, named `<stem>_<w>x<h>.<ext>`
//!   (the size read from the written file; `<stem>.<ext>` when its header does not say it).
//!   A name that is taken gets `-2`, `-3`, …: no file is ever written over, an input least of all.
//!   The program writes into a working folder beside them; a result gets its name only when it
//!   is whole.
//! - **An input that fails does not stop the others.** Each failure is a row of the result and a
//!   line of `errors.txt` in the results' folder.
//! - A few inputs at a time ([`workers`]); the task's cancellation stops the programs that run
//!   and leaves what was written.
//! - One audit record per batch (`images_batch`), and the task's progress per file.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use craftcrew_core::config::load_config;
use craftcrew_core::hub::Official;
use craftcrew_core::permissions::{record_dangerous_run, resolve_permission};
use craftcrew_core::repo::{NewTask, TaskOutcome, finish_task, insert_task, set_task_state};
use craftcrew_proto::images::{BatchItem, BatchOp, ImagesBatch, ImagesBatchDone, ImagesBatchRequest, MAX_INPUTS, MAX_SIDE, ResizeFit};
use craftcrew_proto::{AgentEvent, PermissionMode, PermissionSource, TaskKind, TaskState};
use serde_json::{Value, json};

use crate::Daemon;

/// How long the program may work on one input.
const FILE_TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// How long `photocraft-cli batch` may work on one input of its folder, on average.
const ACTIONS_FILE_TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// How often the task hears how far a batch is, at most.
const PROGRESS_EVERY: Duration = Duration::from_secs(1);
/// The failed inputs and their reasons, in the results' folder.
const ERROR_LOG: &str = "errors";

/// What PhotoCraft's program is given from a folder (a file named itself is always tried).
const PHOTO_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "jpe", "jfif", "webp", "tif", "tiff", "gif", "bmp", "tga", "psd", "psb", "pcraft", "exr", "dpx", "dds", "avif", "heic",
    "heif",
];
/// What LightCraft's program is given from a folder: pictures and camera raw files.
const DEVELOP_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "jpe", "png", "tif", "tiff", "webp", "avif", "heic", "heif", "jxl", "dng", "arw", "nef", "nrw", "raf", "cr2", "cr3", "crw", "orf",
    "rw2", "pef", "srw", "x3f", "3fr", "erf", "kdc", "dcr", "mos", "mrw", "raw", "rwl", "iiq",
];

/// A batch ready to run: every path found and allowed, the program found. Making one starts
/// nothing and writes nothing.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Plan {
    pub batch: ImagesBatch,
    /// The files, folders expanded, in the order given.
    pub inputs: Vec<PathBuf>,
    /// The file of develop settings or of actions.
    file: Option<PathBuf>,
    cli: PathBuf,
    /// `photocraft-cli 0.23.1`.
    pub program: String,
}

/// The program that does `op`, as `(path, "photocraft-cli 0.23.1")`; without one, how to get it.
pub(crate) fn program(d: &Daemon, op: BatchOp) -> Result<(PathBuf, String), String> {
    let app = op.app();
    let (name, cli) = (app.display_name(), format!("{app}-cli"));
    match crate::official::cli(d, app) {
        Ok((path, version, _)) => Ok((path, format!("{cli} {version}"))),
        Err(Official::NoCli) => {
            Err(format!("`{op}` is done by {cli}, which is not installed. Install it with `craftcrew install-cli {app}`; nothing was run."))
        }
        Err(Official::VersionMismatch { app_version, cli_version }) => Err(format!(
            "`{op}` is done by {cli}, and the installed one is {cli_version} while {name} is {app_version}. Install the matching one with `craftcrew install-cli {app}`; nothing was run."
        )),
        Err(Official::Unavailable(why)) => {
            Err(format!("`{op}` is done by {cli}, which comes with {name}: {why}. Install both with `craftcrew install {app}`; nothing was run."))
        }
        Err(Official::Tools(_)) => Err(format!("{cli} cannot be used")),
    }
}

/// `given` (relative: from `base`) as a real path that exists and is inside `roots`.
fn allowed(given: &str, base: &Path, roots: Option<&[PathBuf]>) -> Result<PathBuf, String> {
    let path = Path::new(given.trim());
    let path = if path.is_absolute() { path.to_owned() } else { base.join(path) };
    let real = path.canonicalize().map_err(|e| format!("{}: {e}", path.display()))?;
    if let Some(roots) = roots
        && !roots.iter().filter_map(|r| r.canonicalize().ok()).any(|r| real.starts_with(r))
    {
        return Err(format!(
            "{} is outside the folders this batch may read (the CraftCrew workspace and the task's material). Nothing was run; copy it into the workspace first.",
            path.display()
        ));
    }
    Ok(real)
}

fn extension(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase()
}

/// The image files of `dir` itself (not of its folders), by name; hidden names and links are
/// left out.
fn folder_files(dir: &Path, op: BatchOp) -> Vec<PathBuf> {
    let known = if op == BatchOp::Develop { DEVELOP_EXTENSIONS } else { PHOTO_EXTENSIONS };
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.') && e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| known.contains(&extension(p).as_str()))
        .collect();
    files.sort();
    files
}

/// The inputs of `batch` as files: each given path found and inside `roots`, a folder replaced
/// by its image files, a file named twice taken once.
fn inputs(batch: &ImagesBatch, base: &Path, roots: Option<&[PathBuf]>) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = Vec::new();
    for given in batch.inputs.iter().filter(|i| !i.trim().is_empty()) {
        let real = allowed(given, base, roots)?;
        let found = if real.is_dir() { folder_files(&real, batch.op) } else { vec![real] };
        for file in found {
            if !files.contains(&file) {
                files.push(file);
            }
        }
        if files.len() > MAX_INPUTS {
            return Err(format!("more than {MAX_INPUTS} files in one batch; run it on a part of them at a time. Nothing was run."));
        }
    }
    if files.is_empty() {
        return Err(format!("no image files in {}: nothing to {}", batch.inputs.join(", "), batch.op));
    }
    Ok(files)
}

/// `batch`, checked and ready ([`Plan`]). A relative path is taken from `base`; `roots` are the
/// folders it may read in (`None`: anywhere, the Dangerous mode).
pub(crate) fn plan(d: &Daemon, batch: &ImagesBatch, base: &Path, roots: Option<&[PathBuf]>) -> Result<Plan, String> {
    batch.check()?;
    let inputs = inputs(batch, base, roots)?;
    let file = match batch.settings.as_deref().or(batch.actions.as_deref()) {
        Some(given) => {
            let file = allowed(given, base, roots)?;
            if !file.is_file() {
                return Err(format!("{} is not a file", file.display()));
            }
            Some(file)
        }
        None => None,
    };
    let (cli, program) = program(d, batch.op)?;
    Ok(Plan { batch: batch.clone(), inputs, file, cli, program })
}

/// The extension a result of `input` gets: the format asked for, else the input's own (`develop`:
/// `jpg`).
fn output_extension(batch: &ImagesBatch, input: &Path) -> String {
    if let Some(format) = batch.extension() {
        return format;
    }
    if batch.op == BatchOp::Develop {
        return "jpg".to_owned();
    }
    match extension(input).as_str() {
        "" => "png".to_owned(),
        "jpeg" | "jpe" | "jfif" => "jpg".to_owned(),
        "tiff" => "tif".to_owned(),
        other => other.to_owned(),
    }
}

/// The engine command that resizes a picture of `source` pixels as `batch` says: `(id, params)`.
/// Only `fill` needs the picture's size (the area to keep is worked out from it).
fn resize_command(batch: &ImagesBatch, source: Option<(u32, u32)>) -> Result<(&'static str, Value), String> {
    let fit = |width: u32, height: u32| ("file.automate.fitImage", json!({"width": width, "height": height, "dontEnlarge": !batch.enlarge}));
    match (batch.long_edge, batch.width, batch.height) {
        (Some(edge), _, _) => Ok(fit(edge, edge)),
        // One side given: the other is free, so the frame is as long as a frame may be there.
        (None, Some(w), None) => Ok(fit(w, MAX_SIDE)),
        (None, None, Some(h)) => Ok(fit(MAX_SIDE, h)),
        (None, Some(w), Some(h)) if batch.fit.unwrap_or_default() == ResizeFit::Fit => Ok(fit(w, h)),
        (None, Some(w), Some(h)) => {
            let (sw, sh) = source.ok_or("its size cannot be read from the file, and `fill` needs it to choose the area to keep")?;
            let (sw, sh, w, h) = (f64::from(sw.max(1)), f64::from(sh.max(1)), f64::from(w), f64::from(h));
            // The largest area of the frame's proportions, from the middle.
            let (cw, ch) = if sw / sh > w / h { ((sh * w / h).round().clamp(1.0, sw), sh) } else { (sw, (sw * h / w).round().clamp(1.0, sh)) };
            // Never enlarged unless asked: a smaller picture gives a smaller frame of the same proportions.
            let shrink = if batch.enlarge { 1.0 } else { (cw / w).min(ch / h).min(1.0) };
            let (tw, th) = ((w * shrink).round().max(1.0), (h * shrink).round().max(1.0));
            Ok((
                "image.crop",
                json!({
                    "x": ((sw - cw) / 2.0).floor() as u32, "y": ((sh - ch) / 2.0).floor() as u32, "width": cw as u32, "height": ch as u32,
                    "targetWidth": tw as u32, "targetHeight": th as u32,
                }),
            ))
        }
        (None, None, None) => Err("no size was given".into()),
    }
}

/// The program's arguments for one input written to `out` (`convert`, `resize`, `develop`).
fn file_args(plan: &Plan, input: &Path, out: &Path) -> Result<Vec<String>, String> {
    let batch = &plan.batch;
    let text = |p: &Path| p.display().to_string();
    let quality = batch.quality.map(|q| ["--quality".to_owned(), q.to_string()]).into_iter().flatten();
    Ok(match batch.op {
        BatchOp::Convert => {
            let format = batch.extension().map(|f| ["--format".to_owned(), f]).into_iter().flatten();
            std::iter::once("convert".to_owned()).chain(format).chain(quality).chain([text(input), text(out)]).collect()
        }
        BatchOp::Resize => {
            let source = craftcrew_core::image_info::read(input).ok().map(|i| (i.width, i.height));
            let (id, params) = resize_command(batch, source)?;
            [
                "run".to_owned(),
                text(input),
                "--cmd".to_owned(),
                id.to_owned(),
                "--params".to_owned(),
                params.to_string(),
                "--out".to_owned(),
                text(out),
            ]
            .into_iter()
            .chain(quality)
            .collect()
        }
        BatchOp::Develop => {
            let preset = batch.preset.as_ref().map(|p| ["--preset".to_owned(), p.clone()]).into_iter().flatten();
            let settings = plan.file.as_ref().map(|f| ["--settings".to_owned(), text(f)]).into_iter().flatten();
            let size = batch.long_edge.map(|n| ["--size".to_owned(), n.to_string()]).into_iter().flatten();
            ["render".to_owned(), text(input), "-o".to_owned(), text(out)]
                .into_iter()
                .chain(preset)
                .chain(settings)
                .chain(size)
                .chain(quality)
                .collect()
        }
        BatchOp::Actions => return Err("an action list is played on a folder, not on one file".into()),
    })
}

/// The last lines a program wrote to stderr, as one line for a table.
fn reason(stderr: &str, fallback: &str) -> String {
    let lines: Vec<&str> = stderr.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let text = lines.iter().rev().take(2).rev().copied().collect::<Vec<_>>().join(" · ");
    let text = text.strip_prefix("error: ").or_else(|| text.strip_prefix("Error: ")).unwrap_or(&text);
    if text.is_empty() { fallback.to_owned() } else { text.chars().take(400).collect() }
}

/// How a program run ended.
enum Ran {
    Ok,
    /// It failed; what it said.
    Failed(String),
    /// The batch was stopped while it ran.
    Stopped,
}

/// `cli args`, waited for at most `limit` and stopped once `stop` is set. `tick` is called
/// several times a second meanwhile.
fn run_program(cli: &Path, args: &[String], limit: Duration, stop: &AtomicBool, tick: &mut dyn FnMut()) -> Ran {
    let spawned = craftcrew_proto::process::command(cli).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => return Ran::Failed(format!("{}: {e}", cli.display())),
    };
    // Read while it runs, so a long message never fills the pipe.
    let reader = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = err.by_ref().take(64 * 1024).read_to_end(&mut bytes);
            // The rest is read and dropped, so the program is never held up by a full pipe.
            let _ = std::io::copy(&mut err, &mut std::io::sink());
            String::from_utf8_lossy(&bytes).into_owned()
        })
    });
    let started = Instant::now();
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if stop.load(Ordering::Relaxed) => break Err(None),
            Ok(None) if started.elapsed() >= limit => break Err(Some(format!("no result within {} s; stopped", limit.as_secs()))),
            Ok(None) => {
                tick();
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(e) => break Err(Some(e.to_string())),
        }
    };
    if ended.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let said = reader.and_then(|r| r.join().ok()).unwrap_or_default();
    match ended {
        Ok(status) if status.success() => Ran::Ok,
        Ok(status) => Ran::Failed(reason(&said, &format!("the program ended with {status}"))),
        Err(Some(why)) => Ran::Failed(why),
        Err(None) => Ran::Stopped,
    }
}

/// `file` moved to a free name in `dir`: `<stem>.<ext>`, or `<stem>-2.<ext>`, `-3`, … when taken.
/// The name is taken first (a new, empty file) and then filled, so two results never get one
/// name and nothing that was there is replaced.
fn place(file: &Path, dir: &Path, stem: &str, ext: &str) -> Result<PathBuf, String> {
    for n in 1..10_000u32 {
        let name = if n == 1 { format!("{stem}.{ext}") } else { format!("{stem}-{n}.{ext}") };
        let to = dir.join(name);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&to) {
            Ok(_) => {
                return std::fs::rename(file, &to).map(|()| to.clone()).map_err(|e| {
                    let _ = std::fs::remove_file(&to);
                    format!("{}: {e}", to.display())
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", to.display())),
        }
    }
    Err(format!("no free name for {stem}.{ext} in {}", dir.display()))
}

/// The written `file` of `input` under its name in `dir`: a row of the result.
fn keep(input: &Path, file: &Path, dir: &Path) -> BatchItem {
    let stem = input.file_stem().and_then(|s| s.to_str()).filter(|s| !s.is_empty()).unwrap_or("image");
    let ext = extension(file);
    let size = craftcrew_core::image_info::read(file).ok().map(|i| (i.width, i.height));
    let name = match size {
        Some((w, h)) => format!("{stem}_{w}x{h}"),
        None => stem.to_owned(),
    };
    let bytes = std::fs::metadata(file).ok().map(|m| m.len());
    match place(file, dir, &name, if ext.is_empty() { "png" } else { &ext }) {
        Ok(out) => BatchItem {
            input: input.display().to_string(),
            output: Some(out.display().to_string()),
            width: size.map(|s| s.0),
            height: size.map(|s| s.1),
            bytes,
            error: None,
        },
        Err(e) => failed(input, e),
    }
}

fn failed(input: &Path, why: String) -> BatchItem {
    BatchItem { input: input.display().to_string(), error: Some(why), ..BatchItem::default() }
}

/// How many inputs are worked on at once: half the processors, four at most (the programs use
/// several threads and a lot of memory for a large picture themselves).
fn workers(inputs: usize) -> usize {
    let cores = std::thread::available_parallelism().map_or(2, std::num::NonZero::get);
    (cores / 2).clamp(1, 4).min(inputs.max(1))
}

/// Tell the task how far the batch is: an event of the task, so its row shows it.
fn progress(d: &Daemon, task_id: &str, op: BatchOp, done: usize, total: usize) {
    let count = |n: usize| u64::try_from(n).ok();
    let event = AgentEvent::Progress { text: format!("images {op}: {done} of {total} files"), done: count(done), total: count(total) };
    crate::app_calls::record_event(d, task_id, event);
}

/// `convert`, `resize` and `develop`: one program run per input, a few at a time.
fn each_file(d: &Daemon, plan: &Plan, task_id: &str, work: &Path, out_dir: &Path) -> (Vec<BatchItem>, bool) {
    let total = plan.inputs.len();
    let (next, stop) = (AtomicUsize::new(0), AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<(usize, BatchItem)>();
    let mut items: Vec<Option<BatchItem>> = vec![None; total];
    let mut cancelled = false;
    std::thread::scope(|scope| {
        for _ in 0..workers(total) {
            let tx = tx.clone();
            let (next, stop) = (&next, &stop);
            scope.spawn(move || {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    let Some(input) = plan.inputs.get(n) else { break };
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let out = work.join(format!("{n:05}.{}", output_extension(&plan.batch, input)));
                    let item = match file_args(plan, input, &out) {
                        Err(e) => failed(input, e),
                        Ok(args) => match run_program(&plan.cli, &args, FILE_TIMEOUT, stop, &mut || {}) {
                            Ran::Ok if out.is_file() => keep(input, &out, out_dir),
                            Ran::Ok => failed(input, "the program wrote no file".into()),
                            Ran::Failed(why) => failed(input, why),
                            Ran::Stopped => break,
                        },
                    };
                    let _ = std::fs::remove_file(&out);
                    if tx.send((n, item)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        let asked = std::cell::Cell::new(0);
        let (mut done, mut told) = (0usize, Instant::now());
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok((n, item)) => {
                    if let Some(slot) = items.get_mut(n) {
                        *slot = Some(item);
                    }
                    done += 1;
                    if done == total || told.elapsed() >= PROGRESS_EVERY {
                        told = Instant::now();
                        progress(d, task_id, plan.batch.op, done, total);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            if !cancelled && crate::official::task_cancelled(d, task_id, &asked) {
                cancelled = true;
                stop.store(true, Ordering::Relaxed);
            }
        }
    });
    let items =
        plan.inputs.iter().zip(items).map(|(input, item)| item.unwrap_or_else(|| failed(input, "not done: the batch was stopped".into()))).collect();
    (items, cancelled)
}

/// `to` as another name of `from` (a hard link), or a copy where that cannot be made.
fn link_or_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::hard_link(from, to).or_else(|_| std::fs::copy(from, to).map(drop))
}

/// What the program's error log says about the input staged as `name`.
fn logged(log: &str, name: &str) -> Option<String> {
    let line = log.lines().find(|l| l.contains(name))?;
    let after = line.split_once(name).map_or(line, |(_, rest)| rest);
    let text = after.trim_start_matches([':', ' ', '\t', '-', '—']).trim();
    Some(if text.is_empty() { line.trim().to_owned() } else { text.to_owned() })
}

/// `actions`: the inputs under numbered names in a folder of their own, the program once over
/// that folder, each result back under its input's name.
fn action_list(d: &Daemon, plan: &Plan, task_id: &str, work: &Path, out_dir: &Path) -> Result<(Vec<BatchItem>, bool), String> {
    let total = plan.inputs.len();
    let (staged_dir, results_dir, log) = (work.join("in"), work.join("out"), work.join("errors.txt"));
    for dir in [&staged_dir, &results_dir] {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    // A number per input: two inputs of one name (from two folders) stay two results.
    let mut staged: Vec<Result<String, String>> = Vec::with_capacity(total);
    for (n, input) in plan.inputs.iter().enumerate() {
        let ext = extension(input);
        let name = if ext.is_empty() { format!("{n:05}") } else { format!("{n:05}.{ext}") };
        staged.push(link_or_copy(input, &staged_dir.join(&name)).map(|()| name).map_err(|e| format!("{}: {e}", input.display())));
    }
    let actions = plan.file.as_deref().ok_or("the action list is missing")?;
    let text = |p: &Path| p.display().to_string();
    let mut args = vec!["batch".to_owned(), "--actions".to_owned(), text(actions)];
    if let Some(action) = &plan.batch.action {
        args.extend(["--action".to_owned(), action.clone()]);
    }
    args.extend(["--in".to_owned(), text(&staged_dir), "--out".to_owned(), text(&results_dir), "--error-log".to_owned(), text(&log)]);
    if let Some(format) = plan.batch.extension() {
        args.extend(["--format".to_owned(), format]);
    }
    if let Some(quality) = plan.batch.quality {
        args.extend(["--quality".to_owned(), quality.to_string()]);
    }
    let (stop, asked) = (AtomicBool::new(false), std::cell::Cell::new(0));
    let (mut told, mut cancelled) = (Instant::now(), false);
    let limit = ACTIONS_FILE_TIMEOUT.saturating_mul(u32::try_from(total).unwrap_or(u32::MAX)).max(FILE_TIMEOUT);
    let ran = run_program(&plan.cli, &args, limit, &stop, &mut || {
        if crate::official::task_cancelled(d, task_id, &asked) {
            cancelled = true;
            stop.store(true, Ordering::Relaxed);
        } else if told.elapsed() >= PROGRESS_EVERY {
            told = Instant::now();
            let done = std::fs::read_dir(&results_dir).map_or(0, |entries| entries.filter_map(Result::ok).count());
            progress(d, task_id, plan.batch.op, done.min(total), total);
        }
    });
    // What the program wrote, by the number it was staged under; its own log for the rest. Some
    // results beside a failed run are the usual case: one input failed, the others are done.
    let written: Vec<PathBuf> = std::fs::read_dir(&results_dir).map(|e| e.filter_map(Result::ok).map(|e| e.path()).collect()).unwrap_or_default();
    let said = std::fs::read_to_string(&log).unwrap_or_default();
    let whole = match &ran {
        Ran::Ok => None,
        Ran::Failed(why) => Some(why.clone()),
        Ran::Stopped => Some("not done: the batch was stopped".to_owned()),
    };
    let items = plan
        .inputs
        .iter()
        .zip(staged)
        .map(|(input, staged)| {
            let name = match staged {
                Ok(name) => name,
                Err(e) => return failed(input, e),
            };
            let number = name.split('.').next().unwrap_or(&name);
            match written.iter().find(|p| p.file_stem().and_then(|s| s.to_str()) == Some(number)) {
                Some(file) => keep(input, file, out_dir),
                None => {
                    failed(input, logged(&said, &name).or_else(|| whole.clone()).unwrap_or_else(|| "the program wrote no file for it".to_owned()))
                }
            }
        })
        .collect();
    progress(d, task_id, plan.batch.op, total, total);
    Ok((items, cancelled))
}

/// The failed rows as a text file in `dir`, under a name that is free.
fn write_error_log(items: &[BatchItem], dir: &Path) -> Option<String> {
    let lines: Vec<String> = items.iter().filter_map(|i| i.error.as_ref().map(|e| format!("{}\t{e}", i.input))).collect();
    if lines.is_empty() {
        return None;
    }
    let draft = dir.join(format!(".{ERROR_LOG}-{}.txt", std::process::id()));
    let placed = std::fs::write(&draft, lines.join("\n") + "\n").map_err(|e| e.to_string()).and_then(|()| place(&draft, dir, ERROR_LOG, "txt"));
    match placed {
        Ok(path) => Some(path.display().to_string()),
        Err(e) => {
            let _ = std::fs::remove_file(&draft);
            log::warn!("the error log of a batch was not written in {}: {e}", dir.display());
            None
        }
    }
}

/// A working folder beside the results, its name not used by another batch.
fn work_dir(out_dir: &Path) -> Result<PathBuf, String> {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    for _ in 0..100 {
        let dir = out_dir.join(format!(".work-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", dir.display())),
        }
    }
    Err(format!("no working folder could be made in {}", out_dir.display()))
}

/// Run `plan` for the task `task_id`, its results in `<results>/<out>/`. An error means nothing
/// was written; a batch whose inputs failed is still a result (its rows say why).
pub(crate) fn run(d: &Daemon, plan: &Plan, task_id: &str, results: &Path) -> Result<ImagesBatchDone, String> {
    let started = Instant::now();
    let batch = &plan.batch;
    let out_dir = results.join(batch.folder());
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let work = work_dir(&out_dir)?;
    log::info!("task {task_id}: images_batch: {} with {} ({} files) into {}", batch.summary(), plan.program, plan.inputs.len(), out_dir.display());
    let ran =
        if batch.op == BatchOp::Actions { action_list(d, plan, task_id, &work, &out_dir) } else { Ok(each_file(d, plan, task_id, &work, &out_dir)) };
    let _ = std::fs::remove_dir_all(&work);
    let (items, cancelled) = ran?;
    let failed = items.iter().filter(|i| i.output.is_none()).count();
    let done = ImagesBatchDone {
        op: batch.op,
        task: Some(task_id.to_owned()),
        out_dir: out_dir.display().to_string(),
        done: items.len() - failed,
        failed,
        error_log: write_error_log(&items, &out_dir),
        items,
        program: plan.program.clone(),
        ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        cancelled,
    };
    let details = json!({
        "op": batch.op, "what": batch.summary(), "program": done.program, "files": done.items.len(), "done": done.done, "failed": done.failed,
        "out_dir": done.out_dir, "error_log": done.error_log, "ms": done.ms, "cancelled": done.cancelled,
    });
    if let Err(e) = d.db.with(|c| craftcrew_core::repo::insert_audit(c, "images_batch", Some(task_id), &details)) {
        log::warn!("task {task_id}: the audit record of images_batch was not written: {e}");
    }
    Ok(done)
}

/// `images.batch`: the user's own batch, as a task of its own. Nothing is made (no task, no
/// folder) while the parameters are wrong or the program is missing; from there on it is decided
/// and run like an agent's `images_batch` of that task ([`craftcrew_core::hub::Hub::images_batch`]).
pub(crate) fn start(d: &Daemon, req: &ImagesBatchRequest) -> Result<ImagesBatchDone, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let permission = resolve_permission(req.permission, None, &[req.batch.op.app()], &config);
    as_task(d, &req.batch, permission, None, &mut |_| {})?.1
}

/// `batch` as a task of its own (`kind = app_command`, the app whose program does it), in the
/// mode `permission`: `(task id, how it ended)`. `made` hears the task's id as soon as it exists.
/// The outer error means no task was made.
pub(crate) fn as_task(
    d: &Daemon,
    batch: &ImagesBatch,
    (permission, source): (PermissionMode, PermissionSource),
    batch_id: Option<String>,
    made: &mut dyn FnMut(&str),
) -> Result<(String, Result<ImagesBatchDone, String>), String> {
    batch.check()?;
    program(d, batch.op)?;
    let app = batch.op.app();
    let new = NewTask {
        batch_id,
        kind: TaskKind::AppCommand,
        mode: None,
        apps: vec![app],
        agent: None,
        permission,
        permission_source: Some(source.as_str().to_owned()),
        prompt: format!("images: {}", batch.summary()),
        workdir: None,
        parent_task_id: None,
    };
    let task =
        d.db.transaction(|tx| {
            let t = insert_task(tx, &new)?;
            set_task_state(tx, &t.id, TaskState::Running)?;
            record_dangerous_run(tx, &t)?;
            Ok(t)
        })
        .map_err(|e| e.to_string())?;
    log::info!("task {}: {}", task.id, task.prompt);
    made(&task.id);
    crate::runner::push_task(d, &task.id);
    let result = for_task(d, &task.id, batch);
    finish(d, &task.id, &result);
    Ok((task.id, result))
}

/// The batch of a recipe's `images` step: `command` is the operation, `params` the rest. A
/// variable left empty is a parameter not given; a number or `true`/`false` written as text
/// (a variable's value) is taken as what it says; `inputs` may be one text of several lines
/// (`{{steps.<id>.files}}`).
pub(crate) fn from_step(command: &str, params: &serde_json::Map<String, Value>) -> Result<ImagesBatch, String> {
    let lines = |text: &str| text.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| json!(l)).collect::<Vec<Value>>();
    let mut map = serde_json::Map::new();
    for (key, value) in params {
        let value = match (key.as_str(), value) {
            (_, Value::String(text)) if text.trim().is_empty() => continue,
            ("inputs", Value::String(text)) => Value::Array(lines(text)),
            ("inputs", Value::Array(list)) => Value::Array(list.iter().flat_map(|v| v.as_str().map_or_else(|| vec![v.clone()], lines)).collect()),
            ("quality" | "long_edge" | "width" | "height", Value::String(text)) => {
                text.trim().parse::<u64>().map_or_else(|_| value.clone(), |n| json!(n))
            }
            ("enlarge", Value::String(text)) => text.trim().parse::<bool>().map_or_else(|_| value.clone(), |b| json!(b)),
            _ => value.clone(),
        };
        map.insert(key.clone(), value);
    }
    map.insert("op".to_owned(), json!(command.trim()));
    let batch: ImagesBatch = serde_json::from_value(Value::Object(map)).map_err(|e| format!("the images step's parameters: {e}"))?;
    batch.check()?;
    Ok(batch)
}

/// `batch` for the task `task_id`, through its hub.
pub(crate) fn for_task(d: &Daemon, task_id: &str, batch: &ImagesBatch) -> Result<ImagesBatchDone, String> {
    let (hub, mut backend) = crate::hub::for_task(d, task_id)?;
    hub.images_batch(&mut backend, batch)
}

/// End the task `task_id` of a batch: done when a file was written (its text is the table),
/// failed otherwise; a task cancelled meanwhile stays cancelled.
pub(crate) fn finish(d: &Daemon, task_id: &str, result: &Result<ImagesBatchDone, String>) {
    let (state, final_text, error) = match result {
        Ok(done) if done.cancelled => (TaskState::Cancelled, Some(format!("{}\n{}", done.headline(), done.table())), None),
        Ok(done) if done.done > 0 => (TaskState::Done, Some(format!("{}\n{}", done.headline(), done.table())), None),
        Ok(done) => (TaskState::Failed, None, Some(format!("no file was written\n{}", done.table()))),
        Err(e) => (TaskState::Failed, None, Some(e.clone())),
    };
    let event = match (&final_text, &error) {
        (_, Some(message)) => AgentEvent::Error { message: message.clone() },
        (text, None) => AgentEvent::Done { ok: true, final_text: text.clone() },
    };
    crate::app_calls::record_event(d, task_id, event);
    let outcome = TaskOutcome { state, final_text, error, usage: None };
    if let Err(e) = d.db.with(|c| finish_task(c, task_id, &outcome)) {
        log::warn!("task {task_id}: {e}");
    }
    crate::runner::push_task(d, task_id);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resize(set: impl FnOnce(&mut ImagesBatch)) -> ImagesBatch {
        let mut batch = ImagesBatch::new(BatchOp::Resize, vec!["a.png".into()]);
        set(&mut batch);
        batch
    }

    #[test]
    fn a_resize_is_fit_image_and_never_enlarges_unless_asked() {
        let fit = |w: u32, h: u32, keep_small: bool| ("file.automate.fitImage", json!({"width": w, "height": h, "dontEnlarge": keep_small}));
        assert_eq!(resize_command(&resize(|b| b.long_edge = Some(1600)), None), Ok(fit(1600, 1600, true)));
        assert_eq!(resize_command(&resize(|b| (b.long_edge, b.enlarge) = (Some(1600), true)), None), Ok(fit(1600, 1600, false)));
        // One side: the other is free.
        assert_eq!(resize_command(&resize(|b| b.width = Some(1080)), None), Ok(fit(1080, MAX_SIDE, true)));
        assert_eq!(resize_command(&resize(|b| b.height = Some(720)), None), Ok(fit(MAX_SIDE, 720, true)));
        assert_eq!(resize_command(&resize(|b| (b.width, b.height) = (Some(1080), Some(1350))), Some((10, 10))), Ok(fit(1080, 1350, true)));
    }

    #[test]
    fn fill_keeps_the_middle_in_the_frame_s_proportions() {
        let fill =
            |w: u32, h: u32, enlarge: bool| resize(|b| (b.width, b.height, b.fit, b.enlarge) = (Some(w), Some(h), Some(ResizeFit::Fill), enlarge));
        // A wide picture into a square: the sides are cut.
        assert_eq!(
            resize_command(&fill(1000, 1000, false), Some((4000, 2000))),
            Ok(("image.crop", json!({"x": 1000, "y": 0, "width": 2000, "height": 2000, "targetWidth": 1000, "targetHeight": 1000})))
        );
        // A tall one into a wide frame: top and bottom are cut.
        assert_eq!(
            resize_command(&fill(1600, 900, false), Some((3000, 4000))),
            Ok(("image.crop", json!({"x": 0, "y": 1156, "width": 3000, "height": 1688, "targetWidth": 1600, "targetHeight": 900})))
        );
        // Smaller than the frame: the proportions are kept, the pixels are not made up…
        assert_eq!(
            resize_command(&fill(1000, 500, false), Some((400, 400))),
            Ok(("image.crop", json!({"x": 0, "y": 100, "width": 400, "height": 200, "targetWidth": 400, "targetHeight": 200})))
        );
        // …unless asked.
        assert_eq!(
            resize_command(&fill(1000, 500, true), Some((400, 400))),
            Ok(("image.crop", json!({"x": 0, "y": 100, "width": 400, "height": 200, "targetWidth": 1000, "targetHeight": 500})))
        );
        assert!(resize_command(&fill(1000, 500, false), None).unwrap_err().contains("`fill` needs it"));
    }

    #[test]
    fn a_result_keeps_its_input_s_format_unless_another_is_asked() {
        let mut batch = ImagesBatch::new(BatchOp::Resize, vec![]);
        let ext = |b: &ImagesBatch, name: &str| output_extension(b, Path::new(name));
        assert_eq!(
            (ext(&batch, "a.PNG"), ext(&batch, "b.jpeg"), ext(&batch, "c.TIFF"), ext(&batch, "d")),
            ("png".into(), "jpg".into(), "tif".into(), "png".into())
        );
        batch.format = Some("WebP".into());
        assert_eq!(ext(&batch, "a.png"), "webp");
        assert_eq!(ext(&ImagesBatch::new(BatchOp::Develop, vec![]), "shot.arw"), "jpg");
    }

    #[test]
    fn a_taken_name_gets_a_number_and_nothing_is_replaced() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        std::fs::write(dir.join("a_4x3.png"), "the user's").unwrap();
        for expected in ["a_4x3-2.png", "a_4x3-3.png"] {
            let draft = dir.join("draft.png");
            std::fs::write(&draft, "new").unwrap();
            assert_eq!(place(&draft, dir, "a_4x3", "png"), Ok(dir.join(expected)));
            assert!(!draft.exists(), "the draft is the result now");
        }
        assert_eq!(std::fs::read_to_string(dir.join("a_4x3.png")).unwrap(), "the user's");
        assert_eq!(std::fs::read_to_string(dir.join("a_4x3-2.png")).unwrap(), "new");
    }

    #[test]
    fn inputs_are_files_and_the_pictures_of_a_folder_inside_the_roots() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let (inside, outside) = (root.join("ws"), root.join("elsewhere"));
        std::fs::create_dir_all(inside.join("shoot/more")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        for name in ["shoot/b.jpg", "shoot/a.png", "shoot/notes.txt", "shoot/.hidden.png", "shoot/more/deep.png", "shoot/raw.arw"] {
            std::fs::write(inside.join(name), "x").unwrap();
        }
        std::fs::write(outside.join("secret.png"), "x").unwrap();
        let roots = [inside.clone()];
        let of = |op: BatchOp, given: &[&str]| inputs(&ImagesBatch::new(op, given.iter().map(|g| (*g).to_owned()).collect()), &inside, Some(&roots));
        // A folder: its pictures by name, not its folders, hidden files or other files.
        assert_eq!(of(BatchOp::Convert, &["shoot"]), Ok(vec![inside.join("shoot/a.png"), inside.join("shoot/b.jpg")]));
        // LightCraft also takes camera raw files.
        assert_eq!(of(BatchOp::Develop, &["shoot"]).unwrap().len(), 3);
        // A file named itself is taken whatever its name, and once.
        assert_eq!(of(BatchOp::Convert, &["shoot/notes.txt", "shoot", "shoot/a.png"]).unwrap().len(), 3);
        // Outside the roots, by its path or through `..` or a link: refused, and nothing is listed.
        let secret = outside.join("secret.png").display().to_string();
        assert!(of(BatchOp::Convert, &["shoot", &secret]).unwrap_err().contains("is outside the folders"));
        assert!(of(BatchOp::Convert, &["../elsewhere/secret.png"]).unwrap_err().contains("is outside the folders"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, inside.join("link")).unwrap();
            assert!(of(BatchOp::Convert, &["link/secret.png"]).unwrap_err().contains("is outside the folders"));
        }
        assert!(of(BatchOp::Convert, &["shoot/missing.png"]).is_err());
        assert!(of(BatchOp::Convert, &["shoot/more/.."]).is_ok());
        std::fs::create_dir_all(inside.join("empty")).unwrap();
        assert!(of(BatchOp::Convert, &["empty"]).unwrap_err().contains("no image files"));
        // Without roots (the Dangerous mode) a file elsewhere is read.
        assert_eq!(inputs(&ImagesBatch::new(BatchOp::Convert, vec![secret]), &inside, None).unwrap().len(), 1);
    }

    #[test]
    fn a_recipe_step_s_parameters_are_the_batch() {
        let step = |command: &str, params: Value| from_step(command, params.as_object().unwrap());
        // Variables arrive as text; one left empty is a parameter not given.
        let batch = step("resize", json!({"inputs": ["/w/shoot"], "long_edge": "1600", "format": "", "quality": " ", "enlarge": "true"})).unwrap();
        assert_eq!((batch.op, batch.long_edge, batch.format, batch.quality, batch.enlarge), (BatchOp::Resize, Some(1600), None, None, true));
        // The files of an earlier step: one text, a file per line.
        let batch = step("convert", json!({"inputs": "/w/a.png\n/w/b.png\n", "format": "webp", "quality": 82})).unwrap();
        assert_eq!((batch.inputs, batch.quality), (vec!["/w/a.png".to_owned(), "/w/b.png".to_owned()], Some(82)));
        let batch = step("convert", json!({"inputs": ["/w/a.png\n/w/b.png", "/w/c"], "format": "jpg"})).unwrap();
        assert_eq!(batch.inputs.len(), 3);
        // What is wrong says so, and nothing is guessed.
        assert!(step("convert", json!({"inputs": ["/w"]})).unwrap_err().contains("needs `format`"));
        assert!(step("resize", json!({"inputs": ["/w"], "long_edge": "wide"})).unwrap_err().contains("the images step's parameters"));
        assert!(step("resize", json!({"inputs": ["/w"], "long_edge": 5, "radius": 2})).unwrap_err().contains("unknown field `radius`"));
        assert!(step("sharpen", json!({"inputs": ["/w"]})).unwrap_err().contains("unknown variant `sharpen`"));
        assert!(step("convert", json!({"inputs": "", "format": "jpg"})).unwrap_err().contains("missing field `inputs`"));
    }

    #[test]
    fn the_program_s_own_words_are_the_reason() {
        assert_eq!(reason("warning: slow\nerror: a.png: not an image\n", "x"), "warning: slow · error: a.png: not an image");
        assert_eq!(reason("error: unknown preset: missing\n", "x"), "unknown preset: missing");
        assert_eq!(reason("\n \n", "the program ended with exit status: 1"), "the program ended with exit status: 1");
        assert_eq!(logged("/w/in/00001.png: not an image\n/w/in/00002.png — too large\n", "00002.png").as_deref(), Some("too large"));
        assert_eq!(logged("00001.png\n", "00001.png").as_deref(), Some("00001.png"));
        assert_eq!(logged("nothing", "00001.png"), None);
    }
}
