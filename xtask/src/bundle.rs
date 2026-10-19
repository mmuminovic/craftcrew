//! `cargo xtask bundle`: `target/release/CraftCrew.app` — the desktop app with its icon
//! (`assets/CraftCrew.icns`, drawn in VectorCraft from `assets/icon.svg`) and the `craftcrew` CLI
//! next to it (the app starts the daemon through it).
//!
//! `--sign <identity>` signs it with a Developer ID (hardened runtime, a timestamp,
//! `assets/CraftCrew.entitlements`); `--notarize <keychain profile>` (with `--dist`) sends the app
//! and the disk image to Apple's notary service and staples the tickets, so Gatekeeper opens them
//! without a warning. The profile comes from `xcrun notarytool store-credentials`.
//!
//! `--windows`: `target/windows/CraftCrew/` instead — `craftcrew-app.exe` (with its icon, see
//! `apps/craftcrew-app/build.rs`), `craftcrew.exe` and a README — built for 64-bit Windows; with
//! `--dist` also `dist/CraftCrew-windows-x64.zip`. From a Mac or Linux machine it is cross-built
//! with MinGW-w64 (`brew install mingw-w64`, `apt install mingw-w64`; `rustup target add
//! x86_64-pc-windows-gnu`); on Windows with the usual toolchain.

use std::path::Path;

/// The bundle's `Info.plist`.
pub fn info_plist(version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>CraftCrew</string>
    <key>CFBundleDisplayName</key>
    <string>CraftCrew</string>
    <key>CFBundleIdentifier</key>
    <string>app.craftcrew.desktop</string>
    <key>CFBundleExecutable</key>
    <string>craftcrew-app</string>
    <key>CFBundleIconFile</key>
    <string>CraftCrew</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>{version}</string>
    <key>CFBundleVersion</key>
    <string>{version}</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSAppleEventsUsageDescription</key>
    <string>CraftCrew quits and restarts the ArtCraft apps the regular way, so they ask about unsaved changes.</string>
</dict>
</plist>
"#
    )
}

/// What `cargo xtask bundle` was asked for.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// One app for Apple silicon and Intel (`lipo`); else this Mac's architecture only.
    pub universal: bool,
    /// Also `dist/`: a `.zip` and a `.dmg` of the app, and their SHA256 sums.
    pub dist: bool,
    /// A code signing identity (`Developer ID Application: …`, its hash, or `-` for ad hoc).
    pub sign: Option<String>,
    /// A `notarytool` keychain profile: notarize and staple (needs `sign` and `dist`).
    pub notarize: Option<String>,
    /// The Windows folder (and zip) instead of the Mac app.
    pub windows: bool,
}

pub fn parse(args: &[String]) -> Result<Options, String> {
    let mut o = Options::default();
    let mut args = args.iter();
    while let Some(a) = args.next() {
        let mut value = |name: &str| args.next().filter(|v| !v.trim().is_empty()).cloned().ok_or_else(|| format!("bundle: {name} needs a value"));
        match a.as_str() {
            "--universal" => o.universal = true,
            "--dist" => o.dist = true,
            "--sign" => o.sign = Some(value("--sign")?),
            "--notarize" => o.notarize = Some(value("--notarize")?),
            "--windows" => o.windows = true,
            other => {
                return Err(format!("bundle: unknown option `{other}` (--universal, --dist, --sign <identity>, --notarize <profile>, --windows)"));
            }
        }
    }
    if o.windows && (o.universal || o.sign.is_some() || o.notarize.is_some()) {
        return Err("bundle: --windows goes only with --dist (--universal, --sign and --notarize are for the Mac app)".into());
    }
    if o.notarize.is_some() && (o.sign.as_deref().is_none_or(|s| s == "-") || !o.dist) {
        return Err("bundle: --notarize needs --sign with a Developer ID and --dist".into());
    }
    Ok(o)
}

/// The architecture in file names: `universal`, `arm64` or `x86_64`.
pub fn arch_label(universal: bool) -> &'static str {
    match (universal, std::env::consts::ARCH) {
        (true, _) => "universal",
        (false, "aarch64") => "arm64",
        (false, _) => "x86_64",
    }
}

const BINARIES: [&str; 2] = ["craftcrew-app", "craftcrew"];
const TARGETS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];

fn tool(program: &str, args: &[&str], what: &str) -> Result<(), String> {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args);
    super::run(cmd, what)
}

/// The release binaries: built for this Mac, or for both architectures and joined with `lipo`.
fn build(root: &Path, universal: bool) -> Result<std::path::PathBuf, String> {
    if !universal {
        let mut build = super::cargo()?;
        build.args(["build", "--release", "-p", "craftcrew", "-p", "craftcrew-app"]);
        super::run(build, "cargo build --release")?;
        return Ok(root.join("target/release"));
    }
    for target in TARGETS {
        let mut build = super::cargo()?;
        build.args(["build", "--release", "-p", "craftcrew", "-p", "craftcrew-app", "--target", target]);
        super::run(build, &format!("cargo build --release --target {target}"))?;
    }
    let out = root.join("target/universal");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    for bin in BINARIES {
        let parts: Vec<String> = TARGETS.iter().map(|t| root.join("target").join(t).join("release").join(bin).display().to_string()).collect();
        let joined = out.join(bin).display().to_string();
        let mut args: Vec<&str> = vec!["-create", "-output", &joined];
        args.extend(parts.iter().map(String::as_str));
        tool("lipo", &args, &format!("lipo -create {bin}"))?;
    }
    Ok(out)
}

pub fn cmd(root: &Path, options: &Options) -> Result<(), String> {
    if options.windows {
        return windows(root, options.dist);
    }
    let bins = build(root, options.universal)?;
    let app = bins.join("CraftCrew.app");
    if app.exists() {
        std::fs::remove_dir_all(&app).map_err(|e| format!("{}: {e}", app.display()))?;
    }
    let (macos, resources) = (app.join("Contents/MacOS"), app.join("Contents/Resources"));
    for dir in [&macos, &resources] {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let copy = |from: &Path, to: &Path| std::fs::copy(from, to).map(drop).map_err(|e| format!("{} → {}: {e}", from.display(), to.display()));
    for bin in BINARIES {
        copy(&bins.join(bin), &macos.join(bin))?;
    }
    copy(&root.join("assets/CraftCrew.icns"), &resources.join("CraftCrew.icns"))?;
    let plist = app.join("Contents/Info.plist");
    std::fs::write(&plist, info_plist(env!("CARGO_PKG_VERSION"))).map_err(|e| format!("{}: {e}", plist.display()))?;
    if let Some(identity) = &options.sign {
        sign(root, &app, identity)?;
    }
    println!("{}", app.display());
    if options.dist {
        dist(root, &app, arch_label(options.universal), options)?;
    } else {
        println!("Open it with `open {}`, or copy it to /Applications.", app.display());
    }
    Ok(())
}

/// Sign the binaries, then the bundle (hardened runtime, a secure timestamp, the entitlements).
fn sign(root: &Path, app: &Path, identity: &str) -> Result<(), String> {
    let entitlements = root.join("assets/CraftCrew.entitlements").display().to_string();
    let mut base = vec!["--force", "--options", "runtime", "--entitlements", entitlements.as_str(), "--sign", identity];
    if identity != "-" {
        base.push("--timestamp");
    }
    // Nested code first: the CLI, then the main executable (codesign checks what is next to it),
    // then the bundle.
    let mut targets: Vec<String> = BINARIES.iter().rev().map(|b| app.join("Contents/MacOS").join(b).display().to_string()).collect();
    targets.push(app.display().to_string());
    for target in &targets {
        let mut args = base.clone();
        args.push(target);
        tool("codesign", &args, &format!("codesign {target}"))?;
    }
    let app_s = app.display().to_string();
    tool("codesign", &["--verify", "--deep", "--strict", "--verbose=2", &app_s], "codesign --verify")
}

/// Send `file` to Apple's notary service and wait; then staple the ticket to `staple`.
fn notarize(file: &Path, staple: &Path, profile: &str) -> Result<(), String> {
    let file_s = file.display().to_string();
    eprintln!("$ xcrun notarytool submit {file_s} (waits for Apple, usually a few minutes)");
    let out = std::process::Command::new("xcrun")
        .args(["notarytool", "submit", &file_s, "--keychain-profile", profile, "--wait"])
        .output()
        .map_err(|e| format!("notarytool: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    eprint!("{text}");
    if !out.status.success() || !text.contains("status: Accepted") {
        return Err(format!(
            "notarization of {file_s} was not accepted; see why with `xcrun notarytool log <submission id> --keychain-profile {profile}`"
        ));
    }
    let staple_s = staple.display().to_string();
    tool("xcrun", &["stapler", "staple", &staple_s], &format!("stapler staple {staple_s}"))
}

/// `dist/CraftCrew-macos-<arch>.{zip,dmg}` and `SHA256SUMS.txt`. No version in the names: a
/// GitHub release's `releases/latest/download/<name>` link then always gets the newest one (the
/// version is in the app's Info.plist).
fn dist(root: &Path, app: &Path, arch: &str, options: &Options) -> Result<(), String> {
    // Before anything is made: the disk image needs it.
    no_craftcrew_disk_mounted()?;
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).map_err(|e| format!("{}: {e}", dist.display()))?;
    let stem = format!("CraftCrew-macos-{arch}");
    let (zip, dmg) = (dist.join(format!("{stem}.zip")), dist.join(format!("{stem}.dmg")));
    for old in [&zip, &dmg] {
        if old.exists() {
            std::fs::remove_file(old).map_err(|e| format!("{}: {e}", old.display()))?;
        }
    }
    // ditto keeps the bundle as macOS expects it (permissions, extended attributes).
    let (app_s, zip_s) = (app.display().to_string(), zip.display().to_string());
    tool("ditto", &["-c", "-k", "--sequesterRsrc", "--keepParent", &app_s, &zip_s], "ditto (zip)")?;
    // Notarized: the app gets its ticket, and the zip is made again with it.
    if let Some(profile) = &options.notarize {
        notarize(&zip, app, profile)?;
        std::fs::remove_file(&zip).map_err(|e| format!("{}: {e}", zip.display()))?;
        tool("ditto", &["-c", "-k", "--sequesterRsrc", "--keepParent", &app_s, &zip_s], "ditto (zip, stapled)")?;
    }
    disk_image(root, app, &dmg)?;
    let dmg_s = dmg.display().to_string();
    if let Some(identity) = options.sign.as_deref().filter(|i| *i != "-") {
        tool("codesign", &["--force", "--timestamp", "--sign", identity, &dmg_s], "codesign (dmg)")?;
    }
    if let Some(profile) = &options.notarize {
        notarize(&dmg, &dmg, profile)?;
    }
    sums(&dist)?;
    println!("{}\n{}\n{}", zip.display(), dmg.display(), dist.join("SHA256SUMS.txt").display());
    Ok(())
}

/// `SHA256SUMS.txt` for every `.zip` and `.dmg` in `dist` (the Mac and Windows ones alike).
fn sums(dist: &Path) -> Result<(), String> {
    let mut names: Vec<String> = std::fs::read_dir(dist)
        .map_err(|e| format!("{}: {e}", dist.display()))?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".zip") || n.ends_with(".dmg"))
        .collect();
    names.sort();
    let out = std::process::Command::new("shasum").args(["-a", "256"]).args(&names).current_dir(dist).output().map_err(|e| format!("shasum: {e}"))?;
    if !out.status.success() {
        return Err(format!("shasum: {}", String::from_utf8_lossy(&out.stderr)));
    }
    std::fs::write(dist.join("SHA256SUMS.txt"), &out.stdout).map_err(|e| format!("SHA256SUMS.txt: {e}"))
}

/// The Windows target a Mac or Linux machine cross-builds for.
const WINDOWS_TARGET: &str = "x86_64-pc-windows-gnu";

/// The MinGW-w64 C compiler and linker for [`WINDOWS_TARGET`].
const MINGW_GCC: &str = "x86_64-w64-mingw32-gcc";

/// What the zip holds next to the programs.
const WINDOWS_README: &str = "CraftCrew for Windows (64-bit)

1. Unzip this folder wherever you like, for example C:\\Users\\<you>\\CraftCrew. Keep
   craftcrew-app.exe and craftcrew.exe side by side: the window starts the daemon through
   craftcrew.exe.
2. Open craftcrew-app.exe. The app is not signed, so Windows SmartScreen may say it protected
   your PC: More info > Run anyway.
3. craftcrew.exe is the command line (craftcrew --help). Add this folder to PATH to type
   `craftcrew` anywhere.

The ArtCraft apps are installed from the Apps screen or with `craftcrew install <app>` (into
%USERPROFILE%\\.craftcrew\\apps). Claude Code and Codex are installed and signed in to on their own.
";

/// `target/windows/CraftCrew/` (and with `dist`, `dist/CraftCrew-windows-x64.zip`).
fn windows(root: &Path, dist: bool) -> Result<(), String> {
    let bins = if cfg!(windows) {
        let mut build = super::cargo()?;
        build.args(["build", "--release", "-p", "craftcrew", "-p", "craftcrew-app"]);
        super::run(build, "cargo build --release")?;
        root.join("target/release")
    } else {
        cross_ready()?;
        let mut build = super::cargo()?;
        build.args(["build", "--release", "-p", "craftcrew", "-p", "craftcrew-app", "--target", WINDOWS_TARGET]);
        super::run(build, &format!("cargo build --release --target {WINDOWS_TARGET}"))?;
        root.join("target").join(WINDOWS_TARGET).join("release")
    };
    let folder = root.join("target/windows/CraftCrew");
    if folder.exists() {
        std::fs::remove_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    for bin in BINARIES {
        let (from, to) = (bins.join(format!("{bin}.exe")), folder.join(format!("{bin}.exe")));
        std::fs::copy(&from, &to).map_err(|e| format!("{} → {}: {e}", from.display(), to.display()))?;
    }
    // Windows line ends, for Notepad.
    let readme = folder.join("README.txt");
    std::fs::write(&readme, WINDOWS_README.replace('\n', "\r\n")).map_err(|e| format!("{}: {e}", readme.display()))?;
    println!("{}", folder.display());
    if !dist {
        println!("Copy the folder to a Windows machine and open craftcrew-app.exe.");
        return Ok(());
    }
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).map_err(|e| format!("{}: {e}", dist.display()))?;
    let zip = dist.join("CraftCrew-windows-x64.zip");
    if zip.exists() {
        std::fs::remove_file(&zip).map_err(|e| format!("{}: {e}", zip.display()))?;
    }
    let (parent, zip_s) = (root.join("target/windows"), zip.display().to_string());
    let mut cmd = if cfg!(windows) {
        // Windows 10 and 11 come with bsdtar, which writes zips.
        let mut c = std::process::Command::new("tar");
        c.args(["-a", "-c", "-f", &zip_s, "CraftCrew"]);
        c
    } else {
        let mut c = std::process::Command::new("zip");
        c.args(["-q", "-r", "-X", &zip_s, "CraftCrew"]);
        c
    };
    cmd.current_dir(&parent);
    super::run(cmd, &format!("zip {zip_s}"))?;
    sums(&dist)?;
    println!("{}\n{}", zip.display(), dist.join("SHA256SUMS.txt").display());
    Ok(())
}

/// The Rust target and MinGW-w64 are there for a cross-build.
fn cross_ready() -> Result<(), String> {
    let installed = std::process::Command::new("rustup").args(["target", "list", "--installed"]).output().map_err(|e| format!("rustup: {e}"))?;
    if !String::from_utf8_lossy(&installed.stdout).lines().any(|l| l.trim() == WINDOWS_TARGET) {
        return Err(format!("the Rust target {WINDOWS_TARGET} is missing: `rustup target add {WINDOWS_TARGET}`"));
    }
    if std::process::Command::new(MINGW_GCC).arg("--version").output().is_err() {
        return Err(format!(
            "{MINGW_GCC} was not found: install MinGW-w64 (`brew install mingw-w64` on a Mac, `sudo apt install mingw-w64` on Ubuntu)"
        ));
    }
    Ok(())
}

/// Finder's window over the disk image: its size (the background's, in points), and where the
/// icons' centres are on it.
const WINDOW: (u32, u32) = (660, 400);
const APP_AT: (u32, u32) = (170, 180);
const APPLICATIONS_AT: (u32, u32) = (490, 180);

/// The disk image: the app and a link to /Applications to drag it onto, laid out in Finder over
/// `assets/dmg-background.tiff` (`assets/dmg-background.svg` at 1x and 2x, joined with `tiffutil
/// -cathidpicheck`), with the app's icon as the volume's. Finder lays it out in a writable copy,
/// which is then compressed. Without the layout the image is not made: Finder needs a window
/// session and Automation, and no other "CraftCrew" disk may be mounted — the copy would become
/// "CraftCrew 1", and Finder would lay out the wrong one.
fn disk_image(root: &Path, app: &Path, dmg: &Path) -> Result<(), String> {
    if cfg!(not(target_os = "macos")) {
        return Err("the DMG is made on macOS only".to_owned());
    }
    no_craftcrew_disk_mounted()?;
    let stage = root.join("target/dmg-stage");
    if stage.exists() {
        std::fs::remove_dir_all(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
    }
    let background = stage.join(".background");
    std::fs::create_dir_all(&background).map_err(|e| format!("{}: {e}", background.display()))?;
    let (app_s, staged) = (app.display().to_string(), stage.join("CraftCrew.app").display().to_string());
    tool("ditto", &[&app_s, &staged], "ditto (dmg stage)")?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("/Applications", stage.join("Applications")).map_err(|e| format!("Applications link: {e}"))?;
    let copy = |from: &str, to: &Path| std::fs::copy(root.join(from), to).map(drop).map_err(|e| format!("{from} → {}: {e}", to.display()));
    copy("assets/dmg-background.tiff", &background.join("background.tiff"))?;
    copy("assets/CraftCrew.icns", &stage.join(".VolumeIcon.icns"))?;

    let writable = root.join("target/dmg-writable.dmg");
    let (stage_s, writable_s) = (stage.display().to_string(), writable.display().to_string());
    // The files and room for the .DS_Store Finder writes.
    let size = format!("{}m", size_of(&stage) / (1024 * 1024) + 32);
    tool(
        "hdiutil",
        &["create", "-quiet", "-volname", "CraftCrew", "-srcfolder", &stage_s, "-ov", "-format", "UDRW", "-size", &size, &writable_s],
        "hdiutil create (writable)",
    )?;
    let mount = attach(&writable_s)?;
    if let Err(e) = lay_out(root, &mount) {
        let _ = detach(&mount);
        let _ = std::fs::remove_file(&writable);
        return Err(format!(
            "Finder did not lay out the disk image ({e}), so it is not made: run the build in a logged-in session, and allow your \
             terminal to control Finder (System Settings › Privacy & Security › Automation)"
        ));
    }
    // Finder's leftovers, then the volume's custom icon (from .VolumeIcon.icns).
    let events = Path::new(&mount).join(".fseventsd");
    if events.exists() {
        let _ = std::fs::remove_dir_all(&events);
    }
    let icon = tool("SetFile", &["-a", "C", &mount], "SetFile -a C (volume icon)");
    let detached = detach(&mount);
    icon?;
    detached?;
    let dmg_s = dmg.display().to_string();
    tool("hdiutil", &["convert", "-quiet", &writable_s, "-format", "UDZO", "-imagekey", "zlib-level=9", "-ov", "-o", &dmg_s], "hdiutil convert")?;
    std::fs::remove_file(&writable).map_err(|e| format!("{}: {e}", writable.display()))
}

/// No other "CraftCrew" disk is mounted (see [`disk_image`]).
fn no_craftcrew_disk_mounted() -> Result<(), String> {
    let mounted = mounted_volumes(Path::new("/Volumes"), "CraftCrew");
    if !mounted.is_empty() {
        let list = mounted.iter().map(|v| format!("\"{v}\"")).collect::<Vec<_>>().join(", ");
        let detach = mounted.iter().map(|v| format!("hdiutil detach \"{v}\"")).collect::<Vec<_>>().join("; ");
        return Err(format!(
            "eject the CraftCrew disk images that are open first ({list}): with one mounted, the new image mounts as \"CraftCrew 1\" \
             and Finder lays out the wrong disk. In Finder press ⌘E on each, or run: {detach}"
        ));
    }
    Ok(())
}

/// The volumes in `volumes` named `name` or `name N` (`CraftCrew`, `CraftCrew 1`, …), as paths.
fn mounted_volumes(volumes: &Path, name: &str) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(volumes)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|v| v == name || v.strip_prefix(name).and_then(|rest| rest.strip_prefix(' ')).is_some_and(|n| n.parse::<u32>().is_ok()))
                .map(|v| volumes.join(v).display().to_string())
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

/// Bytes of the files under `dir` (links not followed).
fn size_of(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| match e.file_type() {
                    Ok(t) if t.is_dir() => size_of(&e.path()),
                    Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
                    _ => 0,
                })
                .sum()
        })
        .unwrap_or(0)
}

/// Mount `image` where Finder sees it; its mount point.
fn attach(image: &str) -> Result<String, String> {
    eprintln!("$ hdiutil attach {image}");
    let out = std::process::Command::new("hdiutil")
        .args(["attach", "-readwrite", "-noverify", "-noautoopen", image])
        .output()
        .map_err(|e| format!("hdiutil attach: {e}"))?;
    if !out.status.success() {
        return Err(format!("hdiutil attach: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    // The last column of the volume's line: `/dev/disk4s1  Apple_HFS  /Volumes/CraftCrew`.
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split('\t').next_back())
        .map(str::trim)
        .find(|p| p.starts_with("/Volumes/"))
        .map(str::to_owned)
        .ok_or_else(|| format!("hdiutil attach: no mount point in {:?}", String::from_utf8_lossy(&out.stdout)))
}

/// Unmount; Finder or Spotlight may still hold the volume for a moment.
fn detach(mount: &str) -> Result<(), String> {
    for attempt in 0..5 {
        let ok = std::process::Command::new("hdiutil").args(["detach", "-quiet", mount]).status().is_ok_and(|s| s.success());
        if ok {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_secs(1 + attempt));
    }
    tool("hdiutil", &["detach", "-force", mount], &format!("hdiutil detach -force {mount}"))
}

/// Finder lays the mounted volume out (`layout_script`) and writes its .DS_Store.
fn lay_out(root: &Path, mount: &str) -> Result<(), String> {
    let script = root.join("target/dmg-layout.applescript");
    std::fs::write(&script, layout_script()).map_err(|e| format!("{}: {e}", script.display()))?;
    let script_s = script.display().to_string();
    tool("osascript", &[&script_s, mount], "osascript (Finder layout)")?;
    // Finder writes .DS_Store a moment after the window closes.
    let store = Path::new(mount).join(".DS_Store");
    for _ in 0..20 {
        if store.is_file() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    Err("Finder wrote no .DS_Store".into())
}

/// AppleScript for Finder: an icon view without toolbar and status bar, `WINDOW` big, over the
/// background, with the app and the Applications link at `APP_AT` and `APPLICATIONS_AT`. The
/// mount point is its argument.
fn layout_script() -> String {
    let (w, h) = WINDOW;
    let ((ax, ay), (bx, by)) = (APP_AT, APPLICATIONS_AT);
    // The window's bounds include its title bar.
    let (left, top) = (200, 120);
    let (right, bottom) = (left + w, top + h + 28);
    format!(
        r#"on run argv
    set mountPoint to (POSIX file (item 1 of argv)) as alias
    tell application "Finder"
        set theDisk to item mountPoint
        open theDisk
        set theWindow to container window of theDisk
        set current view of theWindow to icon view
        set toolbar visible of theWindow to false
        set statusbar visible of theWindow to false
        set bounds of theWindow to {{{left}, {top}, {right}, {bottom}}}
        set viewOptions to icon view options of theWindow
        set arrangement of viewOptions to not arranged
        set icon size of viewOptions to 128
        set text size of viewOptions to 13
        set background picture of viewOptions to file ".background:background.tiff" of theDisk
        set position of item "CraftCrew.app" of theDisk to {{{ax}, {ay}}}
        set position of item "Applications" of theDisk to {{{bx}, {by}}}
        close theWindow
        open theDisk
        delay 1
        close container window of theDisk
    end tell
end run
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finder_layout() {
        let script = layout_script();
        assert!(script.contains("set bounds of theWindow to {200, 120, 860, 548}"), "{script}");
        assert!(script.contains(r#"position of item "CraftCrew.app" of theDisk to {170, 180}"#), "{script}");
        assert!(script.contains(r#"position of item "Applications" of theDisk to {490, 180}"#), "{script}");
        assert!(script.contains(r#"file ".background:background.tiff" of theDisk"#), "{script}");
    }

    #[test]
    fn options() {
        assert_eq!(parse(&[]).unwrap(), Options::default());
        let all = |a: &[&str]| parse(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(all(&["--universal", "--dist"]).unwrap(), Options { universal: true, dist: true, ..Options::default() });
        let signed = all(&["--dist", "--sign", "Developer ID Application: Ana (TEAM123)", "--notarize", "craftcrew"]).unwrap();
        assert_eq!((signed.sign.as_deref(), signed.notarize.as_deref()), (Some("Developer ID Application: Ana (TEAM123)"), Some("craftcrew")));
        assert!(all(&["--linux"]).unwrap_err().contains("--universal, --dist"));
        assert_eq!(all(&["--windows", "--dist"]).unwrap(), Options { windows: true, dist: true, ..Options::default() });
        assert!(all(&["--windows", "--universal"]).unwrap_err().contains("--windows goes only with --dist"));
        assert!(all(&["--windows", "--sign", "-"]).is_err());
        assert!(all(&["--sign"]).unwrap_err().contains("--sign needs a value"));
        // Notarizing needs a real identity and the dist files.
        assert!(all(&["--dist", "--notarize", "p"]).unwrap_err().contains("--notarize needs --sign"));
        assert!(all(&["--dist", "--sign", "-", "--notarize", "p"]).is_err());
        assert!(all(&["--sign", "X", "--notarize", "p"]).is_err());
        assert_eq!(arch_label(true), "universal");
        assert!(["arm64", "x86_64"].contains(&arch_label(false)));
    }

    #[test]
    fn mounted_craftcrew_disks_are_found() {
        let dir = tempfile::tempdir().unwrap();
        for v in ["CraftCrew", "CraftCrew 1", "CraftCrew 12", "CraftCrewTest", "CraftCrew copy", "Macintosh HD"] {
            std::fs::create_dir(dir.path().join(v)).unwrap();
        }
        let found = mounted_volumes(dir.path(), "CraftCrew");
        let names: Vec<String> = found.iter().map(|p| Path::new(p).file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(names, ["CraftCrew", "CraftCrew 1", "CraftCrew 12"]);
        assert!(mounted_volumes(&dir.path().join("none"), "CraftCrew").is_empty());
    }

    #[test]
    fn the_plist_names_the_app_and_its_icon() {
        let plist = info_plist("1.2.3");
        for part in [
            "<key>CFBundleExecutable</key>\n    <string>craftcrew-app</string>",
            "<key>CFBundleIconFile</key>\n    <string>CraftCrew</string>",
            "<key>CFBundleShortVersionString</key>\n    <string>1.2.3</string>",
        ] {
            assert!(plist.contains(part), "{part} in {plist}");
        }
    }
}
