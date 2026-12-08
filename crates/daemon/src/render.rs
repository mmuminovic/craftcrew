//! Pictures from code: the hub's `render_html` and the Chromium browser on this computer that
//! does the rendering (docs/ARCHITECTURE.md › AI generation; `craftcrew_core::render` has the
//! rules for the page).
//!
//! Any Chromium browser does: Google Chrome, Chromium, Microsoft Edge or Brave, looked for where
//! each installs itself. `CRAFTCREW_BROWSER`, when set, is the only one considered (a path to the
//! browser's executable; tests point it at `fake-browser`): a path that is not a file means no
//! browser, never a search elsewhere.
//!
//! One render is one headless browser process ([`browser_args`]) with a profile of its own under
//! `cache/render/` (the user's browser and its profile are never touched), the network closed
//! (every address goes to a proxy that is not there, names do not resolve), a time limit
//! ([`TIMEOUT`], `CRAFTCREW_RENDER_TIMEOUT_MS`), and the picture written to a scratch file first:
//! it gets its name in the assets folder only when it is a PNG, never over another file.

use std::ffi::OsStr;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use craftcrew_core::db::now_ms;
use craftcrew_core::fetch::free_path;
use craftcrew_core::paths::Dir;
use craftcrew_core::render::{RenderArgs, Rendered, png_size};
use craftcrew_proto::capabilities::RenderTool;
use craftcrew_proto::deps::DepId;
use serde_json::json;

use crate::Daemon;

/// How long one render may take.
pub const TIMEOUT: Duration = Duration::from_secs(45);
/// The variable with another time limit, in milliseconds.
pub const TIMEOUT_VAR: &str = "CRAFTCREW_RENDER_TIMEOUT_MS";
/// How long the page's own timers and animations may run before the picture is taken, in
/// milliseconds of the browser's virtual time (not waited for on the clock).
const SETTLE_MS: u32 = 3000;
/// A scratch folder older than this is a crashed render's: removed by the next one.
const STALE: Duration = Duration::from_secs(3600);

/// The variable that names the browser to use instead of the installed ones.
pub const BROWSER_VAR: &str = "CRAFTCREW_BROWSER";

/// What is said when no Chromium browser is found.
pub const NO_BROWSER: &str =
    "No Chromium browser was found on this computer (Google Chrome, Chromium, Microsoft Edge or Brave): install one to render HTML into a picture.";

/// A Chromium browser on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Browser {
    /// For people: "Google Chrome", or the file's name for one given by [`BROWSER_VAR`].
    pub name: String,
    pub path: PathBuf,
}

/// The browser to render with: [`BROWSER_VAR`]'s when set, else the first installed one.
pub fn find_browser() -> Option<Browser> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    find_browser_in(std::env::var_os(BROWSER_VAR).as_deref(), &candidates(std::env::home_dir().as_deref(), &path, &|name| std::env::var_os(name)))
}

/// [`find_browser`] with the variable's value and the places to look given.
pub fn find_browser_in(named: Option<&OsStr>, candidates: &[(&'static str, PathBuf)]) -> Option<Browser> {
    if let Some(named) = named.filter(|v| !v.is_empty()) {
        let path = PathBuf::from(named);
        let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        return path.is_file().then_some(Browser { name, path });
    }
    candidates.iter().find(|(_, path)| path.is_file()).map(|(name, path)| Browser { name: (*name).to_owned(), path: path.clone() })
}

/// Where each browser installs itself on this platform, Chrome first: the applications folders on
/// macOS, the program folders on Windows, the usual command names on `PATH` elsewhere.
pub fn candidates(home: Option<&Path>, path: &OsStr, var: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Vec<(&'static str, PathBuf)> {
    let mut found = Vec::new();
    if cfg!(target_os = "macos") {
        let apps = [
            ("Google Chrome", "Google Chrome.app/Contents/MacOS/Google Chrome"),
            ("Chromium", "Chromium.app/Contents/MacOS/Chromium"),
            ("Microsoft Edge", "Microsoft Edge.app/Contents/MacOS/Microsoft Edge"),
            ("Brave", "Brave Browser.app/Contents/MacOS/Brave Browser"),
        ];
        let roots: Vec<PathBuf> = std::iter::once(PathBuf::from("/Applications")).chain(home.map(|h| h.join("Applications"))).collect();
        for (name, rel) in apps {
            found.extend(roots.iter().map(|root| (name, root.join(rel))));
        }
    } else if cfg!(windows) {
        let programs = [
            ("Google Chrome", "Google\\Chrome\\Application\\chrome.exe"),
            ("Chromium", "Chromium\\Application\\chrome.exe"),
            ("Microsoft Edge", "Microsoft\\Edge\\Application\\msedge.exe"),
            ("Brave", "BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        ];
        let roots: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"].iter().filter_map(|v| var(v)).map(PathBuf::from).collect();
        for (name, rel) in programs {
            found.extend(roots.iter().map(|root| (name, root.join(rel))));
        }
    } else {
        let commands = [
            ("Google Chrome", "google-chrome"),
            ("Google Chrome", "google-chrome-stable"),
            ("Chromium", "chromium"),
            ("Chromium", "chromium-browser"),
            ("Microsoft Edge", "microsoft-edge"),
            ("Microsoft Edge", "microsoft-edge-stable"),
            ("Brave", "brave-browser"),
        ];
        let dirs: Vec<PathBuf> = std::env::split_paths(path).chain(["/usr/bin", "/usr/local/bin", "/snap/bin"].map(PathBuf::from)).collect();
        for (name, command) in commands {
            found.extend(dirs.iter().map(|dir| (name, dir.join(command))));
        }
    }
    found
}

/// The programs that render code, found or not, for `agents.capabilities`. FFmpeg is the one of
/// the dependency registry ([`crate::deps::find`]): the same program the media tools run, never
/// another copy found on the way.
pub fn tools(d: &Daemon) -> Vec<RenderTool> {
    let browser = find_browser();
    let node = craftcrew_agents::auth::locate_program("node");
    let ffmpeg = crate::deps::find(d, DepId::Ffmpeg);
    let ffmpeg_note = match &ffmpeg {
        Some(found) => format!(
            "FFmpeg{}: frames into video, and cutting, joining and encoding (the media_run tool)",
            found.version.as_deref().map(|v| format!(" {v}")).unwrap_or_default()
        ),
        None => {
            let why = crate::deps::status(d, DepId::Ffmpeg).and_then(|status| status.problem).unwrap_or_else(|| "FFmpeg was not found.".to_owned());
            format!("{} `craftcrew deps` shows how to get it; without it there are no media tools.", why.trim())
        }
    };
    vec![
        RenderTool {
            name: "chromium".to_owned(),
            note: match &browser {
                Some(b) => format!("{}: renders an HTML file into a PNG (the render_html tool)", b.name),
                None => NO_BROWSER.to_owned(),
            },
            path: browser.map(|b| b.path.display().to_string()),
        },
        RenderTool {
            name: "node".to_owned(),
            note: if node.is_some() { "Node.js, for visuals built with JavaScript tools".to_owned() } else { "Node.js was not found".to_owned() },
            path: node.map(|p| p.display().to_string()),
        },
        RenderTool { name: "ffmpeg".to_owned(), note: ffmpeg_note, path: ffmpeg.map(|found| found.path.display().to_string()) },
    ]
}

/// `render_html` for task `task_id`: find the browser, render, write the audit.
pub(crate) fn for_task(d: &Daemon, task_id: &str, req: &RenderArgs, out_dir: &Path) -> Result<Rendered, String> {
    let browser = find_browser().ok_or_else(|| NO_BROWSER.to_owned())?;
    let scratch_root = d.paths.dir(Dir::Cache).join("render");
    sweep(&scratch_root);
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let scratch = scratch_root.join(format!("{}-{}-{}", std::process::id(), now_ms(), COUNT.fetch_add(1, Ordering::Relaxed)));
    let made = render(&browser.path, req, out_dir, &scratch, time_limit(), &[]);
    let _ = std::fs::remove_dir_all(&scratch);
    let made = made?;
    d.db.with(|c| {
        craftcrew_core::repo::insert_audit(
            c,
            "render_html",
            Some(task_id),
            &json!({"task": task_id, "page": req.page, "file": made.path, "width": made.width, "height": made.height, "bytes": made.bytes, "browser": browser.name}),
        )
    })
    .map_err(|e| e.to_string())?;
    Ok(made)
}

/// [`TIMEOUT`], or [`TIMEOUT_VAR`]'s.
fn time_limit() -> Duration {
    std::env::var(TIMEOUT_VAR).ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|ms| *ms > 0).map_or(TIMEOUT, Duration::from_millis)
}

/// Remove scratch folders a crashed render left behind.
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

/// The `file://` address of `path` (absolute), percent-encoded.
pub fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy();
    // Windows: `\\?\C:\a\b.html` (what `canonicalize` gives) → `/C:/a/b.html`.
    let text = if cfg!(windows) { text.trim_start_matches("\\\\?\\").replace('\\', "/") } else { text.into_owned() };
    let mut url = String::from("file://");
    if !text.starts_with('/') {
        url.push('/');
    }
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~' | b':') {
            url.push(byte as char);
        } else {
            url.push_str(&format!("%{byte:02X}"));
        }
    }
    url
}

/// The browser's arguments for one picture of `req.page`: headless, a profile in `profile`, the
/// window of the picture's size at one device pixel per CSS pixel, the network closed, the
/// picture into `shot`.
pub fn browser_args(req: &RenderArgs, profile: &Path, shot: &Path) -> Vec<String> {
    let mut args: Vec<String> = [
        "--headless=new",
        "--disable-gpu",
        "--hide-scrollbars",
        "--mute-audio",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-extensions",
        "--disable-sync",
        "--disable-default-apps",
        "--disable-component-update",
        "--disable-background-networking",
        "--force-device-scale-factor=1",
        // The network closed: names do not resolve, and every request (this computer's own
        // addresses too) goes to a proxy on the discard port, where nothing listens.
        "--host-resolver-rules=MAP * ~NOTFOUND",
        "--proxy-server=http://127.0.0.1:9",
        "--proxy-bypass-list=<-loopback>",
        "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
    ]
    .iter()
    .map(|a| (*a).to_owned())
    .collect();
    args.push(format!("--user-data-dir={}", profile.display()));
    args.push(format!("--window-size={},{}", req.width, req.height));
    args.push(format!("--virtual-time-budget={SETTLE_MS}"));
    args.push(format!("--screenshot={}", shot.display()));
    args.push(file_url(&req.page));
    args
}

/// Render `req.page` with `browser` into `<out_dir>/<name>.png` (`-2`, … when taken), never over
/// a file. `scratch` is a folder of this render alone (the profile, the browser's log, the
/// picture before it is named); `extra_env` is laid over the browser's environment (tests).
/// An error is what the agent should be told.
pub(crate) fn render(
    browser: &Path,
    req: &RenderArgs,
    out_dir: &Path,
    scratch: &Path,
    limit: Duration,
    extra_env: &[(String, String)],
) -> Result<Rendered, String> {
    let profile = scratch.join("profile");
    std::fs::create_dir_all(&profile).map_err(|e| format!("{}: {e}", profile.display()))?;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let shot = scratch.join("shot.png");
    let log = scratch.join("browser.log");
    let stderr = std::fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let mut child = craftcrew_proto::process::command(browser)
        .args(browser_args(req, &profile, &shot))
        .envs(extra_env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr)
        .spawn()
        .map_err(|e| format!("The browser at {} could not be started: {e}", browser.display()))?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < limit => std::thread::sleep(Duration::from_millis(25)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "The browser did not finish the picture in {} s and was stopped. Make the page lighter (no endless scripts or waiting for the network) and try again.",
                    limit.as_secs().max(1)
                ));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("The browser at {} could not be waited for: {e}", browser.display()));
            }
        }
    };
    // What the browser said last, for an error.
    let said = || {
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let last: Vec<&str> = lines.iter().rev().take(3).rev().copied().collect();
        let said: String = last.join(" · ").chars().take(400).collect();
        if said.is_empty() { "it said nothing".to_owned() } else { said }
    };
    if !status.success() {
        let code = status.code().map_or_else(|| "stopped by a signal".to_owned(), |c| format!("exit code {c}"));
        return Err(format!("The browser could not render the page ({code}): {}", said()));
    }
    let mut head = [0u8; 32];
    let read = std::fs::File::open(&shot).and_then(|mut f| f.read(&mut head)).unwrap_or(0);
    let Some((width, height)) = png_size(head.get(..read).unwrap_or_default()) else {
        return Err(format!("The browser finished without a picture: {}", said()));
    };
    // Named only now, and never over a file another render (or the agent) made meanwhile.
    for _ in 0..50 {
        let path = free_path(out_dir, &req.name, "png");
        let mut out = match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(out) => out,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let copied = std::fs::File::open(&shot).and_then(|mut from| std::io::copy(&mut from, &mut out));
        return match copied {
            Ok(bytes) => Ok(Rendered { path, width, height, bytes }),
            Err(e) => {
                drop(out);
                let _ = std::fs::remove_file(&path);
                Err(format!("{}: {e}", path.display()))
            }
        };
    }
    Err(format!("No free name for {}.png in {}.", req.name, out_dir.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    /// A page in a temporary session folder, and the request to render it at 320 × 200.
    fn page(dir: &Path, name: &str) -> RenderArgs {
        let page = dir.join("My page.html");
        std::fs::write(&page, "<h1>Sale</h1>").unwrap();
        RenderArgs { page: page.canonicalize().unwrap(), width: 320, height: 200, name: name.to_owned() }
    }

    #[test]
    fn a_page_becomes_a_png_of_the_size_asked_for_never_over_a_file() {
        let browser = craftcrew_testkit::fake_browser_bin().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let (out, scratch, log) = (dir.path().join("assets"), dir.path().join("scratch"), dir.path().join("browser.jsonl"));
        let req = page(dir.path(), "poster");
        let extra = env(&[("FAKE_BROWSER_LOG", log.to_str().unwrap())]);

        let made = render(&browser, &req, &out, &scratch, Duration::from_secs(20), &extra).unwrap();
        assert_eq!((made.path.clone(), made.width, made.height), (out.join("poster.png"), 320, 200));
        let bytes = std::fs::read(&made.path).unwrap();
        assert_eq!((craftcrew_testkit::png::png_size(&bytes), bytes.len() as u64), (Some((320, 200)), made.bytes));
        // Again: a new file beside the first.
        let again = render(&browser, &req, &out, &scratch, Duration::from_secs(20), &extra).unwrap();
        assert_eq!(again.path, out.join("poster-2.png"));
        assert_eq!(std::fs::read(out.join("poster.png")).unwrap(), bytes);

        // What the browser was started with: headless, its own profile, the size, no network.
        let calls: Vec<serde_json::Value> = std::fs::read_to_string(&log).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let args: Vec<&str> = calls[0]["args"].as_array().unwrap().iter().filter_map(|a| a.as_str()).collect();
        for expected in [
            "--headless=new",
            "--window-size=320,200",
            "--force-device-scale-factor=1",
            "--host-resolver-rules=MAP * ~NOTFOUND",
            "--proxy-server=http://127.0.0.1:9",
            "--proxy-bypass-list=<-loopback>",
        ] {
            assert!(args.contains(&expected), "{expected}: {args:?}");
        }
        assert!(args.contains(&format!("--user-data-dir={}", scratch.join("profile").display()).as_str()), "{args:?}");
        let last = args.last().unwrap();
        assert!(last.starts_with("file:///") && last.ends_with("/My%20page.html"), "{last}");
    }

    #[test]
    fn a_browser_that_hangs_is_stopped_at_the_time_limit() {
        let browser = craftcrew_testkit::fake_browser_bin().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("assets");
        let started = Instant::now();
        let err = render(
            &browser,
            &page(dir.path(), "slow"),
            &out,
            &dir.path().join("scratch"),
            Duration::from_millis(300),
            &env(&[("FAKE_BROWSER", "hang")]),
        )
        .unwrap_err();
        assert!(err.starts_with("The browser did not finish the picture in 1 s and was stopped."), "{err}");
        assert!(started.elapsed() < Duration::from_secs(20), "{:?}", started.elapsed());
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "nothing was written");
    }

    #[test]
    fn a_browser_that_fails_or_makes_no_picture_is_a_plain_error() {
        let browser = craftcrew_testkit::fake_browser_bin().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("assets");
        let req = page(dir.path(), "poster");
        let run =
            |behave: &str| render(&browser, &req, &out, &dir.path().join("scratch"), Duration::from_secs(20), &env(&[("FAKE_BROWSER", behave)]));

        let err = run("fail").unwrap_err();
        assert_eq!(err, "The browser could not render the page (exit code 1): fake-browser: cannot start the renderer");
        assert!(run("nothing").unwrap_err().starts_with("The browser finished without a picture"));
        assert!(run("garbage").unwrap_err().starts_with("The browser finished without a picture"));
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "nothing was named");
        // Another size than asked: kept, with the size it really has.
        let half = run("half").unwrap();
        assert_eq!((half.width, half.height), (320, 100));

        // No such program.
        let gone = render(&dir.path().join("no-browser"), &req, &out, &dir.path().join("scratch"), Duration::from_secs(5), &[]).unwrap_err();
        assert!(gone.contains("could not be started"), "{gone}");
    }

    /// With the Chromium browser installed on this computer: not part of `cargo test`. Run it by
    /// hand with `cargo test -p craftcrew-daemon --lib render::tests::the_installed_browser -- --ignored`.
    #[test]
    #[ignore = "starts the installed Chromium browser"]
    fn the_installed_browser_renders_a_page_at_the_size_asked_for() {
        let Some(browser) = find_browser_in(
            None,
            &candidates(std::env::home_dir().as_deref(), &std::env::var_os("PATH").unwrap_or_default(), &|n| std::env::var_os(n)),
        ) else {
            panic!("{NO_BROWSER}");
        };
        let dir = tempfile::tempdir().unwrap();
        let page = dir.path().join("card.html");
        std::fs::write(
            &page,
            "<!doctype html><style>html,body{margin:0;height:100%}div{box-sizing:border-box;width:100vw;height:100vh;border:20px solid #c00;\
             font:60px sans-serif;display:flex;align-items:center;justify-content:center}</style><div id=t>before the timer</div>\
             <script>setTimeout(()=>{document.getElementById('t').textContent='after the timer'},1500)</script>",
        )
        .unwrap();
        let req = RenderArgs { page: page.canonicalize().unwrap(), width: 1080, height: 1350, name: "card".into() };
        let made = render(&browser.path, &req, &dir.path().join("assets"), &dir.path().join("scratch"), TIMEOUT, &[]).unwrap();
        assert_eq!((made.width, made.height), (1080, 1350), "{}", browser.name);
        assert!(std::fs::read(&made.path).unwrap().starts_with(b"\x89PNG"));
        // Kept for a look: the test prints where.
        let keep = std::env::temp_dir().join("craftcrew-render-check.png");
        std::fs::copy(&made.path, &keep).unwrap();
        println!("{} rendered {}", browser.name, keep.display());
    }

    #[test]
    fn file_addresses() {
        assert_eq!(file_url(Path::new("/Users/ana/CraftCrew/sessions/s 1/poster.html")), "file:///Users/ana/CraftCrew/sessions/s%201/poster.html");
        assert_eq!(file_url(Path::new("/s/šuma#1?.html")), "file:///s/%C5%A1uma%231%3F.html");
    }

    #[test]
    fn the_named_browser_is_the_only_one_considered() {
        let dir = tempfile::tempdir().unwrap();
        let chrome = dir.path().join("chrome");
        let fake = dir.path().join("fake-browser");
        std::fs::write(&chrome, "").unwrap();
        std::fs::write(&fake, "").unwrap();
        let installed = [("Google Chrome", dir.path().join("missing")), ("Chromium", chrome.clone())];

        assert_eq!(find_browser_in(None, &installed), Some(Browser { name: "Chromium".into(), path: chrome.clone() }));
        assert_eq!(find_browser_in(Some(OsStr::new("")), &installed).map(|b| b.path), Some(chrome));
        assert_eq!(find_browser_in(Some(fake.as_os_str()), &installed), Some(Browser { name: "fake-browser".into(), path: fake }));
        // A named browser that is not there: none, the installed one is not used instead.
        assert_eq!(find_browser_in(Some(dir.path().join("gone").as_os_str()), &installed), None);
        assert_eq!(find_browser_in(None, &[]), None);
    }

    #[test]
    fn candidates_name_every_chromium_browser() {
        let all = candidates(Some(Path::new("/home/ana")), OsStr::new("/opt/bin"), &|_| Some("C:\\Programs".into()));
        for name in ["Google Chrome", "Chromium", "Microsoft Edge", "Brave"] {
            assert!(all.iter().any(|(n, _)| *n == name), "{name}: {all:?}");
        }
        assert_eq!(all.first().map(|(n, _)| *n), Some("Google Chrome"));
    }
}
