//! The hub's `fetch_file`: an agent that found a reference, a template, a mock-up, a stock photo,
//! a sound or a font on the web saves it into the task's references folder, to open and edit in
//! the apps. The rules are here (no I/O); the daemon downloads (`craftcrew_daemon::fetch`).
//!
//! - Only `http`/`https`, never to this computer or a private network: the apps' control channels
//!   listen there. The host must be a plain name or an address written the usual way
//!   ([`target`]); the daemon resolves a name itself, refuses it unless every address is public
//!   ([`is_public`]) and makes curl connect to exactly that address; a redirect is checked the same
//!   way before it is followed.
//! - Only media the apps work with: images, audio, video, fonts, PDF — known by their first bytes
//!   (the server's `Content-Type` only where the bytes do not say, as for SVG); a web page is
//!   refused with a hint to find the file's own address.
//! - Into `references/` of the assets folder (a session's `assets/references/`), never over a
//!   file; every file gets a line in `SOURCES.md` there (address, page, license), so the user
//!   knows where each one came from. That line is always one line ([`clean_field`]), and neither
//!   `references/` nor `SOURCES.md` may be a symbolic link.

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

/// Where an `http(s)` URL leads: what the daemon connects to and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The host in lower case, without brackets and without a trailing dot.
    pub host: String,
    pub port: u16,
    /// The address, when the host is one (always a public one).
    pub literal: Option<IpAddr>,
}

/// The most redirects one `fetch_file` follows; each one is checked like the first address.
pub const MAX_REDIRECTS: usize = 5;
/// The longest `source` / `license` kept in `SOURCES.md`, in characters.
pub const FIELD_CHARS: usize = 300;

/// The host of an `http(s)` URL that may be fetched; why not otherwise.
pub fn check_url(url: &str) -> Result<String, String> {
    target(url).map(|t| t.host)
}

/// The host and port of an `http(s)` URL that may be fetched; why not otherwise.
///
/// The host must be a plain DNS name whose last label starts with a letter, or an address
/// written the one usual way (`93.184.216.34`, `[2606:4700::1111]`): curl also takes
/// `2130706433`, `127.1` and `0x7f.0.0.1` for `127.0.0.1`, which are refused here because they are
/// not names. `{…}` and `[…]` in a host would be lists and ranges to curl (it is run with `-g`,
/// and they are refused here too).
pub fn target(url: &str) -> Result<Target, String> {
    let url = url.trim();
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("the address holds a space or a control character; give one plain web address".into());
    }
    let (rest, default_port) = match (url.strip_prefix("https://"), url.strip_prefix("http://")) {
        (Some(rest), _) => (rest, 443),
        (_, Some(rest)) => (rest, 80),
        _ => return Err(format!("`{url}` is not an http(s) address; give the file's full web address")),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return Err("an address with a user name or password is not fetched".into());
    }
    let (host, port) = match authority.strip_prefix('[') {
        // [IPv6]:port
        Some(v6) => {
            let (host, after) = v6.split_once(']').ok_or_else(|| format!("`{authority}` is not a host"))?;
            (host, after.strip_prefix(':').or_else(|| after.is_empty().then_some("")).ok_or_else(|| format!("`{authority}` is not a host"))?)
        }
        None => authority.rsplit_once(':').unwrap_or((authority, "")),
    };
    let port = match port {
        "" => default_port,
        p if p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()) => {
            p.parse::<u16>().ok().filter(|p| *p != 0).ok_or_else(|| format!("`{p}` is not a port"))?
        }
        p => return Err(format!("`{p}` is not a port")),
    };
    let bracketed = authority.starts_with('[');
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        return Err(format!("`{url}` has no host"));
    }
    let private = |host: &str| format!("`{host}` is this computer or a private network; only files on the public web are fetched");
    if bracketed {
        let ip: IpAddr = host.parse::<std::net::Ipv6Addr>().map(IpAddr::V6).map_err(|_| format!("`[{host}]` is not an address"))?;
        return if is_public(ip) { Ok(Target { host, port, literal: Some(ip) }) } else { Err(private(&host)) };
    }
    if let Ok(v4) = host.parse::<std::net::Ipv4Addr>() {
        let ip = IpAddr::V4(v4);
        return if is_public(ip) { Ok(Target { host, port, literal: Some(ip) }) } else { Err(private(&host)) };
    }
    let label_ok = |l: &str| !l.is_empty() && l.len() <= 63 && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    let last_is_a_name = host.rsplit('.').next().is_some_and(|l| l.starts_with(|c: char| c.is_ascii_alphabetic()));
    if host.len() > 253 || !host.split('.').all(label_ok) || !last_is_a_name {
        return Err(format!(
            "`{host}` is not a host name: give the address as the site writes it (a name like images.example.com), not a number, a list or a range"
        ));
    }
    let local = host == "localhost" || host.ends_with(".localhost") || host.ends_with(".local") || host.ends_with(".internal");
    if local {
        return Err(private(&host));
    }
    Ok(Target { host, port, literal: None })
}

/// An address on the public internet.
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_documentation()
                || a == 0
                || (a == 100 && (64..128).contains(&b))
                // 192.0.0.0/24 (protocol assignments) and 198.18.0.0/15 (benchmarking).
                || (a == 192 && b == 0 && c == 0)
                || (a == 198 && (18..20).contains(&b))
                || a >= 224)
        }
        IpAddr::V6(v6) => {
            let [s0, s1, s2, s3, s4, s5, hi, lo] = v6.segments();
            let mapped = v6.to_ipv4_mapped().is_some_and(|v4| !is_public(IpAddr::V4(v4)));
            // ::a.b.c.d (the old "IPv4-compatible" form) and 64:ff9b::/96 (NAT64) carry an IPv4 address.
            let [a, b] = hi.to_be_bytes();
            let [c, d] = lo.to_be_bytes();
            let carried_is_private = !is_public(IpAddr::V4(std::net::Ipv4Addr::new(a, b, c, d)));
            let compatible = [s0, s1, s2, s3, s4, s5] == [0; 6] && carried_is_private;
            let nat64 = [s0, s1, s2, s3, s4, s5] == [0x64, 0xff9b, 0, 0, 0, 0] && carried_is_private;
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || mapped
                || compatible
                || nat64
                || (s0 & 0xfe00) == 0xfc00
                || (s0 & 0xffc0) == 0xfe80)
        }
    }
}

/// `text` on one line: control characters (line breaks among them) become spaces, runs of
/// spaces one.
fn one_line(text: &str) -> String {
    let flat: String = text.chars().map(|c| if c.is_control() || c == '\u{2028}' || c == '\u{2029}' { ' ' } else { c }).collect();
    flat.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `source` / `license` as one line of at most [`FIELD_CHARS`] characters ([`one_line`]); `None`
/// when nothing is left.
pub fn clean_field(text: &str) -> Option<String> {
    let cleaned: String = one_line(text).chars().take(FIELD_CHARS).collect();
    (!cleaned.is_empty()).then_some(cleaned)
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

/// The line of `SOURCES.md` for a file: always exactly one line, whatever the arguments hold.
pub fn sources_line(file: &str, args: &FetchArgs) -> String {
    let mut line = format!("- `{}` ← {}", one_line(file), one_line(&args.url));
    if let Some(page) = args.source.as_deref().and_then(clean_field) {
        line.push_str(&format!(" (found on {page})"));
    }
    let license = args.license.as_deref().and_then(clean_field);
    line.push_str(&format!(" · license: {}\n", license.as_deref().unwrap_or("not given; check before publishing")));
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
        assert_eq!(target("https://cdn.example.com/a/[1-6]{a,b}.png").unwrap(), Target { host: "cdn.example.com".into(), port: 443, literal: None });
        assert_eq!(target("http://93.184.216.34:8080/a.png").unwrap().literal, Some("93.184.216.34".parse().unwrap()));
        assert_eq!(target("http://xn--bcher-kva.example/a.png").unwrap().port, 80);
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
            "http://[::127.0.0.1]/x",
            "http://[64:ff9b::7f00:1]/x",
            "http://198.18.0.1/x",
            "http://example.com:0/x",
            "http://example.com:99999/x",
            "http://example.com:80x/x",
            "http://[::1/x",
            "http://exa mple.com/x",
            "http://example.com/a\nb",
        ] {
            assert!(check_url(bad).is_err(), "{bad}");
        }
    }

    /// The addresses of the audit's Security table (PLT-01): every way curl reads `127.0.0.1` that
    /// is not written as an address, and hosts that curl would expand into several.
    #[test]
    fn hosts_curl_reads_as_this_computer_are_refused() {
        for (bad, why) in [
            ("http://127.0.0.1:18765/a.png", "this computer or a private network"),
            ("http://2130706433:18765/a.png", "is not a host name"),
            ("http://127.1:18765/a.png", "is not a host name"),
            ("http://0x7f.0.0.1:18765/a.png", "is not a host name"),
            ("http://0x7f000001:18765/a.png", "is not a host name"),
            ("http://0177.0.0.1:18765/a.png", "is not a host name"),
            ("http://{127.0.0.1,127.0.0.1}:18765/glob.png", "is not a host name"),
            ("http://2130706433:18765/redir", "is not a host name"),
            ("http://2130706433:18765/n[1-6].png", "is not a host name"),
            ("http://[1-6].example.com/a.png", "is not a host"),
            ("http://example.{com,org}/a.png", "is not a host name"),
        ] {
            let e = target(bad).unwrap_err();
            assert!(e.contains(why), "{bad}: {e}");
        }
    }

    #[test]
    fn a_sources_line_is_one_line_whatever_the_arguments() {
        let args = FetchArgs {
            url: "https://x.com/a.png".into(),
            name: "a".into(),
            source: Some("https://x.com/p\n- `b.png`".into()),
            license: Some("MIT\necho INJECTED".into()),
        };
        let line = sources_line("a.png", &args);
        assert_eq!(line.matches('\n').count(), 1, "{line}");
        assert!(line.ends_with("· license: MIT echo INJECTED\n"), "{line}");
    }

    #[test]
    fn a_source_or_license_is_one_line() {
        assert_eq!(clean_field("MIT\necho INJECTED").as_deref(), Some("MIT echo INJECTED"));
        assert_eq!(clean_field("  CC BY 4.0\r\n\t(see page)\u{2028}x ").as_deref(), Some("CC BY 4.0 (see page) x"));
        assert_eq!(clean_field(" \n\t "), None);
        assert_eq!(clean_field(&"a".repeat(1000)).map(|s| s.len()), Some(FIELD_CHARS));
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
