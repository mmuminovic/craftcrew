//! `updates.prepare` and `updates.apply`: `craftcrew install|update|install-cli|rollback`. The work is
//! `craftcrew_craft::install`; here are the releases it needs, and the records: every change in
//! `updates` and `audit`, the app as it is now in `apps`. After it, the new version is made known:
//! its commands and official tools read headless from its `<app>-cli` (`crate::probe`), and, when
//! the app was started again, its channel checked and its own command list read.
//!
//! Both run under `apps_lock`, inside the install: a headless read takes a few seconds (at most
//! a minute), and no other start or install of an app should run meanwhile.

use std::path::PathBuf;
use std::sync::PoisonError;

use craftcrew_core::config::load_config;
use craftcrew_core::db::now_ms;
use craftcrew_core::paths::{Dir, expand_tilde, user_home};
use craftcrew_core::repo::{AppRecord, NewUpdate, insert_audit, insert_update, set_update_result, upsert_app};
use craftcrew_craft::install::{Reporter, Setup, Tools, execute, prepare as plan};
use craftcrew_craft::releases::check;
use craftcrew_craft::status_of;
use craftcrew_proto::ipc::{InstallDone, InstallPlan, InstallProgress, Push, Release};
use craftcrew_proto::{CraftApp, InstallAction};
use serde_json::json;

use crate::Daemon;

/// Where things go; each step of installing `app` is pushed to every client (`Push::Progress`).
fn setup(d: &Daemon, app: CraftApp, action: InstallAction) -> Result<Setup, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let home = user_home().map_err(|e| e.to_string())?;
    Ok(Setup {
        manage: crate::methods::manage_config(d)?,
        tools: {
            let system = Tools::system();
            let tool = |env: &str, default: PathBuf| std::env::var_os(env).filter(|v| !v.is_empty()).map_or(default, PathBuf::from);
            Tools {
                curl: crate::updates::curl(),
                git: tool("CRAFTCREW_GIT", system.git.clone()),
                cargo: tool("CRAFTCREW_CARGO", system.cargo.clone()),
                msiexec: tool("CRAFTCREW_MSIEXEC", system.msiexec.clone()),
                ..system
            }
        },
        downloads: d.paths.dir(Dir::Cache).join("downloads"),
        old_versions: d.paths.dir(Dir::OldVersions),
        install_dir: expand_tilde(&config.install_dir, &home),
        keep_old_versions: config.updates.keep_old_versions,
        src_dir: d.paths.dir(Dir::Src),
        build_logs: d.paths.dir(Dir::Logs).join("build"),
        report: {
            let server = d.server.clone();
            Reporter::new(move |p| server.push(&Push::Progress(InstallProgress { app, action, step: p.step, done: p.done, total: p.total })))
        },
    })
}

/// Where `prepare` leaves the release it planned with, for `apply`.
fn saved_release(setup: &Setup, app: CraftApp, version: &str) -> PathBuf {
    setup.downloads.join(format!("{app}-{version}")).join("release.json")
}

/// The release `action` needs: the latest one, asked now; for the CLI, the installed version's
/// (`updates.release_tag_url`); none for a rollback.
fn release_for(d: &Daemon, setup: &Setup, app: CraftApp, action: InstallAction, git_ref: Option<&str>) -> Result<Option<Release>, String> {
    let settings = setup.manage.scan.settings(app);
    let builds = action == InstallAction::Build
        || settings.source == craftcrew_proto::AppSource::Git && matches!(action, InstallAction::Install | InstallAction::Update);
    // A build names its tag: `--ref`, else `apps.<app>.git_ref`, else the latest release's.
    let named = git_ref.or(settings.git_ref.as_deref()).map(str::trim).filter(|r| !r.is_empty());
    if let (true, Some(git_ref)) = (builds, named) {
        return Ok(Some(Release {
            tag: git_ref.to_owned(),
            version: craftcrew_craft::source::version_of(git_ref),
            name: None,
            published_at: None,
            url: None,
            dmg: None,
            cli_zip: None,
            sums: None,
            portable: None,
            platform: None,
            msi: None,
        }));
    }
    match action {
        InstallAction::Build => crate::updates::latest(d, app).map(Some),
        InstallAction::Rollback => Ok(None),
        InstallAction::Install | InstallAction::Update => crate::updates::latest(d, app).map(Some),
        // The CLI comes in the portable package; `prepare` says so without asking GitHub.
        InstallAction::InstallCli if setup.manage.scan.platform().os != craftcrew_proto::ipc::Os::MacOs => Ok(None),
        InstallAction::InstallCli => {
            let status = status_of(&setup.manage.scan, app);
            let name = app.display_name();
            let version = match (status.installed, status.version) {
                (true, Some(v)) => v,
                (true, None) => return Err(format!("the installed version of {name} is unknown")),
                (false, _) => return Err(format!("{name} is not installed; `craftcrew install {app}` installs it together with {app}-cli")),
            };
            let config = load_config(&d.paths).map_err(|e| e.to_string())?;
            let url = craftcrew_craft::releases::release_url(&config.updates.release_tag_url, app).replace("{version}", &version);
            check(&crate::updates::curl(), app, &url).map(Some).map_err(|e| format!("release {name} {version}: {e}"))
        }
    }
}

/// Download and check what `action` needs and list the steps; nothing is installed.
pub fn prepare(d: &Daemon, app: CraftApp, action: InstallAction, git_ref: Option<&str>) -> Result<InstallPlan, String> {
    let setup = setup(d, app, action)?;
    let release = release_for(d, &setup, app, action, git_ref)?;
    let planned = plan(&setup, app, action, release.as_ref()).map_err(|e| e.to_string())?;
    if let Some(release) = &release {
        let file = saved_release(&setup, app, &planned.to_version);
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let text = serde_json::to_string_pretty(release).map_err(|e| e.to_string())?;
        std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(planned)
}

/// Do what the user agreed to: the plan is made again from the files checked by `prepare` (and
/// checked again) and must be the same versions; then it is carried out and recorded.
pub fn apply(d: &Daemon, app: CraftApp, action: InstallAction, from: Option<String>, to: &str) -> Result<InstallDone, String> {
    let _busy = d.apps_lock.lock().unwrap_or_else(PoisonError::into_inner);
    let setup = setup(d, app, action)?;
    let release = match action {
        InstallAction::Rollback => None,
        _ => {
            let file = saved_release(&setup, app, to);
            let text = std::fs::read_to_string(&file).map_err(|_| format!("{} {to} is not prepared; run the command again", app.display_name()))?;
            Some(serde_json::from_str::<Release>(&text).map_err(|e| format!("{}: {e}", file.display()))?)
        }
    };
    let planned = plan(&setup, app, action, release.as_ref()).map_err(|e| e.to_string())?;
    if planned.from_version != from || planned.to_version != to {
        return Err(format!(
            "{}: the state changed since it was prepared ({} → {to}, now {} → {}); run the command again",
            app.display_name(),
            from.as_deref().unwrap_or("—"),
            planned.from_version.as_deref().unwrap_or("—"),
            planned.to_version
        ));
    }
    let files = json!(planned.files);
    // A build from source is recorded as `build`, also when it is how `update` works (`source = "git"`).
    let kind = if planned.build.is_some() { InstallAction::Build } else { action };
    let record = NewUpdate {
        app,
        from_version: planned.from_version.clone(),
        to_version: planned.to_version.clone(),
        result: "started".into(),
        details: json!({"action": kind, "files": files, "build": planned.build}),
    };
    let started = d.db.with(|c| insert_update(c, &record)).map_err(|e| e.to_string())?;
    // An app CraftCrew started is started again by the install; it stays CraftCrew's.
    let ours = crate::started::recorded(d, app);
    let result = execute(&setup, &planned);
    // Another version, maybe started again on another port: what was known of it is old.
    crate::app_calls::forget_status(d, Some(app));
    if let (Ok(done), true) = (&result, ours)
        && done.restarted
    {
        crate::started::remember(d, &status_of(&setup.manage.scan, app));
    }
    // Recorded with what came of it.
    let result = result.map(|mut done| {
        afterwards(d, &setup, app, &mut done);
        done
    });
    let (outcome, details) = match &result {
        Ok(done) => ("ok", json!({"action": kind, "files": files, "build": planned.build, "done": done})),
        Err(e) => ("failed", json!({"action": kind, "files": files, "build": planned.build, "error": e.to_string()})),
    };
    let recorded = d.db.transaction(|tx| {
        set_update_result(tx, started.id, outcome, &details)?;
        insert_audit(
            tx,
            kind.as_str(),
            None,
            &json!({"app": app, "from": planned.from_version, "to": planned.to_version, "result": outcome, "details": details}),
        )?;
        Ok(())
    });
    if let Err(e) = recorded {
        log::warn!("{}: the record of the change was not saved: {e}", app.display_name());
    }
    let done = result.map_err(|e| e.to_string())?;
    log::info!("{}: {} {} → {}", app.display_name(), action, planned.from_version.as_deref().unwrap_or("—"), planned.to_version);
    // Downloads of other versions of the app are not needed any more (a few hundred MB each).
    if let Ok(entries) = std::fs::read_dir(&setup.downloads) {
        let keep = format!("{app}-{}", planned.to_version);
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(&format!("{app}-")) && name != keep && entry.path().is_dir() {
                match std::fs::remove_dir_all(entry.path()) {
                    Ok(()) => log::info!("deleted downloads {}", entry.path().display()),
                    Err(e) => log::warn!("{}: {e}", entry.path().display()),
                }
            }
        }
    }
    Ok(done)
}

/// After a change that worked: the app as it is now in `apps`, the new version's commands and
/// tools from its CLI, and, when the app runs again, a check of its channel (which also reads its
/// own command list). What fails here is a warning; the change itself is done.
fn afterwards(d: &Daemon, setup: &Setup, app: CraftApp, done: &mut InstallDone) {
    let name = app.display_name();
    let status = status_of(&setup.manage.scan, app);
    if let (true, Some(path)) = (status.installed, &status.path) {
        let row = AppRecord {
            name: app,
            path: path.into(),
            version: status.version.clone(),
            cli_version: status.cli_version.clone(),
            control_port: status.control_port,
            last_seen: now_ms(),
        };
        if let Err(e) = d.db.with(|c| upsert_app(c, &row)) {
            log::warn!("{name}: apps: {e}");
        }
    }
    crate::probe::after_install(d, app, done);
    if done.restarted {
        let check = match crate::app_calls::with_client_quietly(d, app, |c| c.call_read("ui.inspect", json!({}))) {
            Ok(Ok(_)) => "ok".to_owned(),
            Ok(Err(e)) => e.to_string(),
            Err(e) => e,
        };
        if check == "ok" {
            // The new version's whole command list, now that it runs again.
            crate::commands::after_start(d, app);
        } else {
            log::warn!("{name}: the channel did not answer after the restart: {check}");
            done.warnings.push(format!("{name} was started again, but its control channel did not answer: {check}"));
        }
        done.channel_check = Some(check);
    }
}
