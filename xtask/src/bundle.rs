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

pub fn cmd(root: &Path) -> Result<(), String> {
    let mut build = super::cargo()?;
    build.args(["build", "--release", "-p", "craftcrew", "-p", "craftcrew-app"]);
    super::run(build, "cargo build --release")?;
    let release = root.join("target/release");
    let app = release.join("CraftCrew.app");
    if app.exists() {
        std::fs::remove_dir_all(&app).map_err(|e| format!("{}: {e}", app.display()))?;
    }
    let (macos, resources) = (app.join("Contents/MacOS"), app.join("Contents/Resources"));
    for dir in [&macos, &resources] {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let copy = |from: &Path, to: &Path| std::fs::copy(from, to).map(drop).map_err(|e| format!("{} → {}: {e}", from.display(), to.display()));
    copy(&release.join("craftcrew-app"), &macos.join("craftcrew-app"))?;
    copy(&release.join("craftcrew"), &macos.join("craftcrew"))?;
    copy(&root.join("assets/CraftCrew.icns"), &resources.join("CraftCrew.icns"))?;
    let plist = app.join("Contents/Info.plist");
    std::fs::write(&plist, info_plist(env!("CARGO_PKG_VERSION"))).map_err(|e| format!("{}: {e}", plist.display()))?;
    println!("{}", app.display());
    println!("Open it with `open {}`, or copy it to /Applications.", app.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
