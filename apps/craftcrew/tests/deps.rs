// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;

use common::Sandbox;
use craftcrew_proto::deps::{DepId, DepState, DepStatus};
use craftcrew_proto::ipc::DoctorReport;
use craftcrew_testkit::fake_media::{FfmpegBuild, fake_ffmpeg, fake_program, fake_python};

/// `craftcrew args` with `env` laid over the sandbox's; the first call starts the daemon, which
/// keeps that environment.
fn run(s: &Sandbox, args: &[&str], env: &[(&str, &Path)]) -> (bool, String, String) {
    let out = s.command(args).envs(env.iter().map(|(k, v)| (*k, v.as_os_str()))).output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
}

fn rows(json: &str) -> Vec<DepStatus> {
    serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}: {json}"))
}

fn row(rows: &[DepStatus], id: DepId) -> &DepStatus {
    rows.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no {id} row"))
}

#[test]
fn fake_programs_read_as_what_they_can_do() {
    let s = Sandbox::new();
    let bin = s.tmp.path().join("media-bin");
    let ffmpeg = fake_ffmpeg(&bin, "9.1", FfmpegBuild::Plain).unwrap();
    let python = fake_python(&bin, "python3", "3.9.6").unwrap();
    let env = [("CRAFTCREW_FFMPEG", ffmpeg.as_path()), ("CRAFTCREW_PYTHON", python.as_path())];

    // Homebrew's plain build and the system's old Python: found, and not usable.
    let (ok, out, err) = run(&s, &["deps", "check", "--json"], &env);
    assert!(!ok, "required rows are not usable: exit 1");
    assert!(err.contains("the media tools cannot run without: ffmpeg, python, ffmpeg-skill"), "{err}");
    let found = rows(&out);
    let plain = row(&found, DepId::Ffmpeg);
    assert_eq!((plain.state, plain.version.as_deref(), plain.path.as_deref()), (DepState::Incomplete, Some("9.1"), ffmpeg.to_str()));
    assert_eq!(plain.lacking, ["drawtext", "subtitles", "vidstabdetect", "vidstabtransform"]);
    assert!(plain.problem.as_deref().unwrap().contains("drawtext, subtitles, vidstabdetect"), "{plain:?}");
    let old = row(&found, DepId::Python);
    assert_eq!((old.state, old.version.as_deref()), (DepState::TooOld, Some("3.9.6")));
    assert_eq!(found.iter().map(|r| r.id).collect::<Vec<_>>().first(), Some(&DepId::Ffmpeg), "registry order");

    // The table says the same, with what to do.
    let (_, text, _) = run(&s, &["deps"], &[]);
    assert!(text.contains("FFmpeg (full build)             ✗ 9.1 (incomplete)  "), "{text}");
    assert!(text.contains("this build has no drawtext, subtitles, vidstabdetect, vidstabtransform"), "{text}");
    assert!(text.contains("Python                          ✗ 3.9.6 (too old)  "), "{text}");
    assert!(text.contains("Speech model                    – missing · optional\n"), "{text}");

    // The full build and a new Python in the same places: `deps check` looks again.
    fake_ffmpeg(&bin, "9.1", FfmpegBuild::Full).unwrap();
    fake_python(&bin, "python3", "3.12.4").unwrap();
    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg", "python", "--json"], &[]);
    let found = rows(&out);
    assert_eq!(found.len(), 2, "only the rows named");
    let full = row(&found, DepId::Ffmpeg);
    assert_eq!((full.state, full.lacking.len(), full.recipe.is_none(), full.problem.is_none()), (DepState::Ok, 0, true, true));
    assert_eq!((row(&found, DepId::Python).state, row(&found, DepId::Python).version.as_deref()), (DepState::Ok, Some("3.12.4")));

    // FFmpeg 5.1 (Debian 12) is refused whatever it was built with.
    fake_ffmpeg(&bin, "5.1.6-0+deb12u1", FfmpegBuild::Full).unwrap();
    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg", "--json"], &[]);
    let found = rows(&out);
    let old = row(&found, DepId::Ffmpeg);
    assert_eq!((old.state, old.version.as_deref()), (DepState::TooOld, Some("5.1.6-0+deb12u1")));
    assert!(old.problem.as_deref().unwrap().contains("older than 6.1"));

    let (ok, _, err) = run(&s, &["deps", "check", "imagemagick"], &[]);
    assert!(!ok && err.contains("unknown dependency \"imagemagick\""), "{err}");
}

#[test]
fn a_daemon_with_a_dock_path_finds_the_keg_only_build() {
    let s = Sandbox::new();
    // A Homebrew prefix: the plain `ffmpeg` in its `bin`, `ffmpeg-full` keg-only under `opt`.
    let prefix = s.tmp.path().join("homebrew");
    let brew = fake_program(&prefix.join("bin"), "brew", "echo 'Homebrew 7.0.20'").unwrap();
    fake_ffmpeg(&prefix.join("bin"), "9.1", FfmpegBuild::Plain).unwrap();
    let full = fake_ffmpeg(&prefix.join("opt/ffmpeg-full/bin"), "9.1", FfmpegBuild::Full).unwrap();
    // What a daemon started from the Dock has: no Homebrew folder at all on PATH.
    let env = [("PATH", Path::new("/usr/bin:/bin")), ("CRAFTCREW_BREW", brew.as_path())];
    let (_, out, err) = run(&s, &["deps", "check", "ffmpeg", "homebrew", "--deep", "--json"], &env);
    let found = rows(&out);
    let ffmpeg = row(&found, DepId::Ffmpeg);
    assert_eq!((ffmpeg.state, ffmpeg.path.as_deref()), (DepState::Ok, full.to_str()), "{err}");
    let homebrew = row(&found, DepId::Homebrew);
    assert_eq!((homebrew.state, homebrew.version.as_deref(), homebrew.deep), (DepState::Ok, Some("7.0.20"), true));
}

#[test]
fn doctor_has_a_media_tools_part() {
    let s = Sandbox::new();
    let bin = s.tmp.path().join("media-bin");
    let ffmpeg = fake_ffmpeg(&bin, "9.1", FfmpegBuild::Full).unwrap();
    let env = [("CRAFTCREW_FFMPEG", ffmpeg.as_path())];
    let (_, out, _) = run(&s, &["doctor", "--json"], &env);
    let report: DoctorReport = serde_json::from_str(&out).unwrap();
    assert_eq!(
        report.deps.iter().map(|r| r.id).collect::<Vec<_>>(),
        DepId::ALL.iter().copied().filter(|id| cfg!(target_os = "macos") || *id != DepId::Homebrew).collect::<Vec<_>>()
    );
    assert_eq!(row(&report.deps, DepId::Ffmpeg).state, DepState::Ok);
    assert_eq!(row(&report.deps, DepId::Python).state, DepState::Missing, "nothing of this machine is searched in a test");
    assert_eq!(
        row(&report.deps, DepId::FfmpegSkill).recipe.as_ref().unwrap().command.as_deref(),
        Some("https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz")
    );

    let (_, text, _) = run(&s, &["doctor"], &[]);
    let media = text.split("\nMedia tools\n").nth(1).unwrap_or_else(|| panic!("no Media tools part: {text}"));
    assert!(media.starts_with("  FFmpeg (full build)             ✓ 9.1  "), "{text}");
    assert!(media.contains("  Python                          ✗ missing\n"), "{text}");
    assert!(text.find("\nNarrator\n").unwrap() < text.find("\nMedia tools\n").unwrap());
    assert!(text.find("\nMedia tools\n").unwrap() < text.find("\nUpdates\n").unwrap());
}
