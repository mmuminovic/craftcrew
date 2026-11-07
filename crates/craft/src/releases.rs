//! Official releases (`github.com/storytold/<app>/releases`): the latest one of an app, read
//! with the system `curl` (no TLS crate), and its version against the installed one.
//!
//! The files CraftCrew uses are recognized by name (`docs/APPS.md` › Packages and releases), all
//! from the same release, with `SHA256SUMS.txt`:
//! - macOS: `<app>-<v>-macos-universal.dmg` and `<app>-cli-<v>-macos-universal.zip`;
//! - Linux: the portable `<app>-<v>-linux-<x86_64|aarch64|riscv64>.tar.gz` (`bin/` and `share/`);
//! - Windows: the official installer `<app>-<v>-windows-<x64|x86|arm64>.msi`, else the portable
//!   `<app>-<v>-windows-<x64|x86|arm64>-portable.zip`.

use std::cmp::Ordering;
use std::path::Path;

use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{Arch, Os, Platform, Release, ReleaseAsset, UpdateState};
use serde_json::Value;

/// How long one request may take, in seconds (`curl --max-time`).
pub const TIMEOUT_S: u32 = 20;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReleaseError {
    #[error("{0}")]
    Curl(String),
    #[error("the response is not valid JSON: {0}")]
    Json(String),
    #[error("the response has no `tag_name`; it is not a release description")]
    NoTag,
}

/// `template` (`updates.release_url`, `updates.release_tag_url`) for `app`: `{owner}` becomes the
/// GitHub account of its releases (`catalog::CatalogEntry::owner`) and `{app}` its name. A template
/// written before `{owner}` existed names `storytold`; for a community app that is read as its own
/// account, so an old `config.toml` still finds every app.
pub fn release_url(template: &str, app: CraftApp) -> String {
    let owner = crate::catalog::entry(app).owner;
    let template = if owner == crate::catalog::OFFICIAL { template.to_owned() } else { template.replace("/storytold/{app}/", "/{owner}/{app}/") };
    template.replace("{owner}", owner).replace("{app}", app.as_str())
}

/// The latest release of `app` at `url` (`https://…` or, in tests, `file://…`).
pub fn check(curl: &Path, app: CraftApp, url: &str) -> Result<Release, ReleaseError> {
    parse(app, &fetch(curl, url)?)
}

/// `curl -fsSL --max-time 20 -H "User-Agent: craftcrew" <url>`, as JSON.
pub fn fetch(curl: &Path, url: &str) -> Result<Value, ReleaseError> {
    let out = craftcrew_proto::process::command(curl)
        .args(["-fsSL", "--max-time", &TIMEOUT_S.to_string(), "-H", "User-Agent: craftcrew", url])
        .output()
        .map_err(|e| ReleaseError::Curl(format!("cannot run {}: {e}", curl.display())))?;
    if !out.status.success() {
        return Err(ReleaseError::Curl(curl_failure(out.status.code(), String::from_utf8_lossy(&out.stderr).trim(), url)));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| ReleaseError::Json(e.to_string()))
}

/// What a failed `curl` means, for people (exit codes from `man curl`).
pub(crate) fn curl_failure(code: Option<i32>, stderr: &str, url: &str) -> String {
    let http = stderr.split("error: ").nth(1).and_then(|rest| rest.get(..3)).and_then(|c| c.parse::<u16>().ok());
    match (code, http) {
        (Some(22), Some(403 | 429)) => {
            format!("GitHub refused the request ({}); without signing in it allows 60 requests an hour, try again later", http.unwrap_or_default())
        }
        (Some(22), Some(404)) => format!("release not found (404): {url}"),
        (Some(22), Some(status)) => format!("the server returned error {status}: {url}"),
        (Some(6), _) => "no network: the server address was not found".to_owned(),
        (Some(7), _) => "no connection to the server".to_owned(),
        (Some(28), _) => format!("the server did not answer in {TIMEOUT_S} s"),
        (Some(35 | 60), _) => format!("the TLS connection failed: {stderr}"),
        (Some(37), _) => format!("cannot read {url}"),
        (Some(c), _) => format!("curl ended with code {c}: {stderr}"),
        (None, _) => "curl was interrupted".to_owned(),
    }
}

/// Names another platform whose packages CraftCrew takes (`linux-x86_64`, `windows-aarch64`,
/// `macos-aarch64`): tests use it, and it shows what another system would get.
pub const PLATFORM_ENV: &str = "CRAFTCREW_PLATFORM";

/// The platform whose packages CraftCrew takes: [`PLATFORM_ENV`] when it names one, else this
/// machine. A machine no package is made for is taken as macOS, which has one package for all.
pub fn host_platform() -> Platform {
    std::env::var(PLATFORM_ENV)
        .ok()
        .and_then(|v| v.split_once('-').and_then(|(os, arch)| Platform::from_consts(os, arch)))
        .or_else(Platform::current)
        .unwrap_or(Platform { os: Os::MacOs, arch: Arch::Aarch64 })
}

/// A GitHub release (`/releases/latest`) as a [`Release`] of `app`, with the files for
/// [`host_platform`].
pub fn parse(app: CraftApp, json: &Value) -> Result<Release, ReleaseError> {
    parse_for(app, json, host_platform())
}

/// The name of the portable package of `app` `version` for `platform`; `None` on macOS, which
/// installs from the DMG.
pub fn portable_name(app: CraftApp, version: &str, platform: Platform) -> Option<String> {
    match platform.os {
        Os::MacOs => None,
        Os::Linux => Some(format!("{app}-{version}-linux-{}.tar.gz", platform.arch.as_str())),
        Os::Windows => {
            let arch = match platform.arch {
                Arch::X86_64 => "x64",
                Arch::Aarch64 => "arm64",
                Arch::X86 => "x86",
                Arch::Riscv64 => "riscv64",
            };
            Some(format!("{app}-{version}-windows-{arch}-portable.zip"))
        }
    }
}

/// The name of the official Windows installer of `app` `version` for `platform`; `None` elsewhere.
pub fn msi_name(app: CraftApp, version: &str, platform: Platform) -> Option<String> {
    let portable = portable_name(app, version, platform).filter(|_| platform.os == Os::Windows)?;
    Some(portable.replace("-portable.zip", ".msi"))
}

/// A GitHub release as a [`Release`] of `app`, with the files `platform` installs from.
pub fn parse_for(app: CraftApp, json: &Value, platform: Platform) -> Result<Release, ReleaseError> {
    let text = |key: &str| json.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
    let tag = text("tag_name").ok_or(ReleaseError::NoTag)?;
    let version = tag.strip_prefix(['v', 'V']).unwrap_or(&tag).to_owned();
    let assets: Vec<ReleaseAsset> = json
        .get("assets")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    Some(ReleaseAsset {
                        name: a.get("name")?.as_str()?.to_owned(),
                        url: a.get("browser_download_url")?.as_str()?.to_owned(),
                        size: a.get("size").and_then(Value::as_u64),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let named = |name: String| assets.iter().find(|a| a.name.eq_ignore_ascii_case(&name)).cloned();
    let mac = platform.os == Os::MacOs;
    Ok(Release {
        dmg: if mac { named(format!("{app}-{version}-macos-universal.dmg")) } else { None },
        cli_zip: if mac { named(format!("{app}-cli-{version}-macos-universal.zip")) } else { None },
        sums: named("SHA256SUMS.txt".to_owned()),
        portable: portable_name(app, &version, platform).and_then(named),
        msi: msi_name(app, &version, platform).and_then(named),
        platform: Some(platform),
        name: text("name"),
        published_at: text("published_at"),
        url: text("html_url"),
        tag,
        version,
    })
}

/// The installed version (`None`: not installed) against the latest release.
pub fn update_state(installed: Option<&str>, latest: Option<&Release>) -> UpdateState {
    let Some(latest) = latest else { return UpdateState::Unknown };
    let Some(installed) = installed else { return UpdateState::Available };
    match (Version::parse(installed), Version::parse(&latest.version)) {
        (Some(a), Some(b)) => match a.cmp(&b) {
            Ordering::Less => UpdateState::UpdateAvailable,
            Ordering::Equal => UpdateState::UpToDate,
            Ordering::Greater => UpdateState::NewerInstalled,
        },
        _ if installed == latest.version => UpdateState::UpToDate,
        _ => UpdateState::Unknown,
    }
}

/// A semantic version (`1.2.3`, `1.2.3-rc.1`; a leading `v` and `+build` are ignored, missing
/// minor or patch numbers are 0), ordered as semver orders them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<Identifier>,
}

/// One dot-separated part of a pre-release.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Identifier {
    /// Numeric parts sort below alphanumeric ones.
    Number(u64),
    Text(String),
}

impl Version {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let text = text.split('+').next().unwrap_or(text);
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (text, None),
        };
        let numbers: Vec<u64> = core.split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        if numbers.is_empty() || numbers.len() > 3 {
            return None;
        }
        let pre = match pre {
            None => Vec::new(),
            Some(pre) => pre
                .split('.')
                .map(|id| match id.parse::<u64>() {
                    Ok(n) => Some(Identifier::Number(n)),
                    Err(_) if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') => Some(Identifier::Text(id.to_owned())),
                    Err(_) => None,
                })
                .collect::<Option<_>>()?,
        };
        let part = |i: usize| numbers.get(i).copied().unwrap_or(0);
        Some(Self { major: part(0), minor: part(1), patch: part(2), pre })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch)).then_with(|| {
            // A pre-release comes before its release.
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap_or_else(|| panic!("{s}"))
    }

    #[test]
    fn versions_order_as_semver() {
        // From semver.org § 11, then the ones CraftCrew meets.
        let ordered = ["1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0-beta", "1.0.0-beta.2", "1.0.0-beta.11", "1.0.0-rc.1", "1.0.0"];
        for pair in ordered.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{} < {}", pair[0], pair[1]);
        }
        assert!(v("0.9.0") < v("0.10.0"), "numbers, not text");
        assert!(v("0.6.0") < v("0.6.1"));
        assert!(v("1.0.0") > v("0.99.99"));
        assert_eq!(v("v0.9.0"), v("0.9.0"));
        assert_eq!(v("0.9"), v("0.9.0"));
        assert_eq!(v("0.9.0+build.5").cmp(&v("0.9.0")), Ordering::Equal);
        for bad in ["", "abc", "1.2.3.4", "1..2", "1.2.3-", "1.2.3-a..b", "1.x"] {
            assert_eq!(Version::parse(bad), None, "{bad:?}");
        }
    }

    fn release(version: &str) -> Release {
        Release {
            tag: format!("v{version}"),
            version: version.into(),
            name: None,
            published_at: None,
            url: None,
            dmg: None,
            cli_zip: None,
            sums: None,
            portable: None,
            platform: None,
            msi: None,
        }
    }

    #[test]
    fn states() {
        let r = release("0.9.0");
        assert_eq!(update_state(Some("0.9.0"), Some(&r)), UpdateState::UpToDate);
        assert_eq!(update_state(Some("0.8.2"), Some(&r)), UpdateState::UpdateAvailable);
        assert_eq!(update_state(Some("0.10.0"), Some(&r)), UpdateState::NewerInstalled);
        assert_eq!(update_state(None, Some(&r)), UpdateState::Available);
        assert_eq!(update_state(Some("0.9.0"), None), UpdateState::Unknown);
        assert_eq!(update_state(Some("dev"), Some(&r)), UpdateState::Unknown);
        assert_eq!(update_state(Some("nightly"), Some(&release("nightly"))), UpdateState::UpToDate);
    }

    #[test]
    fn a_github_release() {
        let json = json!({
            "tag_name": "v0.6.0",
            "name": "LightCraft v0.6.0",
            "published_at": "2026-10-11T00:54:31Z",
            "html_url": "https://github.com/storytold/lightcraft/releases/tag/v0.6.0",
            "assets": [
                {"name": "lightcraft-0.6.0-linux-x86_64.tar.gz", "size": 1, "browser_download_url": "https://x/linux"},
                {"name": "lightcraft-0.6.0-macos-universal.dmg", "size": 90, "browser_download_url": "https://x/dmg"},
                {"name": "lightcraft-cli-0.5.0-macos-universal.zip", "size": 5, "browser_download_url": "https://x/old-cli"},
                {"name": "SHA256SUMS.txt", "size": 2, "browser_download_url": "https://x/sums"},
                {"name": "no url"},
            ],
        });
        let r = parse_for(CraftApp::LightCraft, &json, MAC).unwrap();
        assert_eq!((r.tag.as_str(), r.version.as_str()), ("v0.6.0", "0.6.0"));
        assert_eq!(r.published_at.as_deref(), Some("2026-10-11T00:54:31Z"));
        assert_eq!(r.dmg, Some(ReleaseAsset { name: "lightcraft-0.6.0-macos-universal.dmg".into(), url: "https://x/dmg".into(), size: Some(90) }));
        assert_eq!(r.cli_zip, None, "a CLI from another version is not this release's");
        assert_eq!(r.sums.map(|s| s.url), Some("https://x/sums".into()));
        assert_eq!((r.portable, r.platform), (None, Some(MAC)));
        assert_eq!(parse(CraftApp::LightCraft, &json!({"message": "Not Found"})), Err(ReleaseError::NoTag));
    }

    const MAC: Platform = Platform { os: Os::MacOs, arch: Arch::Aarch64 };

    #[test]
    fn the_package_for_each_platform() {
        let p = |os, arch| Platform { os, arch };
        for app in CraftApp::ALL {
            let json = craftcrew_testkit::release_fixture(*app);
            let mac = parse_for(*app, &json, MAC).unwrap();
            let v = mac.version.clone();
            assert_eq!(mac.package().map(|a| a.name.clone()), Some(format!("{app}-{v}-macos-universal.dmg")), "{app}");
            assert_eq!(mac.cli_zip.map(|a| a.name), Some(format!("{app}-cli-{v}-macos-universal.zip")), "{app}");
            assert_eq!(mac.portable, None, "{app}");
            for (platform, name) in [
                (p(Os::Linux, Arch::X86_64), format!("{app}-{v}-linux-x86_64.tar.gz")),
                (p(Os::Linux, Arch::Aarch64), format!("{app}-{v}-linux-aarch64.tar.gz")),
                (p(Os::Windows, Arch::X86_64), format!("{app}-{v}-windows-x64-portable.zip")),
            ] {
                let r = parse_for(*app, &json, platform).unwrap();
                let portable = r.portable.as_ref().unwrap_or_else(|| panic!("{app} {platform}"));
                assert_eq!(portable.name, name);
                let owner = crate::catalog::entry(*app).owner;
                assert_eq!(portable.url, format!("https://github.com/{owner}/{app}/releases/download/v{v}/{name}"));
                if platform.os == Os::Windows {
                    // The official installer first, when the release has one.
                    let msi = format!("{app}-{v}-windows-x64.msi");
                    assert_eq!(r.msi.as_ref().map(|a| a.name.as_str()), Some(msi.as_str()), "{app}");
                    assert_eq!(r.package(), r.msi.as_ref(), "{app} {platform}");
                } else {
                    assert_eq!((r.package(), r.msi.as_ref()), (Some(portable), None), "{app} {platform}");
                }
                assert_eq!((r.dmg.as_ref(), r.cli_zip.as_ref()), (None, None), "{app} {platform}: macOS files are not for it");
                assert!(r.sums.is_some(), "{app}");
                assert_eq!(r.missing_package(*app), None);
            }
            // Not in the trimmed fixtures (and riscv64 is never made for Windows).
            for platform in [p(Os::Linux, Arch::Riscv64), p(Os::Windows, Arch::Aarch64), p(Os::Windows, Arch::Riscv64)] {
                let r = parse_for(*app, &json, platform).unwrap();
                assert_eq!(r.package(), None);
                assert_eq!(r.missing_package(*app), Some(format!("no package for {platform} in {} v{v}", app.display_name())));
            }
        }
    }

    #[test]
    fn portable_names() {
        let p = |os, arch| Platform { os, arch };
        assert_eq!(portable_name(CraftApp::PhotoCraft, "0.7.0", MAC), None);
        assert_eq!(
            portable_name(CraftApp::PhotoCraft, "0.7.0", p(Os::Linux, Arch::Riscv64)).as_deref(),
            Some("photocraft-0.7.0-linux-riscv64.tar.gz")
        );
        assert_eq!(
            portable_name(CraftApp::PhotoCraft, "0.7.0", p(Os::Windows, Arch::X86)).as_deref(),
            Some("photocraft-0.7.0-windows-x86-portable.zip")
        );
        assert_eq!(
            portable_name(CraftApp::PhotoCraft, "0.7.0", p(Os::Windows, Arch::Aarch64)).as_deref(),
            Some("photocraft-0.7.0-windows-arm64-portable.zip")
        );
        // The case of the names does not matter, as GitHub's does not.
        let json = json!({"tag_name": "v1.0.0", "assets": [
            {"name": "VectorCraft-1.0.0-Windows-X64-Portable.zip", "browser_download_url": "https://x/zip"},
        ]});
        let r = parse_for(CraftApp::VectorCraft, &json, p(Os::Windows, Arch::X86_64)).unwrap();
        assert_eq!(r.portable.map(|a| a.url).as_deref(), Some("https://x/zip"));
    }

    #[test]
    fn failures_for_people() {
        let url = "https://api.github.com/repos/storytold/x/releases/latest";
        assert!(curl_failure(Some(22), "curl: (22) The requested URL returned error: 403", url).contains("60 requests an hour"));
        assert_eq!(curl_failure(Some(22), "curl: (22) The requested URL returned error: 404", url), format!("release not found (404): {url}"));
        assert_eq!(curl_failure(Some(6), "curl: (6) Could not resolve host: api.github.com", url), "no network: the server address was not found");
        assert_eq!(curl_failure(Some(28), "", url), "the server did not answer in 20 s");
        assert_eq!(
            release_url("https://api.github.com/repos/storytold/{app}/releases/latest", CraftApp::FilmCraft),
            "https://api.github.com/repos/storytold/filmcraft/releases/latest"
        );
    }

    #[test]
    fn the_owner_goes_into_the_url() {
        let default = craftcrew_core_free_default();
        for app in CraftApp::ALL {
            let owner = crate::catalog::entry(*app).owner;
            assert_eq!(release_url(default, *app), format!("https://api.github.com/repos/{owner}/{app}/releases/latest"));
            // A `config.toml` written before `{owner}` keeps working.
            assert_eq!(release_url("https://api.github.com/repos/storytold/{app}/releases/latest", *app), release_url(default, *app));
        }
        assert_eq!(
            release_url("https://api.github.com/repos/{owner}/{app}/releases/tags/v{version}", CraftApp::VectorCraft),
            "https://api.github.com/repos/storytold/vectorcraft/releases/tags/v{version}"
        );
        // A mirror that names no owner is left as it is.
        assert_eq!(release_url("file:///tmp/releases/{app}.json", CraftApp::LightCraft), "file:///tmp/releases/lightcraft.json");
    }

    /// `updates.release_url`'s default (`craftcrew_core::config::Updates`), which this crate cannot see.
    fn craftcrew_core_free_default() -> &'static str {
        "https://api.github.com/repos/{owner}/{app}/releases/latest"
    }
}
