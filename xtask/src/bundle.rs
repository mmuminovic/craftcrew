//! `cargo xtask bundle`: `target/release/CraftCrew.app` — the desktop app with its icon
//! (`assets/CraftCrew.icns`, drawn in VectorCraft from `assets/icon.svg`) and the `craftcrew` CLI
//! next to it (the app starts the daemon through it).
//!
//! `--sign <identity>` signs it with a Developer ID (hardened runtime, a timestamp,
//! `assets/CraftCrew.entitlements`); `--notarize <keychain profile>` (with `--dist`) sends the app
//! and the disk image to Apple's notary service and staples the tickets, so Gatekeeper opens them
//! without a warning. The profile comes from `xcrun notarytool store-credentials`.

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
            other => return Err(format!("bundle: unknown option `{other}` (--universal, --dist, --sign <identity>, --notarize <profile>)")),
        }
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

/// `dist/CraftCrew-macos-<arch>.{zip,dmg}` and `SHA256SUMS.txt`. No version in the names: a
/// GitHub release's `releases/latest/download/<name>` link then always gets the newest one (the
/// version is in the app's Info.plist).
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

fn dist(root: &Path, app: &Path, arch: &str, options: &Options) -> Result<(), String> {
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
    // The disk image: the app and a link to /Applications to drag it onto.
    let stage = root.join("target/dmg-stage");
    if stage.exists() {
        std::fs::remove_dir_all(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
    }
    std::fs::create_dir_all(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
    let staged = stage.join("CraftCrew.app").display().to_string();
    tool("ditto", &[&app_s, &staged], "ditto (dmg stage)")?;
    std::os::unix::fs::symlink("/Applications", stage.join("Applications")).map_err(|e| format!("Applications link: {e}"))?;
    let (stage_s, dmg_s) = (stage.display().to_string(), dmg.display().to_string());
    tool("hdiutil", &["create", "-quiet", "-volname", "CraftCrew", "-srcfolder", &stage_s, "-ov", "-format", "UDZO", &dmg_s], "hdiutil create")?;
    if let Some(identity) = options.sign.as_deref().filter(|i| *i != "-") {
        tool("codesign", &["--force", "--timestamp", "--sign", identity, &dmg_s], "codesign (dmg)")?;
    }
    if let Some(profile) = &options.notarize {
        notarize(&dmg, &dmg, profile)?;
    }
    // SHA256SUMS.txt for every file in dist/.
    let mut names: Vec<String> = std::fs::read_dir(&dist)
        .map_err(|e| format!("{}: {e}", dist.display()))?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".zip") || n.ends_with(".dmg"))
        .collect();
    names.sort();
    let out =
        std::process::Command::new("shasum").args(["-a", "256"]).args(&names).current_dir(&dist).output().map_err(|e| format!("shasum: {e}"))?;
    if !out.status.success() {
        return Err(format!("shasum: {}", String::from_utf8_lossy(&out.stderr)));
    }
    std::fs::write(dist.join("SHA256SUMS.txt"), &out.stdout).map_err(|e| format!("SHA256SUMS.txt: {e}"))?;
    println!("{}\n{}\n{}", zip.display(), dmg.display(), dist.join("SHA256SUMS.txt").display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        assert_eq!(parse(&[]).unwrap(), Options::default());
        let all = |a: &[&str]| parse(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(all(&["--universal", "--dist"]).unwrap(), Options { universal: true, dist: true, ..Options::default() });
        let signed = all(&["--dist", "--sign", "Developer ID Application: Ana (TEAM123)", "--notarize", "craftcrew"]).unwrap();
        assert_eq!((signed.sign.as_deref(), signed.notarize.as_deref()), (Some("Developer ID Application: Ana (TEAM123)"), Some("craftcrew")));
        assert!(all(&["--windows"]).unwrap_err().contains("--universal, --dist"));
        assert!(all(&["--sign"]).unwrap_err().contains("--sign needs a value"));
        // Notarizing needs a real identity and the dist files.
        assert!(all(&["--dist", "--notarize", "p"]).unwrap_err().contains("--notarize needs --sign"));
        assert!(all(&["--dist", "--sign", "-", "--notarize", "p"]).is_err());
        assert!(all(&["--sign", "X", "--notarize", "p"]).is_err());
        assert_eq!(arch_label(true), "universal");
        assert!(["arm64", "x86_64"].contains(&arch_label(false)));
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
