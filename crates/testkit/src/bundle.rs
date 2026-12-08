//! Fake `.app` bundles for discovery, launch and install tests: the real layout and
//! `Info.plist` keys (`docs/APPS.md` › Packages and releases), with `fake-craft` as the
//! executable.

use std::path::{Path, PathBuf};
use std::process::Command;

use craftcrew_proto::CraftApp;

use crate::TestkitError;
use crate::spawn::fake_craft_bin;

/// Make `<dir>/<App>.app` with `Contents/Info.plist` and `Contents/MacOS/<App>`, a symlink to
/// `fake-craft`. Started under that name it plays `app` at `version` (read from the plist), so
/// `<App>.app/Contents/MacOS/<App> --control <port>` behaves like the real app and `ps` shows the
/// bundle's executable. Returns the bundle path.
///
/// Made again with another version over an existing bundle, it stands for an update: a running
/// fake keeps its old version until it is started again.
pub fn make_fake_app_bundle(dir: &Path, app: CraftApp, version: &str) -> Result<PathBuf, TestkitError> {
    let bin = fake_craft_bin()?;
    let name = app.display_name();
    let bundle = dir.join(format!("{name}.app"));
    let macos = bundle.join("Contents").join("MacOS");
    let io = |path: &Path| {
        let path = path.to_owned();
        move |source| TestkitError::Io { path, source }
    };
    std::fs::create_dir_all(&macos).map_err(io(&macos))?;

    let plist = bundle.join("Contents").join("Info.plist");
    std::fs::write(&plist, info_plist(app, version)).map_err(io(&plist))?;

    let exe = macos.join(name);
    if std::fs::symlink_metadata(&exe).is_err() {
        std::os::unix::fs::symlink(&bin, &exe).map_err(io(&exe))?;
    }
    Ok(bundle)
}

/// Make a portable install of `app` at `version` in `<home>/apps` (`home` is `CRAFTCREW_HOME`), laid
/// out as CraftCrew unpacks one on Linux (`docs/APPS.md` › Portable installs):
/// `<home>/apps/<app>/<version>/bin/<app>` (a symlink to `fake-craft`, which then plays `app` at
/// the manifest's version), `bin/<app>-cli` (another link to it), `craftcrew-install.json`, and
/// `<home>/apps/<app>/current` naming `version`. Returns the install's root.
pub fn make_fake_portable_install(home: &Path, app: CraftApp, version: &str) -> Result<PathBuf, TestkitError> {
    let bin = fake_craft_bin()?;
    let io = |path: &Path| {
        let path = path.to_owned();
        move |source| TestkitError::Io { path, source }
    };
    let dir = home.join("apps").join(app.as_str());
    let root = dir.join(version);
    let bin_dir = root.join("bin");
    std::fs::create_dir_all(&bin_dir).map_err(io(&bin_dir))?;
    let manifest = serde_json::json!({
        "app": app.as_str(),
        "version": version,
        "source": "release",
        "asset": format!("{app}-{version}-linux-x86_64.tar.gz"),
        "sha256": "0".repeat(64),
        "installed_at": 0,
    });
    let file = root.join("craftcrew-install.json");
    std::fs::write(&file, format!("{manifest:#}\n")).map_err(io(&file))?;
    for name in [app.as_str().to_owned(), format!("{app}-cli")] {
        let exe = bin_dir.join(name);
        if std::fs::symlink_metadata(&exe).is_err() {
            std::os::unix::fs::symlink(&bin, &exe).map_err(io(&exe))?;
        }
    }
    let current = dir.join("current");
    std::fs::write(&current, format!("{version}\n")).map_err(io(&current))?;
    Ok(root)
}

/// A stand-in for `cargo` in `dir` (`fake-cargo`, or `fake-cargo-failing` with `fail`): it answers
/// `--version`, and for `build … -p <name> …` puts `fake-craft` as `$CARGO_TARGET_DIR/release/<name>`
/// for each package, printing a few lines. Failing, it prints 30 numbered error lines and exits
/// 101. Nothing is compiled.
pub fn fake_cargo(dir: &Path, fail: bool) -> Result<PathBuf, TestkitError> {
    let bin = fake_craft_bin()?;
    let build = if fail {
        "i=1; while [ $i -le 30 ]; do echo \"error: line $i\" >&2; i=$((i+1)); done; exit 101".to_owned()
    } else {
        format!(
            "out=\"$CARGO_TARGET_DIR/release\"; mkdir -p \"$out\"; next=0\n\
             for a in \"$@\"; do if [ $next = 1 ]; then ln -sf {bin} \"$out/$a\"; echo \"   Compiling $a (fake)\"; next=0; fi; [ \"$a\" = -p ] && next=1; done\n\
             echo \"    Finished release (fake)\"",
            bin = sh_quote(&bin.to_string_lossy())
        )
    };
    let script = format!("#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'cargo 1.99.0 (fake)'; exit 0; fi\n{build}\n");
    write_script(&dir.join(if fail { "fake-cargo-failing" } else { "fake-cargo" }), &script)
}

/// A git repository at `dir` with one commit tagged with each of `tags`, for builds from source
/// without the network (`git init`, a `README`, `git tag`). Returns its path, usable as a repo URL.
pub fn make_fake_git_repo(dir: &Path, tags: &[&str]) -> Result<PathBuf, TestkitError> {
    std::fs::create_dir_all(dir).map_err(|source| TestkitError::Io { path: dir.to_owned(), source })?;
    let git = |args: &[&str]| -> Result<(), TestkitError> {
        let out = Command::new("git")
            .args(["-c", "user.name=CraftCrew test", "-c", "user.email=test@example.invalid", "-c", "init.defaultBranch=main"])
            .args(args)
            .current_dir(dir)
            .output()
            .map_err(|e| TestkitError::Build(format!("git: {e}")))?;
        if out.status.success() { Ok(()) } else { Err(TestkitError::Build(format!("git {args:?}: {}", String::from_utf8_lossy(&out.stderr).trim()))) }
    };
    git(&["init", "-q"])?;
    let readme = dir.join("README");
    std::fs::write(&readme, "a fake app's source\n").map_err(|source| TestkitError::Io { path: readme, source })?;
    git(&["add", "README"])?;
    git(&["commit", "-q", "-m", "fake source"])?;
    for tag in tags {
        git(&["tag", tag])?;
    }
    Ok(dir.to_owned())
}

/// Give a fake bundle its own `engine.commands` (instead of the app's fixture) from the next
/// start on.
pub fn set_fake_bundle_commands(bundle: &Path, commands: &[serde_json::Value]) -> Result<(), TestkitError> {
    let dir = bundle.join("Contents").join("Resources");
    let file = dir.join(crate::fake_craft::FAKE_COMMANDS_FILE);
    let io = |path: &Path| {
        let path = path.to_owned();
        move |source| TestkitError::Io { path, source }
    };
    std::fs::create_dir_all(&dir).map_err(io(&dir))?;
    let text = serde_json::to_string_pretty(commands).map_err(|e| TestkitError::Io { path: file.clone(), source: e.into() })?;
    std::fs::write(&file, text).map_err(io(&file))
}

/// A stand-in for `osascript` in `dir`: appends its arguments to `dir/osascript.log` and, for
/// a script that names an application by path (`tell application "/…/X.app" to quit`), sends
/// SIGTERM to the processes started from that bundle, as a real app quitting would end. It
/// matches the exact bundle path, so it never touches a real app.
pub fn fake_osascript(dir: &Path) -> Result<PathBuf, TestkitError> {
    let log = dir.join("osascript.log");
    let script = format!(
        r#"#!/bin/sh
echo "$*" >> {log}
bundle=$(printf '%s\n' "$@" | sed -n 's/.*tell application "\([^"]*\)".*/\1/p' | head -1)
if [ -n "$bundle" ]; then
  pids=$(ps -axww -o pid=,command= | grep -F "$bundle/Contents/MacOS/" | grep -v grep | awk '{{print $1}}')
  echo "kill: $pids" >> {log}
  [ -n "$pids" ] && kill $pids 2>> {log}
fi
exit 0
"#,
        log = sh_quote(&log.to_string_lossy())
    );
    write_script(&dir.join("fake-osascript"), &script)
}

/// A stand-in for `launchctl` in `dir`: appends its arguments to `dir/launchctl.log` and does
/// nothing else, so tests never change the user's session environment.
pub fn fake_launchctl(dir: &Path) -> Result<PathBuf, TestkitError> {
    let log = dir.join("launchctl.log");
    let script = format!("#!/bin/sh\necho \"$*\" >> {}\nexit 0\n", sh_quote(&log.to_string_lossy()));
    write_script(&dir.join("fake-launchctl"), &script)
}

/// A `curl` in `dir` that appends its arguments to `dir/curl.log` and runs `/usr/bin/curl`: tests
/// see how often CraftCrew asked (with `file://` URLs, never the network).
pub fn fake_curl(dir: &Path) -> Result<PathBuf, TestkitError> {
    let log = dir.join("curl.log");
    let script = format!("#!/bin/sh\necho \"$*\" >> {}\nexec /usr/bin/curl \"$@\"\n", sh_quote(&log.to_string_lossy()));
    write_script(&dir.join("fake-curl"), &script)
}

/// An `afconvert` in `dir` that appends its arguments to `dir/afconvert.log` and copies its input
/// to its output (`afconvert -f WAVE -d LEI16 <in> <out>`): no real conversion, tests compare bytes.
pub fn fake_afconvert(dir: &Path) -> Result<PathBuf, TestkitError> {
    let log = dir.join("afconvert.log");
    let script = format!("#!/bin/sh\necho \"$*\" >> {}\ncp \"$5\" \"$6\"\n", sh_quote(&log.to_string_lossy()));
    write_script(&dir.join("fake-afconvert"), &script)
}

/// An `afplay` in `dir` that appends `<pid> <file>` to `dir/afplay.log` and then sleeps 5 s, like
/// a short sound playing (it never makes a sound).
pub fn fake_afplay(dir: &Path) -> Result<PathBuf, TestkitError> {
    let log = dir.join("afplay.log");
    let script = format!("#!/bin/sh\necho \"$$ $*\" >> {}\nexec /bin/sleep 5\n", sh_quote(&log.to_string_lossy()));
    write_script(&dir.join("fake-afplay"), &script)
}

/// A stand-in for `ffmpeg` in `dir` (`dir/ffmpeg`), so a test of media work needs no ffmpeg:
///
/// - every run appends its arguments to `dir/ffmpeg.log`, one line for each run, a tab after each
///   argument ([`crate::media::media_calls`] reads it);
/// - `-version` answers with a version line;
/// - the last argument is the output: a fixture of its kind is copied there (`.png`, `.jpg` /
///   `.jpeg`, `.webp`: the picture; `.wav`: the tone; `.mp4` / `.mov` / `.m4v`: the clip, see
///   [`crate::media`]); another extension gets an empty file; `-` or an option: nothing is written;
/// - as the real one, it fails (exit 1) when an input after `-i` is not there, when the output's
///   folder is not there, and when the output exists and `-y` was not given;
/// - `dir/ffmpeg.fail` ([`crate::media::fail_next`]) makes the next run fail with that text.
///
/// It does not look at filters, codecs or times: the output is always the whole fixture.
pub fn fake_ffmpeg(dir: &Path) -> Result<PathBuf, TestkitError> {
    let script = format!(
        r#"#!/bin/sh
# Stand-in ffmpeg (craftcrew-testkit): records its arguments, copies a fixture to its output.
dir={dir}
fixtures={fixtures}
{{ for a in "$@"; do printf '%s\t' "$a"; done; printf '\n'; }} >> "$dir/ffmpeg.log"
case "$1" in -version|--version) echo "ffmpeg version 7.1-craftcrew-fake Copyright (c) the FFmpeg developers"; exit 0 ;; esac
if [ -f "$dir/ffmpeg.fail" ]; then cat "$dir/ffmpeg.fail" >&2; echo >&2; rm -f "$dir/ffmpeg.fail"; exit 1; fi
out=""; yes=0; prev=""; lavfi=0
for a in "$@"; do [ "$a" = "lavfi" ] && lavfi=1; done
for a in "$@"; do
  [ "$a" = "-y" ] && yes=1
  if [ "$prev" = "-i" ] && [ "$lavfi" -eq 0 ] && [ ! -e "$a" ]; then
    echo "Error opening input file $a: No such file or directory" >&2; exit 1
  fi
  prev="$a"; out="$a"
done
case "$out" in -*|"") exit 0 ;; esac
if [ -e "$out" ] && [ "$yes" -eq 0 ]; then echo "File '$out' already exists. Exiting." >&2; exit 1; fi
case "$out" in
  *.png) src=image.png ;;
  *.jpg|*.jpeg) src=image.jpg ;;
  *.webp) src=image.webp ;;
  *.wav) src=tone.wav ;;
  *.mp4|*.mov|*.m4v) src=clip.mp4 ;;
  *) src="" ;;
esac
if [ -z "$src" ]; then
  ( : > "$out" ) 2>/dev/null || {{ echo "Error opening output file $out: No such file or directory" >&2; exit 1; }}
  exit 0
fi
/bin/cp -f "$fixtures/$src" "$out" 2>/dev/null || {{ echo "Error opening output file $out: No such file or directory" >&2; exit 1; }}
exit 0
"#,
        dir = sh_quote(&dir.to_string_lossy()),
        fixtures = sh_quote(&crate::media::media_fixtures_dir().to_string_lossy()),
    );
    write_script(&dir.join("ffmpeg"), &script)
}

/// A stand-in for `ffprobe` in `dir` (`dir/ffprobe`):
///
/// - every run appends its arguments to `dir/ffprobe.log`, like [`fake_ffmpeg`];
/// - `-version` answers with a version line;
/// - the last argument is the file asked about. It must be there; the answer is what the real
///   `ffprobe -print_format json -show_format -show_streams` says about the fixture of that kind
///   (`fixtures/media/probe/`), with the file's own path as `format.filename`. It always answers
///   in that JSON, whatever format was asked for, and never reads the file itself;
/// - `dir/ffprobe.out`, when there, is printed instead (an answer of the test's own; it stays);
/// - `dir/ffprobe.fail` ([`crate::media::fail_next`]) makes the next run fail with that text.
pub fn fake_ffprobe(dir: &Path) -> Result<PathBuf, TestkitError> {
    let script = format!(
        r#"#!/bin/sh
# Stand-in ffprobe (craftcrew-testkit): records its arguments, answers with a fixture's data.
dir={dir}
fixtures={fixtures}
{{ for a in "$@"; do printf '%s\t' "$a"; done; printf '\n'; }} >> "$dir/ffprobe.log"
case "$1" in -version|--version) echo "ffprobe version 7.1-craftcrew-fake Copyright (c) the FFmpeg developers"; exit 0 ;; esac
if [ -f "$dir/ffprobe.fail" ]; then cat "$dir/ffprobe.fail" >&2; echo >&2; rm -f "$dir/ffprobe.fail"; exit 1; fi
if [ -f "$dir/ffprobe.out" ]; then cat "$dir/ffprobe.out"; exit 0; fi
in=""
for a in "$@"; do in="$a"; done
if [ ! -e "$in" ]; then echo "$in: No such file or directory" >&2; exit 1; fi
case "$in" in
  *.png) src=image.png ;;
  *.jpg|*.jpeg) src=image.jpg ;;
  *.webp) src=image.webp ;;
  *.wav) src=tone.wav ;;
  *.mp4|*.mov|*.m4v) src=clip.mp4 ;;
  *) echo "$in: Invalid data found when processing input" >&2; exit 1 ;;
esac
while IFS= read -r line; do
  case "$line" in
    *@FILE@*) printf '%s%s%s\n' "${{line%%@FILE@*}}" "$in" "${{line#*@FILE@}}" ;;
    *) printf '%s\n' "$line" ;;
  esac
done < "$fixtures/probe/$src.json"
exit 0
"#,
        dir = sh_quote(&dir.to_string_lossy()),
        fixtures = sh_quote(&crate::media::media_fixtures_dir().to_string_lossy()),
    );
    write_script(&dir.join("ffprobe"), &script)
}

/// A stand-in for macOS' `codesign` in `dir` (`dir/fake-codesign`), for CraftCrew's own update
/// (`CRAFTCREW_CODESIGN`): an app is "signed" by the team named in its
/// `Contents/_CodeSignature/team` ([`sign_fake_app`]). It appends its arguments to
/// `dir/codesign.log` and answers the two calls the update makes, as the real one does:
///
/// - `-dv --verbose=2 <app>`: `TeamIdentifier=<team>` on stderr; without the file, "code object is
///   not signed at all" and exit 1;
/// - `--verify --deep --strict <app>`: exit 0 for a signed app; exit 1 for one that is not signed,
///   or whose `Contents/_CodeSignature/broken` exists (a signature that no longer matches).
pub fn fake_codesign(dir: &Path) -> Result<PathBuf, TestkitError> {
    let script = format!(
        r#"#!/bin/sh
# Stand-in codesign (craftcrew-testkit): an app's team is the text of Contents/_CodeSignature/team.
echo "$*" >> {log}
app=""
for a in "$@"; do app="$a"; done
sig="$app/Contents/_CodeSignature"
if [ ! -f "$sig/team" ]; then echo "$app: code object is not signed at all" >&2; exit 1; fi
case "$1" in
  --verify)
    if [ -e "$sig/broken" ]; then echo "$app: invalid signature (code or signature have been modified)" >&2; exit 1; fi
    exit 0 ;;
  *)
    echo "Executable=$app/Contents/MacOS/craftcrew-app" >&2
    echo "Identifier=com.craftcrew.app" >&2
    echo "TeamIdentifier=$(cat "$sig/team")" >&2
    exit 0 ;;
esac
"#,
        log = sh_quote(&dir.join("codesign.log").to_string_lossy()),
    );
    write_script(&dir.join("fake-codesign"), &script)
}

/// The app at `app` is "signed" by `team` for [`fake_codesign`] (`broken`: its signature no longer
/// verifies).
pub fn sign_fake_app(app: &Path, team: &str, broken: bool) -> Result<(), TestkitError> {
    let sig = app.join("Contents/_CodeSignature");
    let io = |path: &Path| {
        let path = path.to_owned();
        move |source| TestkitError::Io { path, source }
    };
    std::fs::create_dir_all(&sig).map_err(io(&sig))?;
    std::fs::write(sig.join("team"), team).map_err(io(&sig.join("team")))?;
    if broken {
        std::fs::write(sig.join("broken"), "").map_err(io(&sig.join("broken")))?;
    }
    Ok(())
}

fn write_script(path: &Path, text: &str) -> Result<PathBuf, TestkitError> {
    use std::os::unix::fs::PermissionsExt;
    let io = |source| TestkitError::Io { path: path.to_owned(), source };
    std::fs::write(path, text).map_err(io)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
    Ok(path.to_owned())
}

/// `'…'` for /bin/sh.
fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// The keys the real bundles have (`<app>/packaging/macos/Info.plist.in`).
fn info_plist(app: CraftApp, version: &str) -> String {
    let name = app.display_name();
    let version = xml_escape(version);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleName</key>
	<string>{name}</string>
	<key>CFBundleDisplayName</key>
	<string>{name}</string>
	<key>CFBundleExecutable</key>
	<string>{name}</string>
	<key>CFBundleIdentifier</key>
	<string>ai.storyteller.{id}</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>{version}</string>
	<key>CFBundleVersion</key>
	<string>{version}</string>
	<key>LSMinimumSystemVersion</key>
	<string>11.0</string>
</dict>
</plist>
"#,
        id = app.as_str()
    )
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaping() {
        assert_eq!(xml_escape("1.0<rc&1>"), "1.0&lt;rc&amp;1&gt;");
        assert_eq!(sh_quote("/a b/it's"), r"'/a b/it'\''s'");
    }

    #[test]
    fn fake_launchctl_only_records() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = fake_launchctl(tmp.path()).unwrap();
        let out = std::process::Command::new(&bin).args(["setenv", "X_CONTROL_PORT", "1"]).output().unwrap();
        assert!(out.status.success());
        assert_eq!(std::fs::read_to_string(tmp.path().join("launchctl.log")).unwrap(), "setenv X_CONTROL_PORT 1\n");
    }

    #[test]
    fn plist_has_the_real_keys() {
        let p = info_plist(CraftApp::EffectCraft, "0.8.0");
        for needle in [
            "<key>CFBundleExecutable</key>\n\t<string>EffectCraft</string>",
            "<string>ai.storyteller.effectcraft</string>",
            "<key>CFBundleShortVersionString</key>\n\t<string>0.8.0</string>",
        ] {
            assert!(p.contains(needle), "{needle}");
        }
    }
}
