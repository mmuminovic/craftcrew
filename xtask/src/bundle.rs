//! `cargo xtask bundle`: `target/release/CraftCrew.app` — the desktop app with its icon
//! (`assets/CraftCrew.icns`, drawn in VectorCraft from `assets/icon.svg`) and the `craftcrew` CLI
//! next to it (the app starts the daemon through it).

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
}

pub fn parse(args: &[String]) -> Result<Options, String> {
    let mut o = Options::default();
    for a in args {
        match a.as_str() {
            "--universal" => o.universal = true,
            "--dist" => o.dist = true,
            other => return Err(format!("bundle: unknown option `{other}` (--universal, --dist)")),
        }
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
    println!("{}", app.display());
    if options.dist {
        dist(root, &app, arch_label(options.universal))?;
    } else {
        println!("Open it with `open {}`, or copy it to /Applications.", app.display());
    }
    Ok(())
}

/// `dist/CraftCrew-macos-<arch>.{zip,dmg}` and `SHA256SUMS.txt`. No version in the names: a
/// GitHub release's `releases/latest/download/<name>` link then always gets the newest one (the
/// version is in the app's Info.plist).
fn dist(root: &Path, app: &Path, arch: &str) -> Result<(), String> {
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
        assert_eq!(parse(&["--universal".into(), "--dist".into()]).unwrap(), Options { universal: true, dist: true });
        assert!(parse(&["--windows".into()]).unwrap_err().contains("--universal, --dist"));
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
