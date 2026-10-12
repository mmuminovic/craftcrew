//! `updates.list`: the latest official release of every app against the installed version.
//!
//! A release is read (`curl`, all apps at once) at most every `updates.check_every_hours`:
//! GitHub allows 60 requests an hour without signing in. A failed check shows the last release
//! known, with the error, and is tried again only after [`RETRY_AFTER_ERROR_MS`] unless the user
//! asks (`refresh`).

use std::path::PathBuf;

use orkestar_core::config::load_config;
use orkestar_core::db::now_ms;
use orkestar_core::paths::Dir;
use orkestar_core::repo::{ReleaseCheck, get_release_check, put_release, put_release_error};
use orkestar_craft::discover::{Found, find};
use orkestar_craft::releases::{check, release_url, update_state};
use orkestar_proto::CraftApp;
use orkestar_proto::ipc::{AppUpdate, Release};

use crate::Daemon;

/// After a failed check, how long the cache is used before asking again (unless `refresh`).
pub const RETRY_AFTER_ERROR_MS: i64 = 15 * 60 * 1000;

/// The `curl` Orkestar runs: `/usr/bin/curl`, or `ORKESTAR_CURL` (tests).
pub(crate) fn curl() -> PathBuf {
    std::env::var_os("ORKESTAR_CURL").filter(|v| !v.is_empty()).map_or_else(|| "/usr/bin/curl".into(), Into::into)
}

/// Whether `app` must be asked again rather than answered from `cached`.
fn due(cached: Option<&ReleaseCheck>, url: &str, now: i64, every_ms: i64, refresh: bool) -> bool {
    let Some(c) = cached else { return true };
    let fresh = c.source == url && c.checked_at.is_some_and(|t| now - t < every_ms);
    let waiting_after_error = c.error.is_some() && now - c.attempted_at < RETRY_AFTER_ERROR_MS;
    refresh || !(fresh || waiting_after_error)
}

/// The latest release of `app`, asked now (installing goes by the newest one); kept in the cache
/// like any check.
pub fn latest(d: &Daemon, app: CraftApp) -> Result<Release, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let url = release_url(&config.updates.release_url, app);
    let now = now_ms();
    match check(&curl(), app, &url) {
        Ok(release) => {
            d.db.with(|c| put_release(c, app, &url, &release, now)).map_err(|e| e.to_string())?;
            Ok(release)
        }
        Err(e) => {
            d.db.with(|c| put_release_error(c, app, &url, &e.to_string(), now)).map_err(|e| e.to_string())?;
            Err(format!("{}: provera izdanja nije uspela: {e}", app.display_name()))
        }
    }
}

pub fn list(d: &Daemon, refresh: bool) -> Result<Vec<AppUpdate>, String> {
    list_with(d, if refresh { Ask::All } else { Ask::Due })
}

/// What the cache knows, asking nothing (`doctor`).
pub fn cached(d: &Daemon) -> Result<Vec<AppUpdate>, String> {
    list_with(d, Ask::Never)
}

/// Which releases [`list_with`] asks for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    /// Those whose cached answer is too old.
    Due,
    /// All of them (`refresh`).
    All,
    /// None: only the cache.
    Never,
}

fn list_with(d: &Daemon, ask: Ask) -> Result<Vec<AppUpdate>, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let scan = crate::methods::manage_config(d)?.scan;
    let every_ms = i64::from(config.updates.check_every_hours) * 3_600_000;
    let now = now_ms();
    let stored = |app| d.db.with(|c| get_release_check(c, app)).map_err(|e| e.to_string());

    let mut asked = Vec::new();
    for app in CraftApp::ALL.iter().copied() {
        let url = release_url(&config.updates.release_url, app);
        if ask != Ask::Never && due(stored(app)?.as_ref(), &url, now, every_ms, ask == Ask::All) {
            asked.push((app, url));
        }
    }
    let curl = curl();
    let answers: Vec<_> = std::thread::scope(|s| {
        let threads: Vec<_> = asked.iter().map(|(app, url)| s.spawn(|| (*app, url.as_str(), check(&curl, *app, url)))).collect();
        threads.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    for (app, url, answer) in &answers {
        let stored = match answer {
            Ok(release) => {
                log::info!("{}: najnovije zvanično izdanje {}", app.display_name(), release.version);
                d.db.with(|c| put_release(c, *app, url, release, now))
            }
            Err(e) => {
                log::warn!("{}: provera izdanja nije uspela: {e}", app.display_name());
                d.db.with(|c| put_release_error(c, *app, url, &e.to_string(), now))
            }
        };
        stored.map_err(|e| e.to_string())?;
    }

    let mut list = Vec::new();
    for app in CraftApp::ALL.iter().copied() {
        let installed = match find(app, &scan.app_dirs, scan.settings(app).path.as_deref()) {
            Found::Installed(i) => i.version,
            Found::Missing { .. } => None,
        };
        let check = stored(app)?;
        let latest = check.as_ref().and_then(|c| c.release.clone());
        // What a rollback goes back to (the list is newest first).
        let previous = orkestar_craft::install::old_versions(&d.paths.dir(Dir::OldVersions), app)
            .into_iter()
            .map(|(v, _)| v)
            .find(|v| installed.as_deref() != Some(v.as_str()));
        list.push(AppUpdate {
            app,
            state: update_state(installed.as_deref(), latest.as_ref()),
            installed,
            latest,
            checked_at: check.as_ref().and_then(|c| c.checked_at),
            error: check.and_then(|c| c.error),
            cached: !asked.iter().any(|(a, _)| *a == app),
            previous,
        });
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cached(checked_at: Option<i64>, attempted_at: i64, error: Option<&str>) -> ReleaseCheck {
        ReleaseCheck { app: CraftApp::VectorCraft, source: "u".into(), release: None, checked_at, attempted_at, error: error.map(str::to_owned) }
    }

    #[test]
    fn when_to_ask_again() {
        let hour = 3_600_000;
        let every = 6 * hour;
        let now = 100 * hour;
        assert!(due(None, "u", now, every, false), "never asked");
        let recent = cached(Some(now - hour), now - hour, None);
        assert!(!due(Some(&recent), "u", now, every, false), "fresh");
        assert!(due(Some(&recent), "u", now, every, true), "refresh");
        assert!(due(Some(&recent), "other", now, every, false), "another release_url");
        assert!(due(Some(&cached(Some(now - 7 * hour), now - 7 * hour, None)), "u", now, every, false), "stale");
        // Failed a minute ago: the last known release is shown, GitHub is not asked again yet.
        let failed = cached(Some(now - 7 * hour), now - 60_000, Some("403"));
        assert!(!due(Some(&failed), "u", now, every, false));
        assert!(due(Some(&failed), "u", now, every, true));
        assert!(due(Some(&cached(None, now - RETRY_AFTER_ERROR_MS, Some("nema mreže"))), "u", now, every, false));
    }
}
