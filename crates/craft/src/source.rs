//! Building an app from its source (`apps.<app>.source = "git"`, `craftcrew build`): a clone of
//! its repository in `~/.craftcrew/src/<app>` (never the developer's own checkout), the release's
//! tag checked out (not `HEAD`: the control protocol is documented per version), `cargo build
//! --release --locked -p <app> -p <app>-cli`, and the two programs put in the portable layout as
//! `~/.craftcrew/apps/<app>/<version>-src/` with a `craftcrew-install.json` saying `source: "git"`
//! and the commit. `current` changes only once everything worked. git and cargo run as processes;
//! their output goes to `~/.craftcrew/logs/build/<app>-<version>.log`.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use craftcrew_proto::ipc::{InstallDone, InstallPlan, Os, Release, SourceBuild};
use craftcrew_proto::{CraftApp, InstallAction};
use serde_json::json;

use crate::discover::{CURRENT_FILE, MANIFEST_FILE, portable_cli, portable_executable};
use crate::install::{InstallError, Setup, check_versions, current, portable_beyond_keep, portable_dir, set_current, unix_ms};
use crate::releases::Version;

/// Lines of the build log shown when the build fails.
const LOG_TAIL: usize = 20;

/// Where `app`'s source is when `apps.<app>.repo` does not say.
pub fn default_repo(app: CraftApp) -> String {
    format!("https://github.com/{}/{app}", crate::catalog::entry(app).owner)
}

/// The version a ref names: `v0.9.0` → `0.9.0`.
pub fn version_of(git_ref: &str) -> String {
    git_ref.strip_prefix(['v', 'V']).unwrap_or(git_ref).to_owned()
}

/// The folder of a version built from source, in `<apps>/<app>/`.
pub fn folder_of(version: &str) -> String {
    format!("{version}-src")
}

/// The packages built: the app and its CLI (`apps/<app>` and `apps/<app>-cli` in each repository).
pub fn cargo_args(app: CraftApp) -> Vec<String> {
    ["build", "--release", "--locked", "-p", app.as_str(), "-p", &format!("{app}-cli")].iter().map(|s| (*s).to_owned()).collect()
}

/// `git` and `cargo` answer `--version`, or what to install.
fn check_tools(setup: &Setup) -> Result<(), InstallError> {
    let answers =
        |tool: &Path| craftcrew_proto::process::command(tool).arg("--version").stdin(Stdio::null()).output().is_ok_and(|o| o.status.success());
    if !answers(&setup.tools.git) {
        return Err(InstallError::Tool { tool: "git".into(), message: "git was not found: install git, then try again".into() });
    }
    if !answers(&setup.tools.cargo) {
        return Err(InstallError::Tool {
            tool: "cargo".into(),
            message: "cargo was not found: install Rust from https://rustup.rs, then try again".into(),
        });
    }
    Ok(())
}

/// The plan of a build. `release` names the ref: its tag (the daemon makes one from `--ref` or
/// `apps.<app>.git_ref`). Changes nothing.
pub fn prepare_build(setup: &Setup, app: CraftApp, action: InstallAction, release: Option<&Release>) -> Result<InstallPlan, InstallError> {
    check_tools(setup)?;
    let name = app.display_name();
    let git_ref = release.map(|r| r.tag.trim().to_owned()).filter(|t| !t.is_empty()).ok_or_else(|| InstallError::MissingAsset {
        app,
        version: "?".into(),
        what: "tag to build (a release, or `--ref`)".into(),
    })?;
    let version = version_of(&git_ref);
    let now = current(setup, app);
    if let Some(release) = release
        && action != InstallAction::Build
    {
        check_versions(app, action, now.version.as_deref(), release)?;
    }
    let settings = setup.manage.scan.settings(app);
    let repo = settings.repo.filter(|r| !r.trim().is_empty()).unwrap_or_else(|| default_repo(app));
    let src = setup.src_dir.join(app.as_str());
    let target = portable_dir(setup, app).join(folder_of(&version));
    let log = setup.build_logs.join(format!("{app}-{version}.log"));
    let mut steps = Vec::new();
    if let Some(pid) = now.pid {
        steps.push(format!(
            "I will quit {name} the regular way (pid {pid}) before the build; you can save your changes. If it stays open, everything stops without changes."
        ));
    }
    steps.push(if src.join(".git").is_dir() {
        format!("I will fetch the tags of {repo} into {}.", src.display())
    } else {
        format!("I will clone {repo} into {}.", src.display())
    });
    steps.push(format!("I will check out {git_ref}."));
    steps.push(format!(
        "I will build {app} and {app}-cli with `cargo {}` (this takes minutes; the log is {}).",
        cargo_args(app).join(" "),
        log.display()
    ));
    steps.push(format!("I will copy them into {} and make {name} {version} (from source) the current version.", target.display()));
    let pruned = portable_beyond_keep(setup, app, &folder_of(&version));
    if !pruned.is_empty() {
        let names: Vec<String> = pruned.iter().map(|(v, _)| format!("{name} {v}")).collect();
        steps.push(format!("I will delete older kept versions (`keep_old_versions` = {}): {}.", setup.keep_old_versions, names.join(", ")));
    }
    if now.pid.is_some() {
        steps.push(format!("I will start {name} again with the control channel."));
    }
    Ok(InstallPlan {
        app,
        action,
        from_version: now.version,
        to_version: version,
        steps,
        files: Vec::new(),
        warnings: Vec::new(),
        build: Some(SourceBuild { repo, git_ref, log: Some(log.display().to_string()) }),
    })
}

/// The last `n` lines of `text`.
pub fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines.get(lines.len().saturating_sub(n)..).unwrap_or_default().join("\n")
}

/// The newest of `tags` (`git tag --list`), at most `n`, versions first.
pub fn newest_tags(tags: &str, n: usize) -> Vec<String> {
    let mut all: Vec<&str> = tags.lines().map(str::trim).filter(|t| !t.is_empty()).collect();
    all.sort_by(|a, b| Version::parse(b).cmp(&Version::parse(a)).then_with(|| b.cmp(a)));
    all.into_iter().take(n).map(str::to_owned).collect()
}

/// Run `command` with its output appended to the build log; on failure the end of the log.
fn logged(log: &Path, what: &str, mut command: Command) -> Result<(), InstallError> {
    let io = |e| InstallError::io(log, e);
    let file = File::options().create(true).append(true).open(log).map_err(io)?;
    let status = command.stdin(Stdio::null()).stdout(file.try_clone().map_err(io)?).stderr(file).status();
    match status {
        Ok(s) if s.success() => Ok(()),
        outcome => {
            let text = std::fs::read_to_string(log).unwrap_or_default();
            let mut tail = tail(&text, LOG_TAIL);
            if let Err(e) = outcome {
                tail = format!("{tail}\ncannot run it: {e}");
            }
            let hint = if what.starts_with("cargo") && cfg!(target_os = "linux") {
                "\nOn Linux a build also needs the system's development libraries (for example pkg-config, libxkbcommon-dev, libwayland-dev, libasound2-dev); see the app's README for its list.".to_owned()
            } else {
                String::new()
            };
            Err(InstallError::BuildFailed { what: what.to_owned(), tail, log: log.to_owned(), hint })
        }
    }
}

/// What a `git -C <src> …` printed.
fn git_out(setup: &Setup, src: &Path, args: &[&str]) -> Result<String, InstallError> {
    let out = craftcrew_proto::process::command(&setup.tools.git).arg("-C").arg(src).args(args).stdin(Stdio::null()).output();
    match out {
        Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).trim().to_owned()),
        Ok(o) => Err(InstallError::Tool { tool: "git".into(), message: String::from_utf8_lossy(&o.stderr).trim().to_owned() }),
        Err(e) => Err(InstallError::Tool { tool: "git".into(), message: e.to_string() }),
    }
}

/// Carry out a build `plan` ([`prepare_build`]): clone or fetch, check out, build, copy, then
/// `current`. Nothing outside `~/.craftcrew/src/<app>` and the log changes until the build worked.
pub fn execute_build(setup: &Setup, plan: &InstallPlan, done: &mut InstallDone) -> Result<(), InstallError> {
    let app = plan.app;
    let build = plan.build.as_ref().ok_or_else(|| InstallError::MissingAsset { app, version: plan.to_version.clone(), what: "build".into() })?;
    let version = plan.to_version.as_str();
    let os = setup.manage.scan.platform().os;
    let src = setup.src_dir.join(app.as_str());
    std::fs::create_dir_all(&setup.build_logs).map_err(|e| InstallError::io(&setup.build_logs, e))?;
    std::fs::create_dir_all(&setup.src_dir).map_err(|e| InstallError::io(&setup.src_dir, e))?;
    let log = setup.build_logs.join(format!("{app}-{version}.log"));
    std::fs::write(&log, format!("craftcrew build {app} {} from {}\n", build.git_ref, build.repo)).map_err(|e| InstallError::io(&log, e))?;

    // 1. The clone.
    if src.join(".git").is_dir() {
        setup.report.step(&format!("Fetching the tags of {}", build.repo));
        let mut fetch = craftcrew_proto::process::command(&setup.tools.git);
        fetch.arg("-C").arg(&src).args(["fetch", "--tags", "--force", "origin"]);
        logged(&log, "git fetch", fetch)?;
    } else {
        setup.report.step(&format!("Cloning {}", build.repo));
        let mut clone = craftcrew_proto::process::command(&setup.tools.git);
        clone.args(["clone", "--filter=blob:none", &build.repo]).arg(&src);
        logged(&log, "git clone", clone)?;
    }
    // 2. The tag.
    setup.report.step(&format!("Checking out {}", build.git_ref));
    if git_out(setup, &src, &["checkout", "--detach", &build.git_ref]).is_err() {
        let tags = newest_tags(&git_out(setup, &src, &["tag", "--list"]).unwrap_or_default(), 5);
        let known = if tags.is_empty() { "it has no tags".to_owned() } else { format!("the newest tags: {}", tags.join(", ")) };
        return Err(InstallError::Tool { tool: "git".into(), message: format!("{} has no {}; {known}", build.repo, build.git_ref) });
    }
    let commit = git_out(setup, &src, &["rev-parse", "HEAD"])?;
    // 3. The build.
    setup.report.step(&format!("Building {} {version} (cargo build --release --locked; this takes minutes)", app.display_name()));
    let target_dir = src.join("target");
    let mut cargo = craftcrew_proto::process::command(&setup.tools.cargo);
    cargo.args(cargo_args(app)).current_dir(&src).env("CARGO_TARGET_DIR", &target_dir);
    logged(&log, &format!("cargo {}", cargo_args(app).join(" ")), cargo)?;
    // 4. The programs into the portable layout, aside first.
    setup.report.step(&format!("Copying {app} and {app}-cli"));
    let dir = portable_dir(setup, app);
    let folder = folder_of(version);
    let staging = dir.join(format!(".staging-{folder}"));
    let _ = std::fs::remove_dir_all(&staging);
    let exe = |name: &str| target_dir.join("release").join(if os == Os::Windows { format!("{name}.exe") } else { name.to_owned() });
    let placed = (|| {
        for (from, to) in [(exe(app.as_str()), portable_executable(app, &staging, os)), (exe(&format!("{app}-cli")), portable_cli(app, &staging, os))]
        {
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent).map_err(|e| InstallError::io(parent, e))?;
            }
            if !from.is_file() {
                return Err(InstallError::MissingAsset { app, version: version.to_owned(), what: format!("{} after the build", from.display()) });
            }
            std::fs::copy(&from, &to).map_err(|e| InstallError::io(&to, e))?;
        }
        let manifest = json!({
            "app": app.as_str(),
            "version": version,
            "source": "git",
            "repo": build.repo,
            "git_ref": build.git_ref,
            "commit": commit,
            "installed_at": unix_ms(),
        });
        let file = staging.join(MANIFEST_FILE);
        std::fs::write(&file, format!("{manifest:#}\n")).map_err(|e| InstallError::io(&file, e))?;
        let target = dir.join(&folder);
        if target.exists() {
            std::fs::remove_dir_all(&target).map_err(|e| InstallError::io(&target, e))?;
        }
        std::fs::rename(&staging, &target).map_err(|e| InstallError::io(&target, e))
    })();
    if let Err(e) = placed {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e);
    }
    // 5. Only now the new version is the current one.
    let previous = std::fs::read_to_string(dir.join(CURRENT_FILE)).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
    set_current(&dir, &folder)?;
    for (old, path) in portable_beyond_keep(setup, app, &folder) {
        match std::fs::remove_dir_all(&path) {
            Ok(()) => log::info!("{} {old}: deleted the kept version {}", app.display_name(), path.display()),
            Err(e) => done.warnings.push(format!("{} cannot be deleted: {e}", path.display())),
        }
    }
    let target = dir.join(&folder);
    done.app_path = Some(target.display().to_string());
    done.old_path = previous.filter(|p| *p != folder).map(|p| dir.join(p).display().to_string());
    let cli = portable_cli(app, &target, os);
    if cli.is_file() {
        done.cli_version = crate::install::cli_reports(&cli);
        done.cli_path = Some(cli.display().to_string());
    }
    log::info!("{}: built {version} from {} {} ({commit})", app.display_name(), build.repo, build.git_ref);
    Ok(())
}

/// Where a build of `app` keeps its clone (for people and tests).
pub fn clone_dir(setup: &Setup, app: CraftApp) -> PathBuf {
    setup.src_dir.join(app.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_helpers() {
        assert_eq!(default_repo(CraftApp::VectorCraft), "https://github.com/storytold/vectorcraft");
        assert_eq!((version_of("v0.9.0"), version_of("0.9.0"), folder_of("0.9.0")), ("0.9.0".to_owned(), "0.9.0".to_owned(), "0.9.0-src".to_owned()));
        assert_eq!(cargo_args(CraftApp::PhotoCraft), ["build", "--release", "--locked", "-p", "photocraft", "-p", "photocraft-cli"]);
        let log = (1..=30).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
        assert_eq!(tail(&log, 3), "line 28\nline 29\nline 30");
        assert_eq!(tail("one", 20), "one");
        assert_eq!(newest_tags("v0.9.0\nv0.10.0\nv0.8.1\nnightly\n", 3), ["v0.10.0", "v0.9.0", "v0.8.1"]);
    }
}
