//! The hub's `fetch_file`: an agent that found a reference, a template, a mock-up, a stock photo,
//! a sound or a font on the web saves it into the task's references folder, to open and edit in
//! the apps. The rules are here (no I/O); the daemon downloads (`craftcrew_daemon::fetch`).
//!
//! - Only `http`/`https`, never to this computer or a private network (an IP of one, or
//!   `localhost`): the apps' control channels listen there.
//! - Only media the apps work with: images, audio, video, fonts, PDF — known by their first bytes
//!   (the server's `Content-Type` only where the bytes do not say, as for SVG); a web page is
//!   refused with a hint to find the file's own address.
//! - Into `references/` of the assets folder (a session's `assets/references/`), never over a
//!   file; every file gets a line in `SOURCES.md` there (address, page, license), so the user
//!   knows where each one came from.

use std::net::IpAddr;
use std::path::{Path, PathBuf};

/// The folder in the assets folder the files go to.
pub const REFERENCES: &str = "references";
/// The list of where each file came from, in [`REFERENCES`].
pub const SOURCES: &str = "SOURCES.md";
/// The largest file, in bytes.
pub const MAX_BYTES: u64 = 200 * 1024 * 1024;

/// `fetch_file`'s arguments, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchArgs {
    pub url: String,
    /// A file name without extension (letters, digits, `-`, `_`).
    pub name: String,
    /// The page the file was found on.
    pub source: Option<String>,
    /// Its license, as the page says.
    pub license: Option<String>,
}

/// What was saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub path: PathBuf,
    /// `image`, `audio`, `video`, `font` or `pdf`.
    pub kind: &'static str,
    pub bytes: u64,
}

/// The host of an `http(s)` URL that may be fetched; why not otherwise.
pub fn check_url(url: &str) -> Result<String, String> {
    let url = url.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or_else(|| format!("`{url}` is not an http(s) address; give the file's full web address"))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return Err("an address with a user name or password is not fetched".into());
    }
    let host = match authority.strip_prefix('[') {
        // [IPv6]:port
        Some(v6) => v6.split(']').next().unwrap_or_default(),
        None => authority.rsplit_once(':').map_or(authority, |(h, port)| if port.chars().all(|c| c.is_ascii_digit()) { h } else { authority }),
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        return Err(format!("`{url}` has no host"));
    }
    let local = host == "localhost" || host.ends_with(".localhost") || host.ends_with(".local") || host.ends_with(".internal");
    let private_ip = host.parse::<IpAddr>().is_ok_and(|ip| !public(ip));
    if local || private_ip {
        return Err(format!("`{host}` is this computer or a private network; only files on the public web are fetched"));
    }
    Ok(host)
}

/// An address on the public internet.
fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_documentation()
                || a == 0
                || (a == 100 && (64..128).contains(&b))
                || a >= 224)
        }
        IpAddr::V6(v6) => {
            let first = v6.segments().first().copied().unwrap_or_default();
            let mapped = v6.to_ipv4_mapped().is_some_and(|v4| !public(IpAddr::V4(v4)));
            !(v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() || mapped || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80)
        }
    }
}

/// A file name without extension: the one given (letters, digits, `-`, `_`), else the last part
/// of the URL's path made so, else `reference`.
pub fn file_name(given: Option<&str>, url: &str) -> Result<String, String> {
    if let Some(name) = given.map(str::trim).filter(|n| !n.is_empty()) {
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(format!("`name` \"{name}\" may hold only letters, digits, - and _ (no folders, dots or spaces)"));
        }
        return Ok(name.chars().take(80).collect());
    }
    let path = url.split(['?', '#']).next().unwrap_or_default();
    let last = path.rsplit('/').next().unwrap_or_default();
    let stem = last.rsplit_once('.').map_or(last, |(stem, _)| stem);
    let mut name: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).take(60).collect();
    while name.contains("--") {
        name = name.replace("--", "-");
    }
    let name = name.trim_matches('-').to_owned();
    Ok(if name.is_empty() || path.matches('/').count() < 3 { "reference".to_owned() } else { name })
}

/// The kind and extension of a downloaded file, from its first bytes (and the server's
/// `Content-Type` where they do not say); `None`: not a file the apps work with.
pub fn sniff(head: &[u8], content_type: &str) -> Option<(&'static str, &'static str)> {
    let at = |i: usize, sig: &[u8]| head.get(i..i + sig.len()) == Some(sig);
    let kind = if at(0, b"\x89PNG\r\n\x1a\n") {
        ("image", "png")
    } else if at(0, b"\xff\xd8\xff") {
        ("image", "jpg")
    } else if at(0, b"GIF87a") || at(0, b"GIF89a") {
        ("image", "gif")
    } else if at(0, b"RIFF") && at(8, b"WEBP") {
        ("image", "webp")
    } else if at(0, b"RIFF") && at(8, b"WAVE") {
        ("audio", "wav")
    } else if at(0, b"II*\0") || at(0, b"MM\0*") {
        ("image", "tiff")
    } else if at(0, b"BM") && content_type.contains("bmp") {
        ("image", "bmp")
    } else if at(4, b"ftyp") {
        let brand = head.get(8..12).unwrap_or_default();
        match brand {
            b"heic" | b"heix" | b"mif1" | b"msf1" => ("image", "heic"),
            b"avif" => ("image", "avif"),
            b"M4A " | b"M4B " => ("audio", "m4a"),
            b"qt  " => ("video", "mov"),
            _ => ("video", "mp4"),
        }
    } else if at(0, b"\x1aE\xdf\xa3") {
        ("video", "webm")
    } else if at(0, b"ID3") || (head.len() > 1 && head.first() == Some(&0xff) && head.get(1).is_some_and(|b| b & 0xe0 == 0xe0) && !at(0, b"\xff\xd8"))
    {
        ("audio", "mp3")
    } else if at(0, b"OggS") {
        ("audio", "ogg")
    } else if at(0, b"fLaC") {
        ("audio", "flac")
    } else if at(0, b"%PDF-") {
        ("pdf", "pdf")
    } else if at(0, b"\0\x01\0\0") || at(0, b"true") {
        ("font", "ttf")
    } else if at(0, b"OTTO") {
        ("font", "otf")
    } else if at(0, b"wOF2") {
        ("font", "woff2")
    } else if at(0, b"wOFF") {
        ("font", "woff")
    } else if is_svg(head, content_type) {
        ("image", "svg")
    } else {
        return None;
    };
    Some(kind)
}

/// An SVG: said so by the server or by its first tag, never an HTML page.
fn is_svg(head: &[u8], content_type: &str) -> bool {
    let text = String::from_utf8_lossy(head.get(..head.len().min(1024)).unwrap_or_default()).to_ascii_lowercase();
    let text = text.trim_start_matches('\u{feff}').trim_start();
    if text.starts_with("<!doctype html") || text.starts_with("<html") {
        return false;
    }
    content_type.contains("image/svg")
        || ((text.starts_with("<?xml") || text.starts_with("<svg") || text.starts_with("<!--")) && text.contains("<svg"))
}

/// Why a downloaded file was not kept, for the agent.
pub fn refused(content_type: &str) -> String {
    let ct = content_type.split(';').next().unwrap_or_default().trim();
    if ct.contains("html") {
        "the address is a web page, not a file: open the page (WebFetch) and give the address of the image, sound or file itself".to_owned()
    } else {
        let ct = if ct.is_empty() { "an unknown type" } else { ct };
        format!("the file is {ct}; only images, audio, video, fonts and PDF are fetched")
    }
}

/// `dir/<name>.<ext>`, or `<name>-2.<ext>`, … when that is taken.
pub fn free_path(dir: &Path, name: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{name}.{ext}"));
    if !first.exists() {
        return first;
    }
    (2..10_000).map(|i| dir.join(format!("{name}-{i}.{ext}"))).find(|p| !p.exists()).unwrap_or(first)
}

/// The line of `SOURCES.md` for a file.
pub fn sources_line(file: &str, args: &FetchArgs) -> String {
    let mut line = format!("- `{file}` ← {}", args.url);
    if let Some(page) = &args.source {
        line.push_str(&format!(" (found on {page})"));
    }
    line.push_str(&format!(" · license: {}\n", args.license.as_deref().unwrap_or("not given; check before publishing")));
    line
}

/// The header of a new `SOURCES.md`.
pub const SOURCES_HEADER: &str =
    "# Where the reference files came from\n\nWritten by CraftCrew's fetch_file. Check each license before the result is published.\n\n";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_public_web() {
        assert_eq!(check_url("https://images.unsplash.com/photo-1.jpg?w=2000").unwrap(), "images.unsplash.com");
        assert_eq!(check_url("http://Example.com:8080/a.png").unwrap(), "example.com");
        assert_eq!(check_url("https://[2606:4700::1111]/x.png").unwrap(), "2606:4700::1111");
        for bad in [
            "file:///etc/passwd",
            "ftp://x.com/a",
            "https://localhost:7979/",
            "http://127.0.0.1:7878/x",
            "http://10.0.0.2/x",
            "http://192.168.1.4/x",
            "http://169.254.169.254/latest",
            "http://[::1]/x",
            "http://[::ffff:127.0.0.1]/x",
            "http://[fd00::1]/x",
            "http://printer.local/x",
            "https://user:pw@example.com/x",
            "https://",
            "photo.jpg",
        ] {
            assert!(check_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn names() {
        assert_eq!(file_name(Some("hero-shot"), "https://x.com/a.png").unwrap(), "hero-shot");
        assert!(file_name(Some("../x"), "https://x.com/a.png").is_err());
        assert_eq!(file_name(None, "https://x.com/photos/Red%20Car.final.jpg?w=1").unwrap(), "Red-20Car-final");
        assert_eq!(file_name(None, "https://x.com/").unwrap(), "reference");
        assert_eq!(file_name(None, "https://x.com").unwrap(), "reference");
    }

    #[test]
    fn kinds_by_their_bytes() {
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\n....", "text/html"), Some(("image", "png")));
        assert_eq!(sniff(b"\xff\xd8\xff\xe0", ""), Some(("image", "jpg")));
        assert_eq!(sniff(b"RIFF\0\0\0\0WAVEfmt ", ""), Some(("audio", "wav")));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 ", ""), Some(("image", "webp")));
        assert_eq!(sniff(b"\0\0\0\x18ftypmp42", ""), Some(("video", "mp4")));
        assert_eq!(sniff(b"\0\0\0\x18ftypqt  ", ""), Some(("video", "mov")));
        assert_eq!(sniff(b"ID3\x04", ""), Some(("audio", "mp3")));
        assert_eq!(sniff(b"wOF2", ""), Some(("font", "woff2")));
        assert_eq!(sniff(b"%PDF-1.7", ""), Some(("pdf", "pdf")));
        assert_eq!(sniff(b"<?xml version=\"1.0\"?>\n<svg xmlns=", "text/xml"), Some(("image", "svg")));
        assert_eq!(sniff(b"<svg viewBox", "image/svg+xml"), Some(("image", "svg")));
        assert_eq!(sniff(b"<!DOCTYPE html><html><svg>", "text/html"), None);
        assert_eq!(sniff(b"PK\x03\x04", "application/zip"), None);
        assert!(refused("text/html; charset=utf-8").contains("web page"));
        assert!(refused("application/zip").contains("application/zip"));
    }

    #[test]
    fn never_over_a_file_and_every_file_has_a_source() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(free_path(dir.path(), "a", "png"), dir.path().join("a.png"));
        std::fs::write(dir.path().join("a.png"), b"x").unwrap();
        assert_eq!(free_path(dir.path(), "a", "png"), dir.path().join("a-2.png"));
        let args = FetchArgs { url: "https://x.com/a.png".into(), name: "a".into(), source: Some("https://x.com/p".into()), license: None };
        assert_eq!(
            sources_line("a.png", &args),
            "- `a.png` ← https://x.com/a.png (found on https://x.com/p) · license: not given; check before publishing\n"
        );
    }
}
