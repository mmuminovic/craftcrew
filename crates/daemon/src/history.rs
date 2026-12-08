//! Keeping CraftCrew's own past in bounds (`craftcrew_core::retention`): `history.prune` when the
//! user asks, and once a day by itself when `[history]` says how long to keep things. With the
//! default settings (both 0) the daemon never removes anything.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use craftcrew_core::config::load_config;
use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_core::retention::{Cut, prune as prune_db};
use craftcrew_proto::history::{PruneReport, PruneRequest};

use crate::Daemon;

/// The cleanup by itself runs this far apart.
const EVERY_MS: i64 = 24 * 60 * 60 * 1000;
/// How often the settings are looked at for it (the first look is when the daemon starts).
const LOOK_EVERY: Duration = Duration::from_secs(10 * 60);

/// One cleanup at a time (the daily one and one asked for).
static RUNNING: Mutex<()> = Mutex::new(());

/// When the daily cleanup is looked at next.
#[derive(Default)]
pub(crate) struct State {
    next_look: Mutex<Option<Instant>>,
}

/// `history.prune`: remove (or with `dry_run` count) what is older than the given days.
pub fn prune(d: &Daemon, request: PruneRequest) -> Result<PruneReport, String> {
    if request.older_than_days == 0 {
        return Err("history.prune: `older_than_days` must be at least 1".into());
    }
    run(d, Cut::days(request.older_than_days, now_ms()), request.dry_run)
}

fn run(d: &Daemon, cut: Cut, dry_run: bool) -> Result<PruneReport, String> {
    let _one = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
    let report = prune_db(&d.db, &d.paths.dir(Dir::Prompts), cut, dry_run).map_err(|e| e.to_string())?;
    if !dry_run {
        log::info!("history: {}", summary(&report));
    }
    Ok(report)
}

/// One line for the log.
fn summary(r: &PruneReport) -> String {
    if r.is_empty() {
        return "nothing old enough to remove".into();
    }
    format!(
        "removed {} events, {} app commands, {} prompt files, {} command lists; the database went from {} to {} bytes",
        r.events,
        r.app_commands,
        r.prompt_files,
        r.capabilities,
        r.db_bytes_before,
        r.db_bytes_after.unwrap_or(r.db_bytes_before)
    )
}

/// Where the time of the last daily cleanup is kept, across restarts of the daemon.
fn marker(d: &Daemon) -> std::path::PathBuf {
    d.paths.dir(Dir::Cache).join("history-pruned")
}

/// Called on every turn of the scheduler: when `[history]` asks for it and a day has passed
/// since the last one, clean up on a thread of its own. Cheap otherwise (one comparison).
pub(crate) fn tick(d: &std::sync::Arc<Daemon>) {
    {
        let mut next = d.history.next_look.lock().unwrap_or_else(PoisonError::into_inner);
        if next.is_some_and(|at| Instant::now() < at) {
            return;
        }
        *next = Some(Instant::now() + LOOK_EVERY);
    }
    // A settings file that cannot be read keeps everything; `settings` says what is wrong with it.
    let Ok(config) = load_config(&d.paths) else { return };
    let now = now_ms();
    let Some(cut) = Cut::of(&config.history, now) else { return };
    let last = std::fs::read_to_string(marker(d)).ok().and_then(|text| text.trim().parse::<i64>().ok());
    if last.is_some_and(|at| now.saturating_sub(at) < EVERY_MS && at <= now) {
        return;
    }
    // Written first: a cleanup that fails is tried again tomorrow, not every ten minutes.
    let noted =
        d.paths.ensure(Dir::Cache).map_err(|e| e.to_string()).and_then(|_| std::fs::write(marker(d), now.to_string()).map_err(|e| e.to_string()));
    if let Err(e) = noted {
        log::warn!("history: cannot note the cleanup's time: {e}");
        return;
    }
    let d2 = std::sync::Arc::clone(d);
    let spawned = std::thread::Builder::new().name("history".into()).spawn(move || {
        if let Err(e) = run(&d2, cut, false) {
            log::warn!("history: the daily cleanup failed: {e}");
        }
    });
    if let Err(e) = spawned {
        log::warn!("history: the daily cleanup was not started: {e}");
    }
}
