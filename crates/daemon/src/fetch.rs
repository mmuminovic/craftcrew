//! The hub's `fetch_file` (`craftcrew_core::fetch` has the rules): the system `curl` downloads the
//! file into a hidden `.part` next to where it goes, its first bytes say what it is, and only then
//! does it get its name; every file is written to the audit and to `SOURCES.md`.

use std::io::{Read, Write};
use std::path::Path;

use craftcrew_core::fetch::{FetchArgs, Fetched, MAX_BYTES, SOURCES, SOURCES_HEADER, free_path, refused, sniff, sources_line};
use serde_json::json;

use crate::Daemon;

/// How long one download may take, in seconds.
const TIMEOUT_S: u32 = 180;

/// `fetch_file` for task `task_id`: download, check, name, note the source, audit.
pub(crate) fn for_task(d: &Daemon, task_id: &str, req: &FetchArgs, out_dir: &Path) -> Result<Fetched, String> {
    let got = download(&crate::updates::curl(), req, out_dir)?;
    d.db.with(|c| {
        craftcrew_core::repo::insert_audit(
            c,
            "fetch_file",
            Some(task_id),
            &json!({"task": task_id, "url": req.url, "file": got.path, "bytes": got.bytes, "license": req.license}),
        )
    })
    .map_err(|e| e.to_string())?;
    Ok(got)
}

/// Download `req.url` with `curl` into `out_dir` as `<name>.<ext>` (the extension from the file's
/// own bytes), never over a file, and add its line to `SOURCES.md`.
pub(crate) fn download(curl: &Path, req: &FetchArgs, out_dir: &Path) -> Result<Fetched, String> {
    craftcrew_core::fetch::check_url(&req.url)?;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let part = out_dir.join(format!(".{}.part", req.name));
    let out = craftcrew_proto::process::command(curl)
        .args(["-fsSL", "--proto", "=http,https", "--proto-redir", "=http,https", "--max-redirs", "5"])
        .args(["--max-time", &TIMEOUT_S.to_string(), "--max-filesize", &MAX_BYTES.to_string()])
        .args(["-A", concat!("CraftCrew/", env!("CARGO_PKG_VERSION")), "-w", "%{content_type}", "-o"])
        .arg(&part)
        .arg(&req.url)
        .output()
        .map_err(|e| format!("cannot run {}: {e}", curl.display()))?;
    let gone = |why: String| {
        let _ = std::fs::remove_file(&part);
        Err(why)
    };
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return gone(failure(out.status.code(), stderr.trim(), &req.url));
    }
    let content_type = String::from_utf8_lossy(&out.stdout).trim().to_ascii_lowercase();
    let mut head = vec![0u8; 1024];
    let read = std::fs::File::open(&part).and_then(|mut f| f.read(&mut head)).map_err(|e| format!("{}: {e}", part.display()));
    let n = match read {
        Ok(n) => n,
        Err(e) => return gone(e),
    };
    head.truncate(n);
    let Some((kind, ext)) = sniff(&head, &content_type) else {
        return gone(format!("Not saved: {}.", refused(&content_type)));
    };
    let path = free_path(out_dir, &req.name, ext);
    if let Err(e) = std::fs::rename(&part, &path) {
        return gone(format!("{}: {e}", path.display()));
    }
    let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let file = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    note_source(&out_dir.join(SOURCES), &sources_line(&file, req));
    Ok(Fetched { path, kind, bytes })
}

/// Append `line` to `SOURCES.md` (made with its header); a failure is logged, the file stays.
fn note_source(sources: &Path, line: &str) {
    let new = !sources.exists();
    let written = std::fs::OpenOptions::new().create(true).append(true).open(sources).and_then(|mut f| {
        if new {
            f.write_all(SOURCES_HEADER.as_bytes())?;
        }
        f.write_all(line.as_bytes())
    });
    if let Err(e) = written {
        log::warn!("{}: {e}", sources.display());
    }
}

/// What a failed `curl` means, for the agent (exit codes from `man curl`).
fn failure(code: Option<i32>, stderr: &str, url: &str) -> String {
    match code {
        Some(6) => format!("Not saved: the host of {url} was not found."),
        Some(7) => format!("Not saved: could not connect to {url}."),
        Some(22) => {
            let status = stderr.split("error: ").nth(1).map(str::trim).unwrap_or("an error");
            format!("Not saved: the server answered {status} for {url}. Try another source, or open its page and use the file's own address.")
        }
        Some(28) => format!("Not saved: {url} took longer than {TIMEOUT_S} s."),
        Some(63) => format!("Not saved: the file is larger than {} MB.", MAX_BYTES / (1024 * 1024)),
        Some(1) => format!("Not saved: only http(s) addresses are fetched (a redirect left them): {url}."),
        Some(c) => format!("Not saved: curl ended with code {c}: {stderr}"),
        None => "Not saved: the download was interrupted.".to_owned(),
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A `curl` that writes `body` to its `-o` file and prints `content_type`, or fails with `code`.
    fn fake_curl(dir: &Path, body: &[u8], content_type: &str, code: i32) -> std::path::PathBuf {
        let data = dir.join("body.bin");
        std::fs::write(&data, body).unwrap();
        let script = dir.join("curl");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\nwhile [ $# -gt 0 ]; do if [ \"$1\" = \"-o\" ]; then shift; out=\"$1\"; fi; shift; done\n\
                 if [ {code} -ne 0 ]; then echo 'curl: (22) The requested URL returned error: 404' >&2; exit {code}; fi\n\
                 cp '{}' \"$out\"; printf '%s' '{content_type}'\n",
                data.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    fn args(name: &str) -> FetchArgs {
        FetchArgs { url: "https://cdn.example.com/a/photo.jpg".into(), name: name.into(), source: None, license: Some("CC0".into()) }
    }

    #[test]
    fn a_picture_is_named_by_its_bytes_and_noted() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("assets/references");
        let curl = fake_curl(tmp.path(), b"\x89PNG\r\n\x1a\nrest", "image/jpeg", 0);
        let got = download(&curl, &args("photo"), &out).unwrap();
        assert_eq!(got.path, out.join("photo.png"), "the bytes say PNG");
        assert_eq!((got.kind, got.bytes), ("image", 12));
        let again = download(&curl, &args("photo"), &out).unwrap();
        assert_eq!(again.path, out.join("photo-2.png"), "never over a file");
        let sources = std::fs::read_to_string(out.join(SOURCES)).unwrap();
        assert!(sources.starts_with(SOURCES_HEADER));
        assert!(sources.contains("- `photo.png` ← https://cdn.example.com/a/photo.jpg · license: CC0\n"), "{sources}");
        assert!(sources.contains("- `photo-2.png`"));
        assert!(!out.join(".photo.part").exists());
    }

    #[test]
    fn a_web_page_or_a_failure_leaves_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("refs");
        let page = fake_curl(tmp.path(), b"<!doctype html><html>", "text/html; charset=utf-8", 0);
        let e = download(&page, &args("p"), &out).unwrap_err();
        assert!(e.contains("web page"), "{e}");
        let missing = fake_curl(tmp.path(), b"", "", 22);
        let e = download(&missing, &args("p"), &out).unwrap_err();
        assert!(e.contains("404"), "{e}");
        let left: Vec<_> = std::fs::read_dir(&out).unwrap().collect();
        assert!(left.is_empty(), "{left:?}");
    }
}
