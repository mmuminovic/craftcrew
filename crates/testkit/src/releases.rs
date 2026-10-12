//! Release fixtures: real `/releases/latest` answers from `api.github.com` (2026-10-11), trimmed
//! to the fields Orkestar reads (`fixtures/releases/<app>.json`), served as `file://` URLs so
//! tests never reach the network.

use std::path::Path;

use orkestar_proto::CraftApp;
use serde_json::Value;

use crate::TestkitError;

const FIXTURES: &[(CraftApp, &str)] = &[
    (CraftApp::VectorCraft, include_str!("../fixtures/releases/vectorcraft.json")),
    (CraftApp::PhotoCraft, include_str!("../fixtures/releases/photocraft.json")),
    (CraftApp::LightCraft, include_str!("../fixtures/releases/lightcraft.json")),
    (CraftApp::DesignCraft, include_str!("../fixtures/releases/designcraft.json")),
    (CraftApp::EffectCraft, include_str!("../fixtures/releases/effectcraft.json")),
    (CraftApp::FilmCraft, include_str!("../fixtures/releases/filmcraft.json")),
];

/// The release fixture of `app`.
pub fn release_fixture(app: CraftApp) -> Value {
    FIXTURES.iter().find(|(a, _)| *a == app).and_then(|(_, text)| serde_json::from_str(text).ok()).unwrap_or(Value::Null)
}

/// Write `release(app)` to `dir/<app>.json` for every app (none for `Value::Null`) and return
/// the `updates.release_url` that reads them: `file://<dir>/{app}.json`.
pub fn write_releases(dir: &Path, release: impl Fn(CraftApp) -> Value) -> Result<String, TestkitError> {
    std::fs::create_dir_all(dir).map_err(|source| TestkitError::Io { path: dir.to_owned(), source })?;
    for app in CraftApp::ALL {
        let file = dir.join(format!("{app}.json"));
        let json = release(*app);
        let result = if json.is_null() { std::fs::remove_file(&file).or(Ok(())) } else { std::fs::write(&file, json.to_string()) };
        result.map_err(|source| TestkitError::Io { path: file, source })?;
    }
    Ok(format!("file://{}/{{app}}.json", dir.display()))
}

/// The fixture of `app` moved to `version`: tag, name and file names follow.
pub fn release_at(app: CraftApp, version: &str) -> Value {
    let fixture = release_fixture(app);
    let old = fixture.get("tag_name").and_then(Value::as_str).unwrap_or_default().trim_start_matches('v').to_owned();
    serde_json::from_str(&fixture.to_string().replace(&old, version)).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_are_real_releases() {
        for app in CraftApp::ALL {
            let r = release_fixture(*app);
            let names: Vec<&str> = r["assets"].as_array().unwrap().iter().filter_map(|a| a["name"].as_str()).collect();
            let v = r["tag_name"].as_str().unwrap().trim_start_matches('v');
            assert!(names.contains(&format!("{app}-{v}-macos-universal.dmg").as_str()), "{app}: {names:?}");
            assert!(names.contains(&format!("{app}-cli-{v}-macos-universal.zip").as_str()), "{app}: {names:?}");
            assert!(names.contains(&"SHA256SUMS.txt"), "{app}");
        }
        let moved = release_at(CraftApp::VectorCraft, "0.10.0");
        assert_eq!(moved["tag_name"], "v0.10.0");
        assert!(moved.to_string().contains("vectorcraft-cli-0.10.0-macos-universal.zip"));
    }

    #[test]
    fn written_as_file_urls() {
        let tmp = tempfile::tempdir().unwrap();
        let url = write_releases(tmp.path(), |app| if app == CraftApp::FilmCraft { Value::Null } else { release_fixture(app) }).unwrap();
        assert_eq!(url, format!("file://{}/{{app}}.json", tmp.path().display()));
        assert!(tmp.path().join("vectorcraft.json").is_file());
        assert!(!tmp.path().join("filmcraft.json").exists());
    }
}
