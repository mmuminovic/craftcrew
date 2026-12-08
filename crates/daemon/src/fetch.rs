//! The hub's `fetch_file` (`craftcrew_core::fetch` has the rules): the system `curl` downloads the
//! file into a hidden `.part` next to where it goes, its first bytes say what it is, and only then
//! does it get its name; every file is written to the audit and to `SOURCES.md`.
//!
//! The daemon decides where curl connects, not curl: the host is resolved here, refused unless
//! every address is public, and given to curl with `--resolve`, so the name cannot lead somewhere
//! else between the check and the download. curl runs with `-g` (no `{…}` lists or `[…]` ranges)
//! and without `-L`: a redirect comes back here and goes through the same check, at most
//! [`MAX_REDIRECTS`] times.

use std::io::{Read, Write};
use std::net::IpAddr;
use std::path::Path;

use craftcrew_core::fetch::{
    FetchArgs, Fetched, MAX_BYTES, MAX_REDIRECTS, SOURCES, SOURCES_HEADER, Target, free_path, is_public, refused, sniff, sources_line, target,
};
use serde_json::json;

use crate::Daemon;

/// How long one download may take, in seconds.
const TIMEOUT_S: u32 = 180;

/// How a host name becomes addresses (the port only says which service is meant).
pub(crate) type Resolve = dyn Fn(&str, u16) -> Result<Vec<IpAddr>, String>;

/// What a download runs with: the `curl` program and how a host name becomes addresses.
pub(crate) struct Net<'a> {
    pub curl: &'a Path,
    pub resolve: &'a Resolve,
    /// Tests: every connection goes to this address instead (curl's `--connect-to`), so a server
    /// on this computer can stand in for public hosts, and never through a proxy the test run was
    /// started with (`--noproxy`). The checks stay the same.
    #[cfg(test)]
    pub connect_to: Option<std::net::SocketAddr>,
}

/// The addresses the system's resolver gives for `host`, each once.
pub(crate) fn system_resolve(host: &str, port: u16) -> Result<Vec<IpAddr>, String> {
    use std::net::ToSocketAddrs;
    let found = (host, port).to_socket_addrs().map_err(|_| format!("Not saved: the host `{host}` was not found."))?;
    let mut ips: Vec<IpAddr> = Vec::new();
    for ip in found.map(|a| a.ip()) {
        if !ips.contains(&ip) {
            ips.push(ip);
        }
    }
    Ok(ips)
}

/// `fetch_file` for task `task_id`: download, check, name, note the source, audit.
pub(crate) fn for_task(d: &Daemon, task_id: &str, req: &FetchArgs, out_dir: &Path) -> Result<Fetched, String> {
    let curl = crate::updates::curl();
    let net = Net {
        curl: &curl,
        resolve: &system_resolve,
        #[cfg(test)]
        connect_to: None,
    };
    let got = download(&net, req, out_dir)?;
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

/// The public addresses curl may connect to for `to`; why not, when one of them is not public.
fn addresses(net: &Net, to: &Target) -> Result<Vec<IpAddr>, String> {
    if let Some(ip) = to.literal {
        return Ok(vec![ip]);
    }
    let ips = (net.resolve)(&to.host, to.port)?;
    if ips.is_empty() {
        return Err(format!("Not saved: the host `{}` was not found.", to.host));
    }
    if let Some(inside) = ips.iter().find(|ip| !is_public(**ip)) {
        return Err(format!(
            "Not saved: `{}` leads to {inside}, which is this computer or a private network; only files on the public web are fetched.",
            to.host
        ));
    }
    Ok(ips)
}

/// What one run of curl answered.
struct Answer {
    status: u16,
    /// Where the server sends the client next (absolute), when it does.
    redirect: Option<String>,
    content_type: String,
}

/// One request for `url` into `part`, to the addresses in `ips` only; redirects are not followed.
fn request(net: &Net, url: &str, to: &Target, ips: &[IpAddr], part: &Path) -> Result<Answer, String> {
    let mut cmd = craftcrew_proto::process::command(net.curl);
    cmd.args(["-fsS", "-g", "--proto", "=http,https"]).args(["--max-time", &TIMEOUT_S.to_string(), "--max-filesize", &MAX_BYTES.to_string()]).args([
        "-A",
        concat!("CraftCrew/", env!("CARGO_PKG_VERSION")),
        "-w",
        "%{http_code}\\n%{redirect_url}\\n%{content_type}",
    ]);
    if to.literal.is_none() {
        let list: Vec<String> = ips.iter().map(ToString::to_string).collect();
        cmd.args(["--resolve", &format!("{}:{}:{}", to.host, to.port, list.join(","))]);
    }
    #[cfg(test)]
    if let Some(addr) = net.connect_to {
        cmd.args(["--connect-to", &format!("::{}:{}", addr.ip(), addr.port()), "--noproxy", "*"]);
    }
    let out = cmd.arg("-o").arg(part).arg(url).output().map_err(|e| format!("cannot run {}: {e}", net.curl.display()))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(failure(out.status.code(), stderr.trim(), url));
    }
    let written = String::from_utf8_lossy(&out.stdout);
    let mut lines = written.lines();
    let status = lines.next().and_then(|l| l.trim().parse::<u16>().ok()).unwrap_or(0);
    let redirect = lines.next().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned);
    let content_type = lines.next().unwrap_or_default().trim().to_ascii_lowercase();
    Ok(Answer { status, redirect, content_type })
}

/// `out_dir` must be a real folder (or not exist yet): a link there would send every fetched
/// file, and `SOURCES.md`, wherever it points.
fn real_folder(out_dir: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(out_dir) {
        Ok(m) if m.file_type().is_symlink() => Err(format!(
            "Not saved: {} is a symbolic link; fetched files go only into a real folder. Remove the link and try again.",
            out_dir.display()
        )),
        Ok(m) if !m.is_dir() => Err(format!("Not saved: {} is not a folder.", out_dir.display())),
        _ => Ok(()),
    }
}

/// `SOURCES.md` must be a plain file of its own (or not exist yet): never a link, and never a
/// second name of another file.
fn plain_file(sources: &Path) -> Result<(), String> {
    let Ok(meta) = std::fs::symlink_metadata(sources) else { return Ok(()) };
    let why = if meta.file_type().is_symlink() {
        "is a symbolic link"
    } else if !meta.is_file() {
        "is not a file"
    } else if hard_linked(&meta) {
        "is also another file's name (a hard link)"
    } else {
        return Ok(());
    };
    Err(format!("Not saved: {} {why}; the list of sources is written only to a plain file. Remove it and try again.", sources.display()))
}

#[cfg(unix)]
fn hard_linked(meta: &std::fs::Metadata) -> bool {
    std::os::unix::fs::MetadataExt::nlink(meta) > 1
}

#[cfg(not(unix))]
fn hard_linked(_meta: &std::fs::Metadata) -> bool {
    false
}

/// Download `req.url` with `curl` into `out_dir` as `<name>.<ext>` (the extension from the file's
/// own bytes), never over a file, and add its line to `SOURCES.md`.
pub(crate) fn download(net: &Net, req: &FetchArgs, out_dir: &Path) -> Result<Fetched, String> {
    let first = target(&req.url)?;
    real_folder(out_dir)?;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    real_folder(out_dir)?;
    plain_file(&out_dir.join(SOURCES))?;
    let part = out_dir.join(format!(".{}.part", req.name));
    // Whatever has that name (a link among them) goes: curl writes a new file.
    let _ = std::fs::remove_file(&part);
    let gone = |why: String| {
        let _ = std::fs::remove_file(&part);
        Err(why)
    };
    let mut url = req.url.clone();
    let mut to = first;
    let mut hops = 0;
    let content_type = loop {
        let ips = match addresses(net, &to) {
            Ok(ips) => ips,
            Err(e) => return gone(e),
        };
        let answer = match request(net, &url, &to, &ips, &part) {
            Ok(a) => a,
            Err(e) => return gone(e),
        };
        if !(300..400).contains(&answer.status) {
            break answer.content_type;
        }
        let _ = std::fs::remove_file(&part);
        let Some(next) = answer.redirect else {
            return gone(format!("Not saved: the server answered {} for {url} without saying where the file is.", answer.status));
        };
        hops += 1;
        if hops > MAX_REDIRECTS {
            return gone(format!("Not saved: {} redirected more than {MAX_REDIRECTS} times.", req.url));
        }
        to = match target(&next) {
            Ok(to) => to,
            Err(e) => return gone(format!("Not saved: {url} redirects to an address that is not fetched: {e}.")),
        };
        url = next;
    };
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

/// `SOURCES.md` opened for appending without following a link in its last part.
#[cfg(unix)]
fn open_sources(sources: &Path) -> std::io::Result<std::fs::File> {
    use rustix::fs::{Mode, OFlags};
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::APPEND | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let fd = rustix::fs::open(sources, flags, Mode::from_bits_truncate(0o644))?;
    Ok(std::fs::File::from(fd))
}

#[cfg(not(unix))]
fn open_sources(sources: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new().create(true).append(true).open(sources)
}

/// Append `line` to `SOURCES.md` (made with its header), never through a link; a failure is
/// logged, the fetched file stays.
fn note_source(sources: &Path, line: &str) {
    if let Err(e) = plain_file(sources) {
        log::warn!("{e}");
        return;
    }
    let written = open_sources(sources).and_then(|mut f| {
        if f.metadata()?.len() == 0 {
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
        Some(1) => format!("Not saved: only http(s) addresses are fetched: {url}."),
        Some(3) => format!("Not saved: {url} is not an address curl can read."),
        Some(c) => format!("Not saved: curl ended with code {c}: {stderr}"),
        None => "Not saved: the download was interrupted.".to_owned(),
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::{SocketAddr, TcpListener};
    use std::os::unix::fs::PermissionsExt;
    use std::sync::{Arc, Mutex};

    /// A `curl` that writes `body` to its `-o` file and prints what `-w` asks for, or fails with `code`.
    fn fake_curl(dir: &Path, body: &[u8], content_type: &str, code: i32) -> std::path::PathBuf {
        let data = dir.join("body.bin");
        std::fs::write(&data, body).unwrap();
        let script = dir.join("curl");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\nwhile [ $# -gt 0 ]; do if [ \"$1\" = \"-o\" ]; then shift; out=\"$1\"; fi; shift; done\n\
                 if [ {code} -ne 0 ]; then echo 'curl: (22) The requested URL returned error: 404' >&2; exit {code}; fi\n\
                 cp '{}' \"$out\"; printf '200\\n\\n%s' '{content_type}'\n",
                dir.join("curl-args.txt").display(),
                data.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// Names resolve without the network: `intranet.example.com` to a private address, a name
    /// with `mixed` to a public and a private one, `nowhere` to nothing, every other to a public one.
    fn names(host: &str, _port: u16) -> Result<Vec<IpAddr>, String> {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        Ok(match host {
            "intranet.example.com" => vec![ip("10.0.0.7")],
            "mixed.example.com" => vec![ip("93.184.216.34"), ip("127.0.0.1")],
            "nowhere.example.com" => vec![],
            _ => vec![ip("93.184.216.34"), ip("2606:2800:220:1:248:1893:25c8:1946")],
        })
    }

    fn net(curl: &Path) -> Net<'_> {
        Net { curl, resolve: &names, connect_to: None }
    }

    fn args(name: &str) -> FetchArgs {
        FetchArgs { url: "https://cdn.example.com/a/photo.jpg".into(), name: name.into(), source: None, license: Some("CC0".into()) }
    }

    fn at(url: &str) -> FetchArgs {
        FetchArgs { url: url.into(), name: "f".into(), source: None, license: None }
    }

    #[test]
    fn a_picture_is_named_by_its_bytes_and_noted() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("assets/references");
        let curl = fake_curl(tmp.path(), b"\x89PNG\r\n\x1a\nrest", "image/jpeg", 0);
        let got = download(&net(&curl), &args("photo"), &out).unwrap();
        assert_eq!(got.path, out.join("photo.png"), "the bytes say PNG");
        assert_eq!((got.kind, got.bytes), ("image", 12));
        let again = download(&net(&curl), &args("photo"), &out).unwrap();
        assert_eq!(again.path, out.join("photo-2.png"), "never over a file");
        let sources = std::fs::read_to_string(out.join(SOURCES)).unwrap();
        assert!(sources.starts_with(SOURCES_HEADER));
        assert_eq!(sources.matches(SOURCES_HEADER).count(), 1);
        assert!(sources.contains("- `photo.png` ← https://cdn.example.com/a/photo.jpg · license: CC0\n"), "{sources}");
        assert!(sources.contains("- `photo-2.png`"));
        assert!(!out.join(".photo.part").exists());
    }

    /// curl is told where to connect (the addresses checked here), not to expand lists or ranges,
    /// and not to follow redirects by itself.
    #[test]
    fn curl_connects_only_where_the_daemon_checked() {
        let tmp = tempfile::tempdir().unwrap();
        let curl = fake_curl(tmp.path(), b"\x89PNG\r\n\x1a\nrest", "image/png", 0);
        download(&net(&curl), &at("https://cdn.example.com/a/[1-6]{a,b}.png"), &tmp.path().join("refs")).unwrap();
        let given = std::fs::read_to_string(tmp.path().join("curl-args.txt")).unwrap();
        let given: Vec<&str> = given.lines().collect();
        assert!(given.contains(&"-g"), "{given:?}");
        assert!(given.contains(&"cdn.example.com:443:93.184.216.34,2606:2800:220:1:248:1893:25c8:1946"), "{given:?}");
        assert!(!given.iter().any(|a| *a == "-L" || *a == "--location" || a.starts_with("-fsSL")), "{given:?}");
        assert_eq!(given.last(), Some(&"https://cdn.example.com/a/[1-6]{a,b}.png"));

        // An address needs no pin; a port is part of it.
        download(&net(&curl), &at("http://93.184.216.34:8080/a.png"), &tmp.path().join("refs")).unwrap();
        let given = std::fs::read_to_string(tmp.path().join("curl-args.txt")).unwrap();
        assert!(!given.contains("--resolve"), "{given}");
    }

    /// The table of the audit's Security section (PLT-01): none of these reaches curl.
    #[test]
    fn addresses_of_this_computer_never_reach_curl() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("refs");
        let curl = fake_curl(tmp.path(), b"\x89PNG\r\n\x1a\nrest", "image/png", 0);
        for (url, why) in [
            ("http://127.0.0.1:18765/a.png", "private network"),
            ("http://2130706433:18765/a.png", "is not a host name"),
            ("http://127.1:18765/a.png", "is not a host name"),
            ("http://0x7f.0.0.1:18765/a.png", "is not a host name"),
            ("http://{127.0.0.1,127.0.0.1}:18765/glob.png", "is not a host name"),
            ("http://2130706433:18765/n[1-6].png", "is not a host name"),
            ("http://2130706433:18765/redir", "is not a host name"),
            ("http://intranet.example.com/a.png", "leads to 10.0.0.7"),
            ("http://mixed.example.com/a.png", "leads to 127.0.0.1"),
            ("http://nowhere.example.com/a.png", "was not found"),
        ] {
            let e = download(&net(&curl), &at(url), &out).unwrap_err();
            assert!(e.contains(why), "{url}: {e}");
        }
        assert!(!tmp.path().join("curl-args.txt").exists(), "curl ran");
        assert!(!out.exists() || std::fs::read_dir(&out).unwrap().next().is_none());
    }

    #[test]
    fn a_web_page_or_a_failure_leaves_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("refs");
        let page = fake_curl(tmp.path(), b"<!doctype html><html>", "text/html; charset=utf-8", 0);
        let e = download(&net(&page), &args("p"), &out).unwrap_err();
        assert!(e.contains("web page"), "{e}");
        let missing = fake_curl(tmp.path(), b"", "", 22);
        let e = download(&net(&missing), &args("p"), &out).unwrap_err();
        assert!(e.contains("404"), "{e}");
        let left: Vec<_> = std::fs::read_dir(&out).unwrap().collect();
        assert!(left.is_empty(), "{left:?}");
    }

    /// PLT-02: a license with a line break is one line of `SOURCES.md`.
    #[test]
    fn a_license_with_a_line_break_is_one_line() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("refs");
        let curl = fake_curl(tmp.path(), b"\x89PNG\r\n\x1a\nrest", "image/png", 0);
        let mut req = args("photo");
        req.license = Some("MIT\necho INJECTED".into());
        req.source = Some("https://x.com/p\r\n# heading".into());
        download(&net(&curl), &req, &out).unwrap();
        let sources = std::fs::read_to_string(out.join(SOURCES)).unwrap();
        let lines: Vec<&str> = sources.strip_prefix(SOURCES_HEADER).unwrap().lines().collect();
        assert_eq!(lines, ["- `photo.png` ← https://cdn.example.com/a/photo.jpg (found on https://x.com/p # heading) · license: MIT echo INJECTED"]);
    }

    /// PLT-02: `SOURCES.md` and `references/` are never written through a link.
    #[test]
    fn a_linked_sources_file_or_folder_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let curl = fake_curl(tmp.path(), b"\x89PNG\r\n\x1a\nrest", "image/png", 0);
        let victim = tmp.path().join("outside/victim.rc");
        std::fs::create_dir_all(victim.parent().unwrap()).unwrap();
        std::fs::write(&victim, "# mine\n").unwrap();

        let out = tmp.path().join("refs");
        std::fs::create_dir_all(&out).unwrap();
        std::os::unix::fs::symlink(&victim, out.join(SOURCES)).unwrap();
        let e = download(&net(&curl), &args("photo"), &out).unwrap_err();
        assert!(e.contains("SOURCES.md is a symbolic link"), "{e}");
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "# mine\n");
        assert!(!out.join("photo.png").exists(), "nothing is saved without its line");
        assert!(!tmp.path().join("curl-args.txt").exists(), "curl ran");
        // Opening it for the line refuses the link too (it could appear during the download).
        note_source(&out.join(SOURCES), "- line\n");
        assert!(open_sources(&out.join(SOURCES)).is_err());
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "# mine\n");

        // A second name of another file.
        std::fs::remove_file(out.join(SOURCES)).unwrap();
        std::fs::hard_link(&victim, out.join(SOURCES)).unwrap();
        let e = download(&net(&curl), &args("photo"), &out).unwrap_err();
        assert!(e.contains("hard link"), "{e}");
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "# mine\n");

        // The folder itself.
        let linked = tmp.path().join("assets/references");
        std::fs::create_dir_all(linked.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(victim.parent().unwrap(), &linked).unwrap();
        let e = download(&net(&curl), &args("photo"), &linked).unwrap_err();
        assert!(e.contains("is a symbolic link"), "{e}");
        let outside: Vec<_> = std::fs::read_dir(victim.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(outside, ["victim.rc"]);

        // A `.part` left as a link is replaced, not written through.
        let out = tmp.path().join("refs2");
        std::fs::create_dir_all(&out).unwrap();
        std::os::unix::fs::symlink(&victim, out.join(".photo.part")).unwrap();
        // The fake curl copies with `cp`, which would follow the link if it were still there.
        download(&net(&curl), &args("photo"), &out).unwrap();
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "# mine\n");
    }

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest-of-the-picture";

    /// A web server on this computer that stands in for the public web (through `connect_to`):
    /// `/a.png` is a picture, `/secret.png` too (it must never be asked for), the rest redirect.
    fn server() -> (SocketAddr, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&asked);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                let _ = reader.read_line(&mut first);
                let mut host = String::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                        break;
                    }
                    if let Some(h) = line.to_ascii_lowercase().strip_prefix("host:") {
                        host = h.trim().to_owned();
                    }
                }
                let path = first.split_whitespace().nth(1).unwrap_or("/").to_owned();
                log.lock().unwrap().push(format!("{host}{path}"));
                let port = addr.port();
                let to = |location: String| {
                    format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").into_bytes()
                };
                let reply = match path.as_str() {
                    "/a.png" | "/secret.png" => {
                        let mut r =
                            format!("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", PNG.len())
                                .into_bytes();
                        r.extend_from_slice(PNG);
                        r
                    }
                    "/to-this-computer" => to(format!("http://127.0.0.1:{port}/secret.png")),
                    "/to-a-number" => to(format!("http://2130706433:{port}/secret.png")),
                    "/to-a-private-name" => to("http://intranet.example.com/secret.png".into()),
                    "/to-a-file" => to("file:///etc/hosts".into()),
                    "/moved" => to("/a.png".into()),
                    "/elsewhere" => to("http://other.example.org/moved".into()),
                    "/loop" => to("/loop".into()),
                    _ => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                };
                let _ = stream.write_all(&reply);
            }
        });
        (addr, asked)
    }

    /// The real curl against a server on this computer: a redirect is followed only after the
    /// same check as the first address, so one that leads to this computer or a private network
    /// is refused and never requested.
    #[test]
    fn the_real_curl_refuses_a_redirect_to_a_private_address() {
        let curl = craftcrew_proto::process::curl();
        if !curl.exists() {
            eprintln!("skipped: no {}", curl.display());
            return;
        }
        let (addr, asked) = server();
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("refs");
        let net = Net { curl: &curl, resolve: &names, connect_to: Some(addr) };

        for (path, why) in [
            ("/to-this-computer", "this computer or a private network"),
            // curl itself reads the number as 127.0.0.1 and reports the redirect so.
            ("/to-a-number", "this computer or a private network"),
            ("/to-a-private-name", "leads to 10.0.0.7"),
            ("/to-a-file", "is not an http(s) address"),
            ("/loop", "redirected more than 5 times"),
        ] {
            let e = download(&net, &at(&format!("http://files.example.com{path}")), &out).unwrap_err();
            assert!(e.starts_with("Not saved:") && e.contains(why), "{path}: {e}");
        }
        let seen = asked.lock().unwrap().clone();
        assert!(!seen.iter().any(|p| p.contains("secret")), "the private address was requested: {seen:?}");
        assert_eq!(seen.iter().filter(|p| p.ends_with("/loop")).count(), 6, "the first request and five redirects: {seen:?}");
        assert!(std::fs::read_dir(&out).unwrap().next().is_none(), "nothing is left");

        // A redirect to a public address is followed, also to another host, and the file is saved.
        asked.lock().unwrap().clear();
        let got = download(&net, &at("http://files.example.com/elsewhere"), &out).unwrap();
        assert_eq!((got.path.clone(), got.kind, got.bytes), (out.join("f.png"), "image", PNG.len() as u64));
        assert_eq!(std::fs::read(&got.path).unwrap(), PNG);
        assert_eq!(*asked.lock().unwrap(), ["files.example.com/elsewhere", "other.example.org/moved", "other.example.org/a.png"]);

        // A list or a range in the path is part of the address, not several requests.
        asked.lock().unwrap().clear();
        let e = download(&net, &at("http://files.example.com/n[1-6]{a,b}.png"), &out).unwrap_err();
        assert!(e.contains("404"), "{e}");
        assert_eq!(asked.lock().unwrap().len(), 1, "{:?}", asked.lock().unwrap());
    }
}
