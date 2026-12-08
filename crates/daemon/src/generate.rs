//! The hub's `generate_image` for a task: one picture from a prompt, made by an agent CLI's own
//! image tool on that agent's subscription (docs/ARCHITECTURE.md › AI generation). CraftCrew
//! calls no image service and holds no key for one.
//!
//! The generator is Codex (`image_gen` on the ChatGPT plan; one real run is recorded in
//! docs/SMOKE.md, 2026-12-08). `agy` has a tool too, but no run of it has been made (it needs the
//! user's sign-in in a browser), so it is not used. For one picture:
//!
//! 1. Codex must be installed, signed in through the subscription and of a version that lists the
//!    `image_generation` feature ([`generator`]); else the error says which of these is missing.
//! 2. One short run of it is started ([`craftcrew_agents::codex::image_command`]): a task's own
//!    command with the image tool on, without the hub, in an empty scratch folder, the user's own
//!    skills, plugins and MCP servers off and Codex's own skills on (its `imagegen` skill is how
//!    it reaches the tool), the cleaned environment of every agent. One run at a time, however
//!    many tasks ask. It ends at [`TIMEOUT`], and at once when the task that asked for it ended.
//! 3. No event of the run carries the picture: Codex saves it in its own
//!    `$CODEX_HOME/generated_images/<thread_id>/` ([`craftcrew_agents::codex::image_output`]).
//!    The picture is the file that appeared there during the run ([`find_picture`]); it must be
//!    a PNG, JPEG or WebP by its own bytes.
//! 4. The picture is **copied** into `assets/generated/<name>.<ext>` (never over a file; nothing
//!    of Codex's is moved or deleted), `GENERATED.md` there gets its entry, and the audit a row.
//!    Its size is whatever the generator chose (1254 × 1254 for a square in the real run): the
//!    answer has the real one, and fitting it is the agent's work in the app.
//!
//! A plan limit in the run's output is told as such ([`craftcrew_agents::detect_limit`]); it is
//! not recorded as the agent's limit, since the allowance for pictures is not the one for tasks.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use craftcrew_agents::capabilities as caps;
use craftcrew_agents::codex::{ImageOutput, ImageRun, image_command, image_output};
use craftcrew_agents::spawn::{AgentStdin, Finished, SpawnOptions, path_with_bin_dir, run_to_end};
use craftcrew_core::config::Config;
use craftcrew_core::db::now_ms;
use craftcrew_core::generate::{
    ACTION, GenerateArgs, Generated, ImageBudget, MAX_PICTURE_BYTES, append_log, cannot, extension, generator_prompt, log_entry,
};
use craftcrew_core::paths::Dir;
use craftcrew_core::repo::{Task, count_message_audit, get_session, get_task, insert_audit};
use craftcrew_core::time::utc_minute;
use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::{AgentLogin, AgentStatus};
use serde_json::json;

use crate::Daemon;

/// How long the generator gets for one picture.
pub const TIMEOUT: Duration = Duration::from_secs(300);
/// The time limit in milliseconds, instead of [`TIMEOUT`] (tests).
pub const TIMEOUT_VAR: &str = "CRAFTCREW_GENERATE_TIMEOUT_MS";
/// A scratch folder older than this was left by a run that crashed.
const STALE: Duration = Duration::from_secs(60 * 60);
/// How deep the generator's own folder is searched for a new picture.
const DEPTH: usize = 4;

/// What to do instead, at the end of every "no picture" answer.
const INSTEAD: &str = "No picture was made. Make it another way (render_html for a picture from code, fetch_file for a stock photo, the apps' \
                       own tools), or write the prompt for the user in handoff.md and tell them.";

/// One generation at a time: two runs would not know whose new file is whose, and the plan's
/// allowance is spent no faster than one picture after another.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// What `task` may still make: its session's choice (Options › Images), else the settings'
/// (`[images]`), and how many pictures its message has made.
pub(crate) fn budget(d: &Daemon, task: &Task, config: &Config) -> ImageBudget {
    let session =
        task.crew_session.as_deref().and_then(|id| d.db.with(|c| get_session(c, id)).ok().flatten()).map(|s| s.settings).unwrap_or_default();
    let made = d.db.with(|c| count_message_audit(c, ACTION, &task.id, task.batch_id.as_deref())).unwrap_or_else(|e| {
        log::warn!("task {}: cannot count its message's pictures: {e}", task.id);
        0
    });
    ImageBudget {
        allowed: session.generate_images.unwrap_or(config.images.generate),
        made,
        max: session.images_per_message.unwrap_or(config.images.max_per_message),
    }
}

/// The CLI that makes the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Generator {
    pub agent: AgentKind,
    pub bin: PathBuf,
    pub version: Option<String>,
}

fn no_generator(why: &str) -> String {
    format!(
        "No picture generator is available on this computer: {why} (CraftCrew makes pictures only with Codex's own image tool, on the ChatGPT \
         plan; `craftcrew agents capabilities` shows what is there.) {INSTEAD}"
    )
}

/// The generator from how Codex is installed and signed in (`status`) and what it says of its
/// image feature (`capability`, judged from `codex features list`), or why there is none.
pub(crate) fn generator_of(status: &AgentStatus, capability: &craftcrew_proto::capabilities::AgentCapabilities) -> Result<Generator, String> {
    let Some(bin) = status.path.as_deref() else { return Err(no_generator(caps::CODEX_NOT_INSTALLED)) };
    if status.login != AgentLogin::Subscription {
        let why = status.problem.clone().unwrap_or_else(|| "Codex is not signed in with a ChatGPT account.".to_owned());
        return Err(no_generator(&why));
    }
    // A Codex that lists no such feature cannot be asked for a picture; one that could not be
    // read is tried, and the run itself says what is wrong.
    if capability.reason.as_deref() == Some(caps::CODEX_NO_IMAGE_FEATURE) {
        return Err(no_generator(caps::CODEX_NO_IMAGE_FEATURE));
    }
    Ok(Generator { agent: AgentKind::Codex, bin: PathBuf::from(bin), version: status.version.clone() })
}

fn generator(d: &Daemon) -> Result<Generator, String> {
    let status = craftcrew_agents::auth::check(AgentKind::Codex);
    generator_of(&status, &crate::agent_models::capabilities_of(d, &status, false))
}

/// How long an answer of [`maker`] is kept: it is asked for every list of templates and every
/// message sent with one, and each asking starts the CLI.
const MAKER_KEPT: Duration = Duration::from_secs(30);

/// Who makes pictures for this daemon now, when generating is on in the settings: for what
/// people and agents are *told* (the note of a template, the picker). `generate_image` itself
/// asks anew each time ([`generator`]).
pub(crate) fn maker(d: &Daemon) -> Option<AgentKind> {
    // The settings are read each time: turning generating off shows at once.
    if !craftcrew_core::config::load_config(&d.paths).map_or(true, |c| c.images.generate) {
        return None;
    }
    static KEPT: Mutex<Option<(PathBuf, Instant, Option<AgentKind>)>> = Mutex::new(None);
    let home = d.paths.dir(Dir::Cache);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((of, at, answer)) = kept.as_ref()
        && *of == home
        && at.elapsed() < MAKER_KEPT
    {
        return *answer;
    }
    let answer = generator(d).ok().map(|g| g.agent);
    *kept = Some((home, Instant::now(), answer));
    answer
}

/// What `task`'s agent is told CraftCrew makes for it ([`craftcrew_core::templates::Making`]):
/// pictures when there is a generator, its session has not turned them off, it may write, and it
/// has an app (only then does it have the hub's tools).
pub(crate) fn making(d: &Daemon, task: &Task) -> craftcrew_core::templates::Making {
    use craftcrew_core::templates::{Making, Pictures};
    if task.apps.is_empty() || task.permission == craftcrew_proto::PermissionMode::Read {
        return Making::default();
    }
    let Ok(config) = craftcrew_core::config::load_config(&d.paths) else { return Making::default() };
    let budget = budget(d, task, &config);
    if !budget.allowed {
        return Making::default();
    }
    Making { pictures: maker(d).map(|by| Pictures { by, per_message: budget.max }) }
}

/// [`TIMEOUT`], or [`TIMEOUT_VAR`]'s.
fn time_limit() -> Duration {
    std::env::var(TIMEOUT_VAR).ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|ms| *ms > 0).map_or(TIMEOUT, Duration::from_millis)
}

/// Remove scratch folders a crashed run left behind.
fn sweep(scratch_root: &Path) {
    let Ok(entries) = std::fs::read_dir(scratch_root) else { return };
    for entry in entries.flatten() {
        let old =
            entry.metadata().and_then(|m| m.modified()).ok().and_then(|at| SystemTime::now().duration_since(at).ok()).is_some_and(|age| age > STALE);
        if old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// The user's home folder and the generator's `CODEX_HOME` (the variable, else `~/.codex`).
fn homes() -> Option<(PathBuf, PathBuf)> {
    let home = std::env::home_dir()?;
    let codex_home = craftcrew_agents::codex::codex_home(&home, std::env::var_os("CODEX_HOME").as_deref());
    Some((home, codex_home))
}

/// When `path`, a file with something in it, was last written.
fn written(path: &Path) -> Option<SystemTime> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    (meta.is_file() && meta.len() > 0).then(|| meta.modified().ok()).flatten()
}

fn files(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            if depth > 0 {
                files(&path, depth - 1, found);
            }
        } else if kind.is_file() {
            found.push(path);
        }
    }
}

/// Every file in `folders` (to [`DEPTH`]) now: what was there before a run is not its picture.
pub(crate) fn snapshot(folders: &[PathBuf]) -> HashSet<PathBuf> {
    let mut found = Vec::new();
    for dir in folders {
        files(dir, DEPTH, &mut found);
    }
    found.into_iter().collect()
}

/// The file the run made: of the files that were not there `before` the run, in the folder of
/// the run's own conversation (`output.folders`) or in its `scratch` folder, the one the agent's
/// answer names, else the newest. Whether it is a picture is the caller's check.
///
/// A file is never taken on the answer's word alone: a path outside those folders is not looked
/// at, whatever the agent says. With a `thread_id` in the output the folder is this run's alone;
/// without one (no real run has printed none) it is all of Codex's `generated_images`, and then
/// a picture that another Codex conversation of the user's saved there in the same minute could
/// be taken for this run's.
pub(crate) fn find_picture(output: &ImageOutput, before: &HashSet<PathBuf>, scratch: &Path, since: SystemTime) -> Option<PathBuf> {
    let mut found = Vec::new();
    for dir in output.folders.iter().map(PathBuf::as_path).chain([scratch]) {
        files(dir, DEPTH, &mut found);
    }
    let new: Vec<(SystemTime, PathBuf)> =
        found.into_iter().filter(|p| !before.contains(p)).filter_map(|p| written(&p).filter(|at| *at >= since).map(|at| (at, p))).collect();
    if let Some(named) = output.named.iter().find(|named| new.iter().any(|(_, p)| p == *named)) {
        return Some(named.clone());
    }
    new.into_iter().max_by_key(|(at, _)| *at).map(|(_, path)| path)
}

/// `<dir>/<name>.<ext>`, or `<name>-2`, `-3`, … when taken; the file is made (empty) so that two
/// calls never get the same one.
fn free_path(dir: &Path, name: &str, ext: &str) -> Result<PathBuf, String> {
    for n in 1..10_000u32 {
        let file = if n == 1 { format!("{name}.{ext}") } else { format!("{name}-{n}.{ext}") };
        let path = dir.join(file);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Err(format!("no free name for {name}.{ext} in {}", dir.display()))
}

/// The last lines of what the run printed that say something, for an error.
fn tail(run: &Finished, output: &ImageOutput) -> String {
    let said =
        output.error.clone().or_else(|| output.answer.clone()).or_else(|| run.stderr.lines().rev().find(|l| !l.trim().is_empty()).map(str::to_owned));
    said.map_or_else(|| run.status.clone(), |text| text.trim().chars().take(400).collect())
}

/// Why a run that left no usable picture did not, for the agent.
fn why_not(generator: &Generator, run: &Finished, output: &ImageOutput, limit: Duration) -> String {
    let name = craftcrew_core::generate::generator_name(generator.agent);
    if run.stopped {
        return "The task ended while the picture was being made: the generator was stopped and no picture was saved.".to_owned();
    }
    if let Some(hit) = craftcrew_agents::detect_limit(generator.agent, &format!("{}\n{}", run.stdout, run.stderr)) {
        let when = hit.resets_at_ms.map_or_else(|| "later".to_owned(), |at| format!("after {}", utc_minute(at)));
        return format!(
            "{name}'s plan limit is reached, so it makes no picture now (it resets {when}). {INSTEAD} Do not call generate_image again in this \
             message. ({})",
            hit.raw.trim()
        );
    }
    if run.timed_out {
        return format!("{name} did not finish the picture in {} s and was stopped. {INSTEAD}", limit.as_secs());
    }
    if let Some(why) = output.answer.as_deref().and_then(cannot) {
        return format!("{name} could not make the picture: {why}. {INSTEAD}");
    }
    if !run.success {
        return format!("{name} failed before it made a picture ({}): {}. {INSTEAD}", run.status, tail(run, output));
    }
    format!("{name} finished without leaving a picture (it said: {}). {INSTEAD}", tail(run, output))
}

/// One run of the generator for `req`, the picture copied into `out_dir`. `stop` ends it early.
pub(crate) fn generate(
    generator: &Generator,
    req: &GenerateArgs,
    out_dir: &Path,
    scratch: &Path,
    limit: Duration,
    secrets: &(Vec<PathBuf>, Vec<PathBuf>),
    stop: &dyn Fn() -> bool,
) -> Result<Generated, String> {
    std::fs::create_dir_all(scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    // Without a home folder there is nowhere Codex could be signed in; the run says so itself.
    let (home, codex_home) = homes().map_or_else(|| (None, scratch.to_owned()), |(home, codex_home)| (Some(home), codex_home));
    // The user's own skills and servers stay out, as in a task; Codex's own skills stay.
    let user = home.as_deref().map(|home| craftcrew_agents::codex::user_extras(home, &codex_home)).unwrap_or_default();
    let spec = image_command(&ImageRun {
        cwd: scratch.to_owned(),
        prompt: generator_prompt(req),
        references: req.references.clone(),
        bin: Some(generator.bin.clone()),
        user_skills: user.skills,
        user_mcp_servers: user.mcp_servers,
        // CraftCrew's tokens and settings are out of its reach, as for a task's own agent.
        secret_dirs: secrets.0.clone(),
        secret_files: secrets.1.clone(),
    });
    // What is in Codex's folder of generated pictures already is not this run's picture; its
    // file must also be written after the run started (two seconds of slack for a coarse clock).
    let before = snapshot(&image_output("", &codex_home, home.as_deref()).folders);
    let since = SystemTime::now().checked_sub(Duration::from_secs(2)).unwrap_or(SystemTime::UNIX_EPOCH);
    let options = SpawnOptions {
        cwd: Some(scratch.to_owned()),
        stdin: spec.stdin.as_ref().map_or(AgentStdin::Null, |s| AgentStdin::Bytes(s.clone().into_bytes())),
        extra_env: path_with_bin_dir(&generator.bin).into_iter().collect(),
    };
    let run = run_to_end(&generator.bin, &spec.args, options, limit, stop)
        .map_err(|e| format!("The picture generator could not be started: {e}. {INSTEAD}"))?;
    let output = image_output(&run.stdout, &codex_home, home.as_deref());
    log::info!(
        "generate: {} ended ({}) after {} s, conversation {}",
        generator.bin.display(),
        run.status,
        run.took.as_secs(),
        output.thread.as_deref().unwrap_or("unknown")
    );
    // A run that was stopped, failed or said it cannot left nothing to trust, whatever is on the
    // disk.
    let refused = output.answer.as_deref().and_then(cannot).is_some();
    let picture = if run.stopped || run.timed_out || !run.success || refused { None } else { find_picture(&output, &before, scratch, since) };
    let Some(picture) = picture else { return Err(why_not(generator, &run, &output, limit)) };

    // A picture by its own bytes, whatever the file is called.
    let name = craftcrew_core::generate::generator_name(generator.agent);
    let info = craftcrew_core::image_info::read(&picture)
        .map_err(|e| format!("{name} left a file that is not a picture ({}: {e}). Nothing was saved. {INSTEAD}", picture.display()))?;
    let Some(ext) = extension(info.format) else {
        return Err(format!("{name} left a {} file ({}), not a PNG, JPEG or WebP. Nothing was saved. {INSTEAD}", info.format, picture.display()));
    };
    if info.bytes > MAX_PICTURE_BYTES {
        return Err(format!(
            "{name} left a file of {} MB ({}); at most {} MB is taken. Nothing was saved.",
            info.bytes / 1_048_576,
            picture.display(),
            MAX_PICTURE_BYTES / 1_048_576
        ));
    }
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let path = free_path(out_dir, &req.name, ext)?;
    if let Err(e) = std::fs::copy(&picture, &path) {
        let _ = std::fs::remove_file(&path);
        return Err(format!("The picture was made ({}), but could not be copied to {}: {e}", picture.display(), path.display()));
    }
    Ok(Generated {
        path,
        width: info.width,
        height: info.height,
        bytes: info.bytes,
        format: info.format.to_owned(),
        generator: generator.agent,
        generator_version: generator.version.clone(),
        seconds: u32::try_from(run.took.as_secs()).unwrap_or(u32::MAX),
    })
}

/// `generate_image` for `task`: the generator's run, the log and the audit.
pub(crate) fn for_task(d: &Daemon, task: &Task, req: &GenerateArgs, out_dir: &Path) -> Result<Generated, String> {
    let generator = generator(d)?;
    let scratch_root = d.paths.dir(Dir::Cache).join("generate");
    sweep(&scratch_root);
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let scratch = scratch_root.join(format!("{}-{}-{}", std::process::id(), now_ms(), COUNT.fetch_add(1, Ordering::Relaxed)));
    // The task that asked may end (cancelled, failed) while the picture is made.
    let ended = || d.db.with(|c| get_task(c, &task.id)).ok().flatten().is_none_or(|t| t.state.is_terminal());
    let made = {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        if ended() {
            return Err("The task ended before the picture was started: nothing was made.".to_owned());
        }
        generate(&generator, req, out_dir, &scratch, time_limit(), &crate::runner::secrets(d), &ended)
    };
    let _ = std::fs::remove_dir_all(&scratch);
    let made = made?;
    if let Err(e) = append_log(out_dir, &log_entry(&made, req, &utc_minute(now_ms()))) {
        log::warn!("task {}: cannot write the log of generated pictures in {}: {e}", task.id, out_dir.display());
    }
    d.db.with(|c| {
        insert_audit(
            c,
            ACTION,
            Some(&task.id),
            &json!({
                "task": task.id, "generator": made.generator, "generator_version": made.generator_version, "file": made.path,
                "width": made.width, "height": made.height, "bytes": made.bytes, "seconds": made.seconds,
                "prompt": req.prompt, "references": req.references, "size": req.shape.as_str(),
            }),
        )
    })
    .map_err(|e| e.to_string())?;
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;
    use craftcrew_core::generate::Shape;
    use craftcrew_proto::capabilities::{AgentCapabilities, Capability, CapabilitySource};

    fn status(path: Option<&str>, login: AgentLogin) -> AgentStatus {
        AgentStatus {
            agent: AgentKind::Codex,
            path: path.map(str::to_owned),
            version: Some("0.171.0".into()),
            login,
            auth_method: None,
            subscription_type: None,
            problem: (login != AgentLogin::Subscription).then(|| caps_problem().to_owned()),
        }
    }

    fn caps_problem() -> &'static str {
        "Codex uses an API key. Run `codex logout`, then `codex login`, and choose ChatGPT."
    }

    fn capability(image: Capability, reason: Option<&str>) -> AgentCapabilities {
        AgentCapabilities {
            agent: AgentKind::Codex,
            image,
            video: Capability::No,
            how: None,
            reason: reason.map(str::to_owned),
            checked: CapabilitySource::Cli,
            cli_version: None,
        }
    }

    #[test]
    fn the_generator_is_codex_installed_signed_in_and_new_enough() {
        let yes = capability(Capability::Yes, None);
        let g = generator_of(&status(Some("/bin/codex"), AgentLogin::Subscription), &yes).unwrap();
        assert_eq!(g, Generator { agent: AgentKind::Codex, bin: "/bin/codex".into(), version: Some("0.171.0".into()) });
        // A feature list that could not be read is no reason not to try.
        assert!(
            generator_of(&status(Some("/bin/codex"), AgentLogin::Subscription), &capability(Capability::Unknown, Some("printed nothing"))).is_ok()
        );

        // Each way of having none says what is missing, and what to do instead.
        for (status, capability, why) in [
            (status(None, AgentLogin::Unknown), yes.clone(), "Codex is not installed"),
            (status(Some("/bin/codex"), AgentLogin::ApiKey), yes.clone(), "Codex uses an API key"),
            (status(Some("/bin/codex"), AgentLogin::NotLoggedIn), yes.clone(), "codex login"),
            (status(Some("/bin/codex"), AgentLogin::Subscription), capability_missing(), "lists no image_generation feature"),
        ] {
            let e = generator_of(&status, &capability).unwrap_err();
            assert!(e.starts_with("No picture generator is available on this computer: ") && e.contains(why), "{e}");
            assert!(e.contains("render_html") && e.contains("handoff.md"), "{e}");
        }
    }

    fn capability_missing() -> AgentCapabilities {
        capability(Capability::No, Some(caps::CODEX_NO_IMAGE_FEATURE))
    }

    #[test]
    fn the_picture_is_a_new_file_of_the_runs_own_conversation() {
        let tmp = tempfile::tempdir().unwrap();
        let (own, scratch) = (tmp.path().join("codex/generated_images"), tmp.path().join("scratch"));
        std::fs::create_dir_all(own.join("t0")).unwrap();
        std::fs::create_dir_all(&scratch).unwrap();
        // A picture of an earlier conversation, there before the run.
        std::fs::write(own.join("t0/old.png"), b"old").unwrap();
        let before = snapshot(std::slice::from_ref(&own));
        assert_eq!(before, HashSet::from([own.join("t0/old.png")]));
        let since = SystemTime::now() - Duration::from_secs(5);
        // What the run printed: its conversation is `t1`.
        let output = |named: &[&Path]| ImageOutput {
            thread: Some("t1".into()),
            named: named.iter().map(|p| p.to_path_buf()).collect(),
            folders: vec![own.join("t1")],
            ..ImageOutput::default()
        };

        // Nothing new yet: what was there before is never the picture, named or not.
        assert_eq!(find_picture(&output(&[]), &before, &scratch, since), None);
        assert_eq!(find_picture(&output(&[&own.join("t0/old.png")]), &before, &scratch, since), None);
        // The file that appeared in the conversation's folder, whatever the answer says.
        std::fs::create_dir_all(own.join("t1")).unwrap();
        std::fs::write(own.join("t1/exec-1.png"), b"one").unwrap();
        assert_eq!(find_picture(&output(&[]), &before, &scratch, since), Some(own.join("t1/exec-1.png")));
        assert_eq!(find_picture(&output(&[&tmp.path().join("nowhere.png")]), &before, &scratch, since), Some(own.join("t1/exec-1.png")));
        // A new picture of another conversation, saved in the same minute, is not this run's;
        // and a new file somewhere else is not taken on the answer's word.
        std::fs::create_dir_all(own.join("t2")).unwrap();
        std::fs::write(own.join("t2/exec-1.png"), b"another conversation").unwrap();
        std::fs::write(tmp.path().join("private.png"), b"not the run's").unwrap();
        for named in [own.join("t2/exec-1.png"), tmp.path().join("private.png")] {
            assert_eq!(find_picture(&output(&[&named]), &before, &scratch, since), Some(own.join("t1/exec-1.png")));
        }
        std::fs::remove_file(own.join("t1/exec-1.png")).unwrap();
        assert_eq!(find_picture(&output(&[&tmp.path().join("private.png")]), &before, &scratch, since), None);
        // Of two new files the named one is taken, else the newest; a copy the agent left in the
        // run's own folder counts as well; an empty file never.
        std::fs::write(own.join("t1/exec-1.png"), b"one").unwrap();
        std::fs::write(own.join("t1/empty.png"), b"").unwrap();
        std::fs::write(scratch.join("copy.png"), b"two").unwrap();
        assert_eq!(find_picture(&output(&[&own.join("t1/exec-1.png")]), &before, &scratch, since), Some(own.join("t1/exec-1.png")));
        assert_eq!(find_picture(&output(&[&scratch.join("copy.png")]), &before, &scratch, since), Some(scratch.join("copy.png")));
        std::fs::remove_file(own.join("t1/exec-1.png")).unwrap();
        assert_eq!(find_picture(&output(&[]), &before, &scratch, since), Some(scratch.join("copy.png")));
        // A file written before the run started is not its picture.
        let later = SystemTime::now() + Duration::from_secs(60);
        assert_eq!(find_picture(&output(&[&scratch.join("copy.png")]), &before, &scratch, later), None);

        // Without a conversation in the output (never seen) all of Codex's folder is looked in.
        let all = ImageOutput { folders: vec![own.clone()], ..ImageOutput::default() };
        assert_eq!(find_picture(&all, &before, &tmp.path().join("no-scratch"), since), Some(own.join("t2/exec-1.png")));
    }

    #[test]
    fn a_taken_name_gets_a_number() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(free_path(tmp.path(), "hero", "png").unwrap(), tmp.path().join("hero.png"));
        assert_eq!(free_path(tmp.path(), "hero", "png").unwrap(), tmp.path().join("hero-2.png"));
        assert_eq!(free_path(tmp.path(), "hero", "jpg").unwrap(), tmp.path().join("hero.jpg"));
    }

    fn finished(success: bool, stdout: &str, stderr: &str) -> Finished {
        Finished {
            args: Vec::new(),
            removed_env: Vec::new(),
            success,
            status: if success { "exit status: 0".into() } else { "exit status: 1".into() },
            stdout: stdout.to_owned(),
            stderr: stderr.to_owned(),
            timed_out: false,
            stopped: false,
            took: Duration::from_secs(3),
        }
    }

    #[test]
    fn each_way_of_leaving_no_picture_has_its_own_words() {
        let g = Generator { agent: AgentKind::Codex, bin: "/bin/codex".into(), version: None };
        let limit = Duration::from_secs(300);
        let why = |run: &Finished| why_not(&g, run, &image_output(&run.stdout, Path::new("/c"), None), limit);

        let hit = r#"{"type":"error","message":"You've hit your usage limit. Upgrade to Plus to continue using Codex, or try again at Oct 14th, 2026 3:05 PM."}"#;
        let e = why(&finished(false, hit, ""));
        assert!(e.starts_with("Codex's plan limit is reached") && e.contains("Do not call generate_image again"), "{e}");

        let cannot = r#"{"type":"item.completed","item":{"type":"agent_message","text":"CANNOT: this account has no image generation tool"}}"#;
        assert!(why(&finished(true, cannot, "")).starts_with("Codex could not make the picture: this account has no image generation tool."));

        let e = why(&finished(false, "", "error: stream disconnected before completion\n"));
        assert!(e.starts_with("Codex failed before it made a picture (exit status: 1): error: stream disconnected"), "{e}");

        let done = r#"{"type":"item.completed","item":{"type":"agent_message","text":"Done."}}"#;
        assert!(why(&finished(true, done, "")).starts_with("Codex finished without leaving a picture (it said: Done.)"));

        let mut slow = finished(false, "", "");
        slow.timed_out = true;
        assert!(why(&slow).starts_with("Codex did not finish the picture in 300 s and was stopped."));
        let mut stopped = finished(false, hit, "");
        stopped.stopped = true;
        assert!(why(&stopped).starts_with("The task ended while the picture was being made"));
    }

    #[test]
    fn the_scratch_folder_is_per_call() {
        // Only the shape of the arguments: the run itself is covered by the CLI's tests with the
        // stand-in Codex.
        let req = GenerateArgs { prompt: "A jar".into(), references: vec!["/s/a.png".into()], shape: Shape::Square, name: "jar".into() };
        let spec = image_command(&ImageRun {
            cwd: "/c/generate/1".into(),
            prompt: generator_prompt(&req),
            references: req.references.clone(),
            ..ImageRun::default()
        });
        assert!(spec.args.windows(2).any(|w| w == ["-C", "/c/generate/1"]) && spec.args.windows(2).any(|w| w == ["-i", "/s/a.png"]));
        assert!(spec.stdin.as_deref().unwrap().contains("Make it square"));
    }
}
