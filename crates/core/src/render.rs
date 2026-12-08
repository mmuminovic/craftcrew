//! The rules of the hub's `render_html`: which page may be rendered into a picture and how big
//! (docs/ARCHITECTURE.md › AI generation). The daemon runs the browser (`craftcrew-daemon`'s
//! `render`).
//!
//! - The page is an HTML or SVG file inside the task's own folders (in a session: the session's
//!   folder), checked after symlinks are followed.
//! - The page stands alone: one that names a network address where a browser would load it (a
//!   tag's attribute, a style sheet, a script) is refused before any browser starts
//!   ([`network_address`]). Addresses in the page's text, XML namespaces and plain links (`<a
//!   href>`) load nothing and are let through. The browser is started with the network closed as
//!   well, for what a scan of the file cannot see (a style sheet next to it, a built address).
//! - The picture is `<name>.png` in the assets folder, never over another file, of exactly the
//!   size asked for ([`MIN_SIDE`]..=[`MAX_SIDE`] a side, at most [`MAX_PIXELS`]).

use std::path::{Path, PathBuf};

/// The smallest and largest side of a picture, in pixels.
pub const MIN_SIDE: u32 = 16;
pub const MAX_SIDE: u32 = 8192;
/// The most pixels of one picture (a 4K frame is 8.3 million).
pub const MAX_PIXELS: u64 = 40_000_000;
/// The largest page file that is read, in bytes.
pub const MAX_PAGE_BYTES: u64 = 20 * 1024 * 1024;
/// The file types a page may be.
pub const PAGE_TYPES: &[&str] = &["html", "htm", "xhtml", "svg"];

/// The arguments of `render_html`, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderArgs {
    /// The page, absolute, with symlinks followed.
    pub page: PathBuf,
    pub width: u32,
    pub height: u32,
    /// The picture's file name without extension (letters, digits, `-`, `_`).
    pub name: String,
}

/// What `render_html` made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    pub path: PathBuf,
    /// The picture's real size, read from the file.
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
}

/// The page `given` names (relative to `base`, the task's folder): an existing HTML or SVG file
/// inside one of `roots`, or why not, for the agent.
pub fn page_path(given: &str, base: &Path, roots: &[PathBuf]) -> Result<PathBuf, String> {
    let given = given.trim();
    if given.is_empty() {
        return Err("`path` is empty: give the HTML or SVG file to render.".to_owned());
    }
    if given.contains("://") && !given.starts_with("file://") {
        return Err(format!(
            "`{given}` is an address, not a file: render_html renders only a file of this task. Write the page into the task's folder first."
        ));
    }
    let given = given.strip_prefix("file://").unwrap_or(given);
    let path = if Path::new(given).is_absolute() { PathBuf::from(given) } else { base.join(given) };
    let real = path.canonicalize().map_err(|_| format!("{} does not exist: write the page first, then render it.", path.display()))?;
    if !real.is_file() {
        return Err(format!("{} is not a file.", path.display()));
    }
    let inside = roots.iter().filter_map(|root| root.canonicalize().ok()).any(|root| real.starts_with(&root));
    if !inside {
        return Err(format!(
            "{} is outside this task's folders: render_html renders only pages inside them (see workspace_info). Copy the page there first.",
            path.display()
        ));
    }
    let ext = real.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    if !PAGE_TYPES.contains(&ext.as_str()) {
        return Err(format!("{} is not a page: render_html renders .html and .svg files.", path.display()));
    }
    Ok(real)
}

/// The picture's size from the tool's `width` and `height`, or why not.
pub fn size(width: Option<i64>, height: Option<i64>) -> Result<(u32, u32), String> {
    let side = |name: &str, value: Option<i64>| -> Result<u32, String> {
        let value = value.ok_or_else(|| format!("`render_html` needs `{name}` (whole pixels)"))?;
        u32::try_from(value)
            .ok()
            .filter(|v| (MIN_SIDE..=MAX_SIDE).contains(v))
            .ok_or_else(|| format!("`{name}` is {value}; it must be between {MIN_SIDE} and {MAX_SIDE} pixels"))
    };
    let (w, h) = (side("width", width)?, side("height", height)?);
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(format!("{w} × {h} is more than {} million pixels: render a smaller picture.", MAX_PIXELS / 1_000_000));
    }
    Ok((w, h))
}

/// The picture's name: `given` (letters, digits, `-`, `_`), or the page's own file name.
pub fn picture_name(given: Option<&str>, page: &Path) -> Result<String, String> {
    if let Some(name) = given.map(str::trim).filter(|n| !n.is_empty()) {
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(format!(
                "`name` \"{name}\" may hold only letters, digits, - and _ (no folders, dots or spaces): the picture goes in the assets folder."
            ));
        }
        return Ok(name.chars().take(80).collect());
    }
    let stem = page.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut name: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).take(60).collect();
    while name.contains("--") {
        name = name.replace("--", "-");
    }
    let name = name.trim_matches('-').to_owned();
    Ok(if name.is_empty() { "render".to_owned() } else { name })
}

/// Why a page that names `address` is refused, for the agent.
pub fn refused(address: &str) -> String {
    format!(
        "The page names a network address ({address}): render_html renders only what is in the task's folders and loads nothing from the network. \
         Save the file with fetch_file (or write it yourself) and link it by a relative path, or put it inline."
    )
}

const SCHEMES: &[&str] = &["http://", "https://", "ws://", "wss://", "ftp://"];
/// XML namespace names: never loaded.
const NAMESPACE_HOST: &str = "http://www.w3.org/";

/// The first network address `page` (HTML or SVG text) would load: in a tag's attribute, a
/// `<style>` or a `<script>`, or an `<?xml-stylesheet?>`. `None`: the page names none there.
///
/// Not loaded, so not counted: the text between tags, comments, the doctype, `xmlns…` and `rdf:…`
/// attributes, `<a href>`, and names under `http://www.w3.org/` (namespaces, also in scripts).
pub fn network_address(page: &str) -> Option<String> {
    // ASCII lowercase keeps every byte offset.
    let lower = page.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let at = |i: usize, what: &str| lower.get(i..).is_some_and(|rest| rest.starts_with(what));
    let find = |from: usize, what: &str| lower.get(from..).and_then(|rest| rest.find(what)).map(|n| from + n);
    let mut i = 0;
    while i < bytes.len() {
        if bytes.get(i) != Some(&b'<') {
            i += 1;
            continue;
        }
        if at(i, "<!--") {
            i = find(i + 4, "-->").map_or(bytes.len(), |end| end + 3);
            continue;
        }
        if at(i, "<?") {
            let end = find(i + 2, "?>").unwrap_or(bytes.len());
            if let Some(found) = in_code(lower.get(i..end).unwrap_or_default(), page.get(i..end).unwrap_or_default()) {
                return Some(found);
            }
            i = end;
            continue;
        }
        let Some(first) = bytes.get(i + 1).copied() else { break };
        if !first.is_ascii_alphabetic() {
            // `</x>`, `<!doctype …>`, or a plain `<` in text.
            i += 1;
            continue;
        }
        // A start tag: its name, then its attributes.
        let mut j = i + 1;
        while bytes.get(j).is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'-' | b'_')) {
            j += 1;
        }
        let tag = lower.get(i + 1..j).unwrap_or_default();
        loop {
            while bytes.get(j).is_some_and(|b| b.is_ascii_whitespace() || *b == b'/') {
                j += 1;
            }
            match bytes.get(j) {
                None => break,
                Some(b'>') => {
                    j += 1;
                    break;
                }
                Some(_) => {}
            }
            let name_start = j;
            while bytes.get(j).is_some_and(|b| !b.is_ascii_whitespace() && !matches!(b, b'=' | b'>' | b'/')) {
                j += 1;
            }
            let attr = lower.get(name_start..j).unwrap_or_default();
            if j == name_start {
                // A stray character: step over it.
                j += 1;
                continue;
            }
            let mut k = j;
            while bytes.get(k).is_some_and(u8::is_ascii_whitespace) {
                k += 1;
            }
            if bytes.get(k) != Some(&b'=') {
                continue;
            }
            k += 1;
            while bytes.get(k).is_some_and(u8::is_ascii_whitespace) {
                k += 1;
            }
            let (start, end) = match bytes.get(k) {
                Some(q @ (b'"' | b'\'')) => {
                    let end = lower.get(k + 1..).and_then(|rest| rest.find(*q as char)).map_or(bytes.len(), |n| k + 1 + n);
                    j = (end + 1).min(bytes.len());
                    (k + 1, end)
                }
                _ => {
                    let mut end = k;
                    while bytes.get(end).is_some_and(|b| !b.is_ascii_whitespace() && *b != b'>') {
                        end += 1;
                    }
                    j = end;
                    (k, end)
                }
            };
            let loads = !(attr.starts_with("xmlns") || attr.starts_with("rdf:") || (tag == "a" && attr == "href"));
            if loads && let Some(found) = in_value(attr, lower.get(start..end).unwrap_or_default(), page.get(start..end).unwrap_or_default()) {
                return Some(found);
            }
        }
        if tag == "script" || tag == "style" {
            let close = format!("</{tag}");
            let end = find(j, &close).unwrap_or(bytes.len());
            if let Some(found) = in_code(lower.get(j..end).unwrap_or_default(), page.get(j..end).unwrap_or_default()) {
                return Some(found);
            }
            j = end;
        }
        i = j.max(i + 1);
    }
    None
}

/// A network address in an attribute's value (`lower`: lowercased, `original`: as written).
fn in_value(attr: &str, lower: &str, original: &str) -> Option<String> {
    if let Some(found) = in_code(lower, original) {
        return Some(found);
    }
    // `//host/file`: the scheme of the page, which a browser would still ask a server for.
    let parts: Vec<&str> = if matches!(attr, "srcset" | "imagesrcset") { lower.split(',').collect() } else { vec![lower] };
    let mut offset = 0;
    for part in parts {
        let lead = part.len() - part.trim_start().len();
        if part.trim_start().starts_with("//") {
            return Some(shown(original.get(offset + lead..).unwrap_or_default()));
        }
        offset += part.len() + 1;
    }
    None
}

/// A network address in a style sheet, a script or an attribute's value.
fn in_code(lower: &str, original: &str) -> Option<String> {
    let mut from = 0;
    while let Some((at, _)) = SCHEMES.iter().filter_map(|s| lower.get(from..).and_then(|rest| rest.find(s)).map(|n| (from + n, *s))).min() {
        if !lower.get(at..).is_some_and(|rest| rest.starts_with(NAMESPACE_HOST)) {
            return Some(shown(original.get(at..).unwrap_or_default()));
        }
        from = at + NAMESPACE_HOST.len();
    }
    for opener in ["url(//", "url(\"//", "url('//", "@import \"//", "@import '//"] {
        if let Some(at) = lower.find(opener) {
            let start = at + opener.len() - 2;
            return Some(shown(original.get(start..).unwrap_or_default()));
        }
    }
    None
}

/// An address as told to the agent: up to its end, at most 120 characters.
fn shown(from: &str) -> String {
    from.chars().take_while(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | ')' | '<' | '>' | '`' | ',' | ';')).take(120).collect()
}

/// Width and height of a PNG, from its first bytes; `None`: not a PNG.
pub fn png_size(head: &[u8]) -> Option<(u32, u32)> {
    if head.get(..8)? != b"\x89PNG\r\n\x1a\n" || head.get(12..16)? != b"IHDR" {
        return None;
    }
    let number = |range: std::ops::Range<usize>| head.get(range).and_then(|b| <[u8; 4]>::try_from(b).ok()).map(u32::from_be_bytes);
    Some((number(16..20)?, number(20..24)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_inside_the_tasks_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let task = tmp.path().join("session");
        let assets = task.join("assets");
        let outside = tmp.path().join("elsewhere");
        std::fs::create_dir_all(&assets).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(task.join("poster.html"), "<p>hi</p>").unwrap();
        std::fs::write(assets.join("chart.SVG"), "<svg/>").unwrap();
        std::fs::write(task.join("notes.md"), "x").unwrap();
        std::fs::write(outside.join("secret.html"), "<p>no</p>").unwrap();
        let roots = [task.clone(), assets.clone()];
        let real = |p: &Path| p.canonicalize().unwrap();

        assert_eq!(page_path("poster.html", &task, &roots).unwrap(), real(&task.join("poster.html")));
        assert_eq!(page_path("assets/chart.SVG", &task, &roots).unwrap(), real(&assets.join("chart.SVG")));
        let absolute = task.join("poster.html");
        assert_eq!(page_path(absolute.to_str().unwrap(), &task, &roots).unwrap(), real(&absolute));
        assert_eq!(page_path(&format!("file://{}", absolute.display()), &task, &roots).unwrap(), real(&absolute));

        let no = |given: &str| page_path(given, &task, &roots).unwrap_err();
        assert!(no(outside.join("secret.html").to_str().unwrap()).contains("outside this task's folders"));
        assert!(no("../elsewhere/secret.html").contains("outside this task's folders"));
        assert!(no("missing.html").contains("does not exist"));
        assert!(no("notes.md").contains("is not a page"));
        assert!(no("assets").contains("is not a file"));
        assert!(no("https://example.com/page.html").contains("is an address, not a file"));
        assert!(no("  ").contains("is empty"));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_task_is_followed_and_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let task = tmp.path().join("task");
        std::fs::create_dir_all(&task).unwrap();
        let outside = tmp.path().join("private.html");
        std::fs::write(&outside, "<p>no</p>").unwrap();
        std::os::unix::fs::symlink(&outside, task.join("page.html")).unwrap();
        let err = page_path("page.html", &task, std::slice::from_ref(&task)).unwrap_err();
        assert!(err.contains("outside this task's folders"), "{err}");
    }

    #[test]
    fn sizes_and_names() {
        assert_eq!(size(Some(1080), Some(1350)), Ok((1080, 1350)));
        assert_eq!(size(Some(16), Some(8192)), Ok((16, 8192)));
        assert!(size(None, Some(10)).unwrap_err().contains("needs `width`"));
        assert!(size(Some(1080), None).unwrap_err().contains("needs `height`"));
        assert!(size(Some(8), Some(100)).unwrap_err().contains("between 16 and 8192"));
        assert!(size(Some(100), Some(-5)).unwrap_err().contains("`height` is -5"));
        assert!(size(Some(9000), Some(100)).unwrap_err().contains("between 16 and 8192"));
        assert!(size(Some(8000), Some(8000)).unwrap_err().contains("more than 40 million pixels"));

        assert_eq!(picture_name(Some("hero_v2"), Path::new("/x/poster.html")).unwrap(), "hero_v2");
        assert_eq!(picture_name(None, Path::new("/x/My poster (final).html")).unwrap(), "My-poster-final");
        assert_eq!(picture_name(Some("  "), Path::new("/x/chart.svg")).unwrap(), "chart");
        assert_eq!(picture_name(None, Path::new("/x/….html")).unwrap(), "render");
        assert!(picture_name(Some("../out"), Path::new("/x/a.html")).unwrap_err().contains("only letters, digits"));
    }

    #[test]
    fn a_page_that_would_load_from_the_network_is_named() {
        let found = |page: &str| network_address(page);
        assert_eq!(found(r#"<img src="https://cdn.example.com/a.png">"#).as_deref(), Some("https://cdn.example.com/a.png"));
        assert_eq!(found("<IMG SRC=HTTP://Example.com/A.png>").as_deref(), Some("HTTP://Example.com/A.png"));
        assert_eq!(
            found(r#"<link rel="stylesheet" href='//fonts.example.com/css?family=Inter'>"#).as_deref(),
            Some("//fonts.example.com/css?family=Inter")
        );
        assert_eq!(found(r#"<img srcset="a.png 1x, //cdn.example.com/b.png 2x">"#).as_deref(), Some("//cdn.example.com/b.png"));
        assert_eq!(found(r#"<div style="background:url(https://x.example/bg.jpg)">"#).as_deref(), Some("https://x.example/bg.jpg"));
        assert_eq!(found("<style>@import url('https://fonts.example/css');</style>").as_deref(), Some("https://fonts.example/css"));
        assert_eq!(found("<style>body{background:url(//cdn.example/x.png)}</style>").as_deref(), Some("//cdn.example/x.png"));
        assert_eq!(found("<script>fetch('http://127.0.0.1:7990/')</script>").as_deref(), Some("http://127.0.0.1:7990/"));
        assert_eq!(found("<script src=\"https://cdn.example/chart.js\"></script>").as_deref(), Some("https://cdn.example/chart.js"));
        assert_eq!(found("<script>new WebSocket('wss://x.example/s')</script>").as_deref(), Some("wss://x.example/s"));
        assert_eq!(found("<?xml-stylesheet href=\"http://x.example/s.css\"?><svg/>").as_deref(), Some("http://x.example/s.css"));
        assert_eq!(found("<svg><image xlink:href=\"https://x.example/p.png\"/></svg>").as_deref(), Some("https://x.example/p.png"));
        assert_eq!(
            found("<p title='a > b'><img src=\"https://x.example/after-a-quoted-bracket.png\"></p>").as_deref(),
            Some("https://x.example/after-a-quoted-bracket.png")
        );
        assert_eq!(found("<meta http-equiv=refresh content='0; url=https://x.example/'>").as_deref(), Some("https://x.example/"));
    }

    #[test]
    fn what_loads_nothing_is_let_through() {
        let pages = [
            // Local files, inline data, anchors.
            r##"<img src="photo.png"><img src="./assets/a.jpg"><img src="data:image/png;base64,AAAA"><a href="#top">up</a>"##,
            // The address as text on a poster, and a plain link.
            "<h1>Visit https://shop.example.com today</h1><a href=\"https://shop.example.com\">shop</a>",
            // Namespaces, the doctype and Inkscape's metadata in an SVG.
            "<?xml version=\"1.0\"?><!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">\
             <svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\">\
             <metadata><cc:license rdf:resource=\"http://creativecommons.org/licenses/by/4.0/\"/></metadata><use xlink:href=\"#a\"/></svg>",
            // A script that builds SVG, a comment, a comparison in text.
            "<script>const NS = 'http://www.w3.org/2000/svg'; document.createElementNS(NS, 'rect'); // a comment</script>",
            "<!-- was <img src=\"https://old.example/x.png\"> --><p>1 < 2 and 3 > 2</p>",
            "<style>body{background:url(bg.png)} /* 16 // 9 */</style>",
            "",
            "<",
            "<img src=",
        ];
        for page in pages {
            assert_eq!(network_address(page), None, "{page}");
        }
    }

    #[test]
    fn the_size_of_a_png() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend_from_slice(&1080u32.to_be_bytes());
        png.extend_from_slice(&1350u32.to_be_bytes());
        assert_eq!(png_size(&png), Some((1080, 1350)));
        assert_eq!(png_size(png.get(..20).unwrap()), None);
        assert_eq!(png_size(b"<html>"), None);
    }
}
