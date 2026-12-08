//! The file commands of the official command line programs, as stand-ins: what `fake-craft` does
//! when it is started as `photocraft-cli convert|run|batch` or `lightcraft-cli render`. The
//! arguments are the real programs' (their `--help`); the pictures are not: an input must be a
//! PNG (anything else "cannot be read", which is how a test makes one input fail), and a result
//! is a one-colour PNG of the size the real program would write, whatever its extension.
//!
//! ```text
//! photocraft-cli convert [--format EXT] [--quality 1-100] <IN> <OUT>
//! photocraft-cli run <FILE> [--cmd ID [--params JSON]]… --out <FILE> [--format EXT] [--quality 1-100]
//! photocraft-cli batch --actions <FILE> --in <DIR> --out <DIR> [--action NAME] [--error-log FILE]
//!                      [--format EXT] [--quality 1-100] [--stop-on-error]
//! lightcraft-cli render <IN> -o <OUT> [--preset ID] [--settings FILE] [--size N] [--quality Q]
//! ```
//!
//! - `run` knows `file.automate.fitImage {width, height, dontEnlarge}`, `image.imageSize {width,
//!   height}` and `image.crop {x, y, width, height, targetWidth, targetHeight}`; another id fails.
//! - `render` with `--preset missing` fails, as an unknown preset does.
//! - `FAKE_CLI_SLEEP_MS`: each command waits this long first (a batch that can be cancelled).
//! - Each start is a line `{"cli": "<app>-cli", "args": […]}` in `FAKE_CRAFT_LOG`.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use craftcrew_proto::CraftApp;
use serde_json::{Value, json};

use crate::png::{png_size, tiny_png};

/// The first arguments that are file commands of `app`'s program.
pub fn is_file_command(app: CraftApp, first: &str) -> bool {
    match app {
        CraftApp::PhotoCraft => matches!(first, "convert" | "run" | "batch"),
        CraftApp::LightCraft => first == "render",
        _ => false,
    }
}

/// Run `args` as `<app>-cli`; an error is what the program prints before it exits with 1.
pub fn run(app: CraftApp, args: &[String]) -> Result<(), String> {
    if let Some(path) = std::env::var_os("FAKE_CRAFT_LOG").filter(|p| !p.is_empty())
        && let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path)
    {
        // One write for the whole line: several of these run at once and append to one file.
        let line = format!("{}\n", json!({"cli": format!("{app}-cli"), "args": args}));
        let _ = file.write_all(line.as_bytes());
    }
    if let Some(ms) = std::env::var("FAKE_CLI_SLEEP_MS").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("convert") => convert(rest),
        Some("run") => run_commands(rest),
        Some("batch") => batch(rest),
        Some("render") => render(rest),
        other => Err(format!("unknown command {other:?}")),
    }
}

/// Options with a value, and the plain arguments, of one command line.
struct Parsed {
    options: Vec<(String, String)>,
    plain: Vec<String>,
}

impl Parsed {
    fn of(args: &[String], with_value: &[&str], switches: &[&str]) -> Result<Self, String> {
        let (mut options, mut plain) = (Vec::new(), Vec::new());
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            if with_value.contains(&arg.as_str()) {
                let value = it.next().ok_or_else(|| format!("a value is required for '{arg}'"))?;
                options.push((arg.clone(), value.clone()));
            } else if switches.contains(&arg.as_str()) {
            } else if arg.starts_with('-') && arg.len() > 1 {
                return Err(format!("unexpected argument '{arg}'"));
            } else {
                plain.push(arg.clone());
            }
        }
        Ok(Self { options, plain })
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.options.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    fn quality(&self) -> Result<(), String> {
        match self.get("--quality").map(str::parse::<u32>) {
            None | Some(Ok(1..=100)) => Ok(()),
            _ => Err("--quality is 1-100".into()),
        }
    }
}

/// The size of the picture at `path`.
fn size_of(path: &Path) -> Result<(u32, u32), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    png_size(&bytes).ok_or_else(|| format!("{}: not an image this program reads", path.display()))
}

fn write(path: &Path, (width, height): (u32, u32)) -> Result<(), String> {
    if path.parent().is_some_and(|dir| !dir.as_os_str().is_empty() && !dir.is_dir()) {
        return Err(format!("{}: its folder does not exist", path.display()));
    }
    std::fs::write(path, tiny_png(width.max(1), height.max(1), [40, 90, 160, 255])).map_err(|e| format!("{}: {e}", path.display()))
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

fn convert(args: &[String]) -> Result<(), String> {
    let p = Parsed::of(args, &["--format", "--quality"], &["--no-gpu", "--gpu"])?;
    p.quality()?;
    let [input, output] = p.plain.as_slice() else { return Err("usage: convert [OPTIONS] <IN> <OUT>".into()) };
    let (input, output) = (Path::new(input), Path::new(output));
    if same_file(input, output) {
        return Err("the output is the input file; --in-place allows it".into());
    }
    write(output, size_of(input)?)
}

/// A picture of `size` after the engine command `id`.
fn apply(id: &str, params: &Value, (w, h): (u32, u32)) -> Result<(u32, u32), String> {
    let px = |key: &str| params.get(key).and_then(Value::as_f64).filter(|v| *v >= 1.0).map(|v| v.round() as u32);
    match id {
        "file.automate.fitImage" => {
            let (bw, bh) = px("width").zip(px("height")).ok_or("file.automate.fitImage needs width and height")?;
            let scale = (f64::from(bw) / f64::from(w)).min(f64::from(bh) / f64::from(h));
            if scale >= 1.0 && params.get("dontEnlarge").and_then(Value::as_bool) == Some(true) {
                return Ok((w, h));
            }
            Ok((((f64::from(w) * scale).round() as u32).max(1), ((f64::from(h) * scale).round() as u32).max(1)))
        }
        "image.imageSize" => px("width").zip(px("height")).ok_or_else(|| "image.imageSize needs width and height".to_owned()),
        "image.crop" => {
            let area = px("width").zip(px("height")).ok_or("image.crop needs x, y, width and height")?;
            let (x, y) = (params.get("x").and_then(Value::as_f64).unwrap_or(0.0), params.get("y").and_then(Value::as_f64).unwrap_or(0.0));
            if x < 0.0 || y < 0.0 || x + f64::from(area.0) > f64::from(w) || y + f64::from(area.1) > f64::from(h) {
                return Err(format!("image.crop: the area is outside the {w} × {h} picture"));
            }
            Ok(px("targetWidth").zip(px("targetHeight")).unwrap_or(area))
        }
        other => Err(format!("unknown command id: {other}")),
    }
}

fn run_commands(args: &[String]) -> Result<(), String> {
    let p = Parsed::of(args, &["--cmd", "--params", "--out", "--format", "--quality", "--new"], &["--no-gpu", "--gpu"])?;
    p.quality()?;
    let [input] = p.plain.as_slice() else { return Err("give exactly one of <FILE> or --new".into()) };
    let input = Path::new(input);
    let mut size = size_of(input)?;
    // `--params` belongs to the `--cmd` before it.
    let mut commands: Vec<(String, Value)> = Vec::new();
    for (name, value) in &p.options {
        match name.as_str() {
            "--cmd" => commands.push((value.clone(), json!({}))),
            "--params" => {
                let last = commands.last_mut().ok_or("--params without a --cmd before it")?;
                last.1 = serde_json::from_str(value).map_err(|e| format!("--params is not JSON: {e}"))?;
            }
            _ => {}
        }
    }
    for (id, params) in &commands {
        size = apply(id, params, size)?;
        println!("{}", json!({"command": id, "result": {"width": size.0, "height": size.1}}));
    }
    match p.get("--out").map(Path::new) {
        Some(out) if same_file(input, out) => Err("the --out is the <FILE>; --in-place allows it".into()),
        Some(out) => write(out, size),
        None if commands.is_empty() => Err("give at least one --cmd or --out".into()),
        None => Ok(()),
    }
}

/// The steps of an action list: `[id, params]` pairs, `{"command": id, "params": {…}}` objects or
/// bare ids, as a list or wrapped in `{"steps": […]}`.
fn steps(actions: &Value) -> Result<Vec<(String, Value)>, String> {
    let list = actions.as_array().or_else(|| actions.get("steps").and_then(Value::as_array)).ok_or("the action list is not a list of steps")?;
    list.iter()
        .map(|step| match step {
            Value::String(id) => Ok((id.clone(), json!({}))),
            Value::Array(pair) => {
                let id = pair.first().and_then(Value::as_str).ok_or("a step has no command id")?;
                Ok((id.to_owned(), pair.get(1).cloned().unwrap_or_else(|| json!({}))))
            }
            Value::Object(o) => {
                let id = o.get("command").and_then(Value::as_str).ok_or("a step has no command id")?;
                Ok((id.to_owned(), o.get("params").cloned().unwrap_or_else(|| json!({}))))
            }
            _ => Err("a step is neither an id, a pair nor an object".to_owned()),
        })
        .collect()
}

fn batch(args: &[String]) -> Result<(), String> {
    let p = Parsed::of(
        args,
        &["--actions", "--action", "--in", "--out", "--error-log", "--format", "--quality", "--naming"],
        &["--stop-on-error", "--no-gpu", "--gpu"],
    )?;
    p.quality()?;
    let need = |name: &str| p.get(name).map(PathBuf::from).ok_or_else(|| format!("the following required argument was not provided: {name}"));
    let (actions, input, output) = (need("--actions")?, need("--in")?, need("--out")?);
    let text = std::fs::read_to_string(&actions).map_err(|e| format!("{}: {e}", actions.display()))?;
    let steps = steps(&serde_json::from_str(&text).map_err(|e| format!("{}: {e}", actions.display()))?)?;
    if same_file(&input, &output) {
        return Err("the --out folder is the --in folder; --in-place allows it".into());
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(&input)
        .map_err(|e| format!("{}: {e}", input.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    let stop = args.iter().any(|a| a == "--stop-on-error");
    let mut failed = Vec::new();
    for file in &files {
        let one = || -> Result<(), String> {
            let mut size = size_of(file)?;
            for (id, params) in &steps {
                size = apply(id, params, size)?;
            }
            let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("image");
            let ext = p
                .get("--format")
                .map(str::to_owned)
                .or_else(|| file.extension().and_then(|e| e.to_str()).map(str::to_owned))
                .unwrap_or_else(|| "png".into());
            write(&output.join(format!("{stem}.{ext}")), size)
        };
        if let Err(e) = one() {
            eprintln!("{e}");
            failed.push(format!("{}: {e}", file.display()));
            if stop {
                break;
            }
        }
    }
    if let Some(log) = p.get("--error-log").filter(|_| !failed.is_empty()) {
        std::fs::write(log, failed.join("\n") + "\n").map_err(|e| format!("{log}: {e}"))?;
    }
    if failed.is_empty() { Ok(()) } else { Err(format!("{} of {} inputs failed", failed.len(), files.len())) }
}

fn render(args: &[String]) -> Result<(), String> {
    let p = Parsed::of(args, &["-o", "--output", "--preset", "--settings", "--size", "--quality", "--set", "--opt"], &[])?;
    p.quality()?;
    let [input] = p.plain.as_slice() else { return Err("usage: lightcraft-cli render <IN> -o <OUT> [OPTIONS]".into()) };
    let out = p.get("-o").or_else(|| p.get("--output")).ok_or("render needs -o <OUT>")?;
    if p.get("--preset") == Some("missing") {
        return Err("unknown preset: missing".into());
    }
    if let Some(settings) = p.get("--settings")
        && !Path::new(settings).is_file()
    {
        return Err(format!("{settings}: no such settings file"));
    }
    let (w, h) = size_of(Path::new(input))?;
    let size = match p.get("--size").map(str::parse::<u32>) {
        None => (w, h),
        Some(Ok(edge)) if edge >= 1 => apply("file.automate.fitImage", &json!({"width": edge, "height": edge, "dontEnlarge": true}), (w, h))?,
        Some(_) => return Err("--size is the long edge in pixels".into()),
    };
    write(Path::new(out), size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    fn picture(dir: &Path, name: &str, w: u32, h: u32) -> String {
        let path = dir.join(name);
        std::fs::write(&path, tiny_png(w, h, [1, 2, 3, 255])).unwrap();
        path.display().to_string()
    }

    fn size(path: &Path) -> (u32, u32) {
        png_size(&std::fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn convert_keeps_the_size_and_refuses_the_input_as_output() {
        let tmp = tempfile::tempdir().unwrap();
        let a = picture(tmp.path(), "a.png", 40, 30);
        let out = tmp.path().join("a.jpg");
        run(CraftApp::PhotoCraft, &args(&["convert", "--format", "jpg", "--quality", "80", &a, out.to_str().unwrap()])).unwrap();
        assert_eq!(size(&out), (40, 30));
        assert!(run(CraftApp::PhotoCraft, &args(&["convert", &a, &a])).unwrap_err().contains("--in-place"));
        assert!(run(CraftApp::PhotoCraft, &args(&["convert", "--quality", "0", &a, out.to_str().unwrap()])).is_err());
        let text = tmp.path().join("notes.png");
        std::fs::write(&text, "not a picture").unwrap();
        assert!(run(CraftApp::PhotoCraft, &args(&["convert", text.to_str().unwrap(), out.to_str().unwrap()])).unwrap_err().contains("not an image"));
    }

    #[test]
    fn run_fits_crops_and_sizes() {
        let tmp = tempfile::tempdir().unwrap();
        let a = picture(tmp.path(), "a.png", 40, 30);
        let out = tmp.path().join("out.png");
        let run_with = |cmd: &str, params: &str| {
            run(CraftApp::PhotoCraft, &args(&["run", &a, "--cmd", cmd, "--params", params, "--out", out.to_str().unwrap()])).map(|()| size(&out))
        };
        assert_eq!(run_with("file.automate.fitImage", r#"{"width": 20, "height": 20, "dontEnlarge": true}"#), Ok((20, 15)));
        assert_eq!(run_with("file.automate.fitImage", r#"{"width": 80, "height": 80, "dontEnlarge": true}"#), Ok((40, 30)));
        assert_eq!(run_with("file.automate.fitImage", r#"{"width": 80, "height": 80}"#), Ok((80, 60)));
        assert_eq!(run_with("image.crop", r#"{"x": 5, "y": 0, "width": 30, "height": 30, "targetWidth": 10, "targetHeight": 10}"#), Ok((10, 10)));
        assert!(run_with("image.crop", r#"{"x": 20, "y": 0, "width": 30, "height": 30}"#).unwrap_err().contains("outside"));
        assert!(run_with("filter.unknown", "{}").unwrap_err().contains("unknown command id"));
    }

    #[test]
    fn batch_plays_the_steps_on_a_folder_and_logs_what_failed() {
        let tmp = tempfile::tempdir().unwrap();
        let (input, output) = (tmp.path().join("in"), tmp.path().join("out"));
        std::fs::create_dir_all(&input).unwrap();
        std::fs::create_dir_all(&output).unwrap();
        picture(&input, "a.png", 40, 30);
        picture(&input, "b.png", 30, 40);
        std::fs::write(input.join("c.png"), "broken").unwrap();
        let actions = tmp.path().join("actions.json");
        std::fs::write(&actions, r#"[["file.automate.fitImage", {"width": 10, "height": 10}], "image.unknown"]"#).unwrap();
        let log = tmp.path().join("errors.txt");
        let line = |actions: &Path| {
            args(&[
                "batch",
                "--actions",
                actions.to_str().unwrap(),
                "--in",
                input.to_str().unwrap(),
                "--out",
                output.to_str().unwrap(),
                "--error-log",
                log.to_str().unwrap(),
                "--format",
                "jpg",
            ])
        };
        assert!(run(CraftApp::PhotoCraft, &line(&actions)).unwrap_err().contains("3 of 3"));
        std::fs::write(&actions, r#"{"steps": [{"command": "file.automate.fitImage", "params": {"width": 10, "height": 10}}]}"#).unwrap();
        assert!(run(CraftApp::PhotoCraft, &line(&actions)).unwrap_err().contains("1 of 3"));
        assert_eq!((size(&output.join("a.jpg")), size(&output.join("b.jpg"))), ((10, 8), (8, 10)));
        assert!(!output.join("c.jpg").exists());
        assert!(std::fs::read_to_string(&log).unwrap().contains("c.png: "));
    }

    #[test]
    fn render_takes_a_long_edge_and_a_preset() {
        let tmp = tempfile::tempdir().unwrap();
        let a = picture(tmp.path(), "a.png", 40, 30);
        let out = tmp.path().join("a.jpg");
        run(CraftApp::LightCraft, &args(&["render", &a, "-o", out.to_str().unwrap(), "--preset", "bw", "--size", "20", "--quality", "90"])).unwrap();
        assert_eq!(size(&out), (20, 15));
        assert!(
            run(CraftApp::LightCraft, &args(&["render", &a, "-o", out.to_str().unwrap(), "--preset", "missing"]))
                .unwrap_err()
                .contains("unknown preset")
        );
        assert!(is_file_command(CraftApp::LightCraft, "render") && is_file_command(CraftApp::PhotoCraft, "batch"));
        assert!(!is_file_command(CraftApp::PhotoCraft, "render") && !is_file_command(CraftApp::PhotoCraft, "mcp"));
    }
}
