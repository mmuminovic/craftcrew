//! `fake-browser`: a stand-in for a Chromium browser started headless to take a picture of a page
//! (`<browser> --headless=new … --window-size=<w>,<h> --screenshot=<png> file://<page>`), for
//! tests of CraftCrew's `render_html`. Point `CRAFTCREW_BROWSER` at it.
//!
//! It writes a `<w>`×`<h>` PNG of one colour to the `--screenshot` path, when the page's file
//! exists, and never opens a window or the network. Variables:
//! - `FAKE_BROWSER`: `hang` sleeps (the caller's time limit ends it), `fail` exits 1 with a
//!   message, `nothing` exits 0 without a picture, `garbage` writes a file that is no PNG, `half`
//!   writes a PNG of half the height asked for.
//! - `FAKE_BROWSER_LOG`: a file that gets one JSON line per start, `{"args": […]}`.

use std::io::Write as _;
use std::process::ExitCode;

/// What one start of the browser was asked, from its arguments.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shot {
    /// `--screenshot=<path>`.
    pub out: Option<String>,
    /// `--window-size=<w>,<h>`.
    pub size: Option<(u32, u32)>,
    /// The page: the last argument that is not an option.
    pub page: Option<String>,
}

/// [`Shot`] from the arguments after the program's name.
pub fn parse(args: &[String]) -> Shot {
    let mut shot = Shot::default();
    for arg in args {
        if let Some(path) = arg.strip_prefix("--screenshot=") {
            shot.out = Some(path.to_owned());
        } else if let Some(size) = arg.strip_prefix("--window-size=") {
            shot.size = size.split_once(',').and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?)));
        } else if !arg.starts_with("--") {
            shot.page = Some(arg.clone());
        }
    }
    shot
}

/// The file a `file://` address names (percent-encoding undone); `None` for any other address.
pub fn page_file(address: &str) -> Option<std::path::PathBuf> {
    let path = address.strip_prefix("file://")?;
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let hex = |at: usize| bytes.get(at).and_then(|c| (*c as char).to_digit(16)).and_then(|d| u8::try_from(d).ok());
        if b == b'%'
            && let (Some(hi), Some(lo)) = (hex(i + 1), hex(i + 2))
        {
            out.push(hi * 16 + lo);
            i += 3;
        } else {
            out.push(b);
            i += 1;
        }
    }
    String::from_utf8(out).ok().map(std::path::PathBuf::from)
}

/// The program: see the module's description.
pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(log) = std::env::var_os("FAKE_BROWSER_LOG")
        && let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log)
    {
        let _ = writeln!(file, "{}", serde_json::json!({"args": args}));
    }
    let behave = std::env::var("FAKE_BROWSER").unwrap_or_default();
    let shot = parse(&args);
    let (Some(out), Some((width, height)), Some(page)) = (shot.out, shot.size, shot.page) else {
        eprintln!("fake-browser: needs --screenshot=<png>, --window-size=<w>,<h> and a page");
        return ExitCode::from(2);
    };
    match behave.as_str() {
        "hang" => {
            std::thread::sleep(std::time::Duration::from_secs(120));
            return ExitCode::from(1);
        }
        "fail" => {
            eprintln!("fake-browser: cannot start the renderer");
            return ExitCode::from(1);
        }
        "nothing" => return ExitCode::SUCCESS,
        _ => {}
    }
    if !page_file(&page).is_some_and(|file| file.is_file()) {
        eprintln!("fake-browser: {page} is not a file on this computer");
        return ExitCode::from(1);
    }
    let bytes = match behave.as_str() {
        "garbage" => b"<html>not a picture</html>".to_vec(),
        "half" => crate::png::tiny_png(width, (height / 2).max(1), [250, 250, 250, 255]),
        _ => crate::png::tiny_png(width, height, [250, 250, 250, 255]),
    };
    match std::fs::write(&out, bytes) {
        Ok(()) => {
            eprintln!("written to file {out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("fake-browser: {out}: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_of_a_headless_screenshot() {
        let args: Vec<String> =
            ["--headless=new", "--window-size=1080,1350", "--screenshot=/tmp/out.png", "--hide-scrollbars", "file:///s/My%20page.html"]
                .iter()
                .map(|a| (*a).to_owned())
                .collect();
        let shot = parse(&args);
        assert_eq!(shot, Shot { out: Some("/tmp/out.png".into()), size: Some((1080, 1350)), page: Some("file:///s/My%20page.html".into()) });
        assert_eq!(page_file("file:///s/My%20page.html"), Some("/s/My page.html".into()));
        assert_eq!(page_file("file:///s/%C5%A1.html"), Some("/s/š.html".into()));
        assert_eq!(page_file("https://example.com/"), None);
        assert_eq!(parse(&["--window-size=wide".to_owned()]).size, None);
    }
}
