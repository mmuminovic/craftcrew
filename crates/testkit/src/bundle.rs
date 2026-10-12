//! Fake `.app` bundles for discovery, launch and install tests: the real layout and
//! `Info.plist` keys (`docs/APLIKACIJE.md` › Paketi i izdanja), with an executable that starts
//! `fake-craft`.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use orkestar_proto::CraftApp;

use crate::TestkitError;
use crate::spawn::fake_craft_bin;

/// Make `<dir>/<App>.app` with `Contents/Info.plist` and `Contents/MacOS/<App>`. The executable
/// runs `fake-craft --app <app> --version <version>` with the arguments it was given, so
/// `<App>.app/Contents/MacOS/<App> --control <port>` behaves like the real app. Returns the
/// bundle path.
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
    let script = format!(
        "#!/bin/sh\n# fake-craft: lažna {name} za testove Orkestra\nexec {} --app {} --version {} \"$@\"\n",
        sh_quote(&bin.to_string_lossy()),
        app.as_str(),
        sh_quote(version)
    );
    std::fs::write(&exe, script).map_err(io(&exe))?;
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).map_err(io(&exe))?;
    Ok(bundle)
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

/// `'…'` for /bin/sh.
fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting() {
        assert_eq!(sh_quote("/a b/it's"), r"'/a b/it'\''s'");
        assert_eq!(xml_escape("1.0<rc&1>"), "1.0&lt;rc&amp;1&gt;");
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
