//! What the hub's `generate_image` needs that is not the generator itself: the checked arguments,
//! the prompt the generator gets, and the log of what was made (docs/ARCHITECTURE.md › AI
//! generation).
//!
//! A picture from a prompt is made only by an agent CLI's own image tool, on that agent's
//! subscription: the daemon starts a short run of it (`craftcrew_daemon::generate`), copies the
//! picture into `assets/generated/` and writes who made it, from which prompt and when into
//! `GENERATED.md` there. No image service is called and no key is held.

use std::path::{Path, PathBuf};

use craftcrew_proto::AgentKind;

/// Most characters of one prompt.
pub const MAX_PROMPT_CHARS: usize = 4000;
/// Most reference pictures of one call.
pub const MAX_REFERENCES: usize = 4;
/// The largest reference picture, in bytes.
pub const MAX_REFERENCE_BYTES: u64 = 20 * 1024 * 1024;
/// The largest picture a generator may hand back, in bytes.
pub const MAX_PICTURE_BYTES: u64 = 50 * 1024 * 1024;
/// How many pictures one message may make before the user is asked, when nothing says otherwise
/// (`images.max_per_message`).
pub const MAX_PER_MESSAGE: u32 = 8;
/// The log in `assets/generated/`: one entry per picture.
pub const LOG: &str = "GENERATED.md";
/// The action an approval for one more picture is asked under, and its row in the audit.
pub const ACTION: &str = "generate_image";
/// The formats a generated picture and a reference may have (as `image_info` names them), with
/// the extension each is saved under.
pub const FORMATS: &[(&str, &str)] = &[("png", "png"), ("jpeg", "jpg"), ("webp", "webp")];

/// The shape asked for. A generator chooses its own pixel size (Codex gave 1254 × 1254 for a
/// square), so this is a wish it gets in words; the answer says what the picture really is, and
/// an exact size is cut in the app or with a media tool afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shape {
    /// The generator chooses.
    #[default]
    Auto,
    Square,
    Landscape,
    Portrait,
}

impl Shape {
    pub const NAMES: &'static [&'static str] = &["auto", "square", "landscape", "portrait"];

    /// From the tool's `size`: a name, a ratio (`1:1`, `3:2`, `16:9`, `2:3`, `9:16`, …) or pixels
    /// (`1536x1024`).
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim().to_ascii_lowercase();
        match text.as_str() {
            "" | "auto" => return Ok(Self::Auto),
            "square" => return Ok(Self::Square),
            "landscape" | "wide" | "horizontal" => return Ok(Self::Landscape),
            "portrait" | "tall" | "vertical" => return Ok(Self::Portrait),
            _ => {}
        }
        let sides = text.split_once([':', 'x', '×', '/']).and_then(|(w, h)| Some((w.trim().parse::<f64>().ok()?, h.trim().parse::<f64>().ok()?)));
        match sides {
            Some((w, h)) if w > 0.0 && h > 0.0 => {
                let ratio = w / h;
                Ok(if (0.95..=1.05).contains(&ratio) {
                    Self::Square
                } else if ratio > 1.0 {
                    Self::Landscape
                } else {
                    Self::Portrait
                })
            }
            _ => {
                Err(format!("unknown `size` \"{text}\": auto, square, landscape or portrait (or a ratio such as 16:9, or pixels such as 1536x1024)"))
            }
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Square => "square",
            Self::Landscape => "landscape",
            Self::Portrait => "portrait",
        }
    }

    /// The sentence the generator gets about the shape; `None`: it chooses.
    fn wish(self) -> Option<&'static str> {
        match self {
            Self::Auto => None,
            Self::Square => Some("Make it square (1:1)."),
            Self::Landscape => Some("Make it landscape (3:2, wider than tall)."),
            Self::Portrait => Some("Make it portrait (2:3, taller than wide)."),
        }
    }

    /// Whether a picture of `width` × `height` pixels has this shape.
    pub fn fits(self, width: u32, height: u32) -> bool {
        let ratio = f64::from(width.max(1)) / f64::from(height.max(1));
        match self {
            Self::Auto => true,
            Self::Square => (0.95..=1.05).contains(&ratio),
            Self::Landscape => ratio > 1.05,
            Self::Portrait => ratio < 0.95,
        }
    }
}

/// The arguments of `generate_image`, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateArgs {
    pub prompt: String,
    /// Pictures of the task to go by (the product, a person, a style), absolute.
    pub references: Vec<PathBuf>,
    pub shape: Shape,
    /// The file name without extension (letters, digits, `-`, `_`).
    pub name: String,
}

/// What a message may still make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageBudget {
    /// Generation is on for the task (`images.generate`, or its session's choice).
    pub allowed: bool,
    /// How many pictures its message has made so far.
    pub made: u32,
    /// How many it may make before the user is asked.
    pub max: u32,
}

impl Default for ImageBudget {
    fn default() -> Self {
        Self { allowed: true, made: 0, max: MAX_PER_MESSAGE }
    }
}

/// A picture that was made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    /// `png`, `jpeg` or `webp`.
    pub format: String,
    /// Whose image tool made it.
    pub generator: AgentKind,
    pub generator_version: Option<String>,
    /// How long the generator took.
    pub seconds: u32,
}

/// The generator's name for people.
pub const fn generator_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude Code",
        AgentKind::Codex => "Codex",
        AgentKind::Gemini => "Antigravity",
    }
}

/// The prompt from the tool's `prompt`, or why not.
pub fn prompt(given: &str) -> Result<String, String> {
    let text = given.trim();
    if text.is_empty() {
        return Err("`prompt` is empty: describe the picture (subject, setting, light, framing, style).".to_owned());
    }
    let chars = text.chars().count();
    if chars > MAX_PROMPT_CHARS {
        return Err(format!("`prompt` has {chars} characters; at most {MAX_PROMPT_CHARS}. Say what the picture shows, not the whole brief."));
    }
    Ok(text.to_owned())
}

/// The picture's name: `given` (letters, digits, `-`, `_`), or `image`.
pub fn picture_name(given: Option<&str>) -> Result<String, String> {
    let Some(name) = given.map(str::trim).filter(|n| !n.is_empty()) else { return Ok("image".to_owned()) };
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(format!(
            "`name` \"{name}\" may hold only letters, digits, - and _ (no folders, dots or spaces): the picture goes in assets/generated."
        ));
    }
    Ok(name.chars().take(80).collect())
}

/// The extension a picture of `format` (as `image_info` names it) is saved under; `None`: not a
/// format a generated picture or a reference may have.
pub fn extension(format: &str) -> Option<&'static str> {
    FORMATS.iter().find(|(f, _)| *f == format).map(|(_, ext)| *ext)
}

/// The reference picture `given` names (relative to `base`, the task's folder): an existing PNG,
/// JPEG or WebP inside one of `roots`, or why not, for the agent.
pub fn reference_path(given: &str, base: &Path, roots: &[PathBuf]) -> Result<PathBuf, String> {
    let given = given.trim();
    if given.is_empty() {
        return Err("a reference is empty: give the picture's path.".to_owned());
    }
    if given.contains("://") {
        return Err(format!("`{given}` is an address, not a file: save it with fetch_file first, then pass the saved path."));
    }
    let path = if Path::new(given).is_absolute() { PathBuf::from(given) } else { base.join(given) };
    let real = path.canonicalize().map_err(|_| format!("the reference {} does not exist.", path.display()))?;
    if !real.is_file() {
        return Err(format!("the reference {} is not a file.", path.display()));
    }
    if !roots.iter().filter_map(|root| root.canonicalize().ok()).any(|root| real.starts_with(&root)) {
        return Err(format!(
            "the reference {} is outside this task's folders and its material: only pictures inside them go to the generator (see workspace_info).",
            path.display()
        ));
    }
    let info = crate::image_info::read(&real).map_err(|e| format!("the reference {} is not a picture the generator takes ({e}).", path.display()))?;
    if extension(info.format).is_none() {
        return Err(format!(
            "the reference {} is a {} file: the generator takes PNG, JPEG and WebP. Export it as PNG first.",
            path.display(),
            info.format
        ));
    }
    if info.bytes > MAX_REFERENCE_BYTES {
        return Err(format!(
            "the reference {} is {} MB; at most {} MB. Export a smaller copy.",
            path.display(),
            info.bytes / 1_048_576,
            MAX_REFERENCE_BYTES / 1_048_576
        ));
    }
    Ok(real)
}

/// What the generator's run is told: make this one picture and nothing else. It names no tool of
/// one CLI, so it holds for any generator; the references are attached by the caller.
pub fn generator_prompt(args: &GenerateArgs) -> String {
    let mut text = String::from(
        "Make exactly one picture with your own built-in image generation tool (your `imagegen` skill says how to call it; you may read \
         that skill), from the description below, and do nothing else: run no other command, write no file or code, search nothing, ask \
         nothing, and make no second picture. Do not draw it with code or SVG.\n",
    );
    if let Some(wish) = args.shape.wish() {
        text.push_str(wish);
        text.push('\n');
    }
    match args.references.len() {
        0 => {}
        1 => text.push_str("The attached picture is a reference: keep what the description says to keep from it.\n"),
        n => text.push_str(&format!(
            "The {n} attached pictures are references, in the order the description names them: keep what it says to keep from each.\n"
        )),
    }
    text.push_str(
        "Leave the file where the tool saved it: do not move, copy, rename or convert it, and do not look for it. Then answer with the \
         file's full path on a line of its own when the tool told you the path, else with the one word `DONE`, and nothing more. Only if \
         no picture was made, answer with one line that starts with `CANNOT:` and says why.\n\n\
         Description:\n",
    );
    text.push_str(&args.prompt);
    text.push('\n');
    text
}

/// Why the generator said it could not, when its answer is a `CANNOT:` line.
pub fn cannot(answer: &str) -> Option<String> {
    answer.lines().map(str::trim).find_map(|l| l.strip_prefix("CANNOT:")).map(|why| why.trim().to_owned())
}

/// One entry of [`LOG`]: the file, who made it, when, from which prompt and references.
pub fn log_entry(made: &Generated, args: &GenerateArgs, when: &str) -> String {
    let file = made.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let version = made.generator_version.as_deref().map_or_else(String::new, |v| format!(" {v}"));
    let mut entry = format!(
        "## {file}\n\n- Made: {when}, by {}{version} (its own image tool, on its subscription), in {} s\n- Size: {} × {} px, {}",
        generator_name(made.generator),
        made.seconds,
        made.width,
        made.height,
        made.format
    );
    if args.shape != Shape::Auto {
        entry.push_str(&format!(" (asked for: {})", args.shape.as_str()));
    }
    entry.push('\n');
    if !args.references.is_empty() {
        let list: Vec<String> = args.references.iter().map(|r| format!("`{}`", r.display())).collect();
        entry.push_str(&format!("- References: {}\n", list.join(", ")));
    }
    entry.push_str(&format!("\nPrompt:\n\n{}\n", fenced(&args.prompt)));
    entry
}

/// `text` in a fence longer than any run of backticks in it.
fn fenced(text: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}\n{text}\n{fence}")
}

/// What [`LOG`] starts with.
pub const LOG_HEAD: &str = "# Generated pictures\n\nEvery picture here was made from a prompt by an agent CLI's own image tool, on that \
agent's subscription (the hub tool `generate_image`). Newest last.\n";

/// Appends `entry` to the log in `dir` (made with its heading when missing).
pub fn append_log(dir: &Path, entry: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let path = dir.join(LOG);
    let new = !path.exists();
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
    if new {
        file.write_all(LOG_HEAD.as_bytes())?;
    }
    file.write_all(format!("\n{entry}").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_a_shape() {
        for (text, shape) in [
            ("", Shape::Auto),
            ("auto", Shape::Auto),
            ("Square", Shape::Square),
            ("1:1", Shape::Square),
            ("1024x1024", Shape::Square),
            ("landscape", Shape::Landscape),
            ("16:9", Shape::Landscape),
            ("1536 x 1024", Shape::Landscape),
            ("portrait", Shape::Portrait),
            ("9:16", Shape::Portrait),
            ("4/5", Shape::Portrait),
            ("1080×1350", Shape::Portrait),
        ] {
            assert_eq!(Shape::parse(text), Ok(shape), "{text}");
        }
        for bad in ["huge", "0:1", "16:", "x"] {
            assert!(Shape::parse(bad).unwrap_err().contains("auto, square, landscape or portrait"), "{bad}");
        }
        assert_eq!(Shape::NAMES, [Shape::Auto, Shape::Square, Shape::Landscape, Shape::Portrait].map(Shape::as_str));
    }

    #[test]
    fn the_prompt_and_the_name_are_checked() {
        assert_eq!(prompt("  a jar on a table \n").as_deref(), Ok("a jar on a table"));
        assert!(prompt("  \n").unwrap_err().contains("`prompt` is empty"));
        assert!(prompt(&"a".repeat(MAX_PROMPT_CHARS + 1)).unwrap_err().contains("at most 4000"));
        assert_eq!(picture_name(None).as_deref(), Ok("image"));
        assert_eq!(picture_name(Some(" hero_shot-2 ")).as_deref(), Ok("hero_shot-2"));
        for bad in ["../x", "a b", "a.png", "a/b"] {
            assert!(picture_name(Some(bad)).unwrap_err().contains("only letters, digits"), "{bad}");
        }
        assert_eq!(
            (extension("png"), extension("jpeg"), extension("webp"), extension("gif"), extension("psd")),
            (Some("png"), Some("jpg"), Some("webp"), None, None)
        );
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
        bytes
    }

    #[test]
    fn a_reference_is_a_picture_inside_the_tasks_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let (task, material, other) = (tmp.path().join("task"), tmp.path().join("material"), tmp.path().join("other"));
        for dir in [&task, &material, &other] {
            std::fs::create_dir_all(dir.join("assets")).unwrap();
        }
        std::fs::write(task.join("assets/product.png"), png(800, 600)).unwrap();
        std::fs::write(material.join("person.png"), png(64, 64)).unwrap();
        std::fs::write(other.join("secret.png"), png(8, 8)).unwrap();
        std::fs::write(task.join("notes.png"), b"just text").unwrap();
        std::fs::write(task.join("anim.gif"), b"GIF89a\x10\0\x10\0\0\0\0").unwrap();
        let roots = [task.clone(), material.clone()];

        let inside = reference_path("assets/product.png", &task, &roots).unwrap();
        assert_eq!(inside, task.join("assets/product.png").canonicalize().unwrap());
        assert!(reference_path(&material.join("person.png").display().to_string(), &task, &roots).is_ok());
        for (given, why) in [
            ("", "a reference is empty"),
            ("https://example.com/a.png", "is an address, not a file"),
            ("assets/missing.png", "does not exist"),
            ("assets", "is not a file"),
            ("../other/secret.png", "outside this task's folders"),
            ("notes.png", "is not a picture the generator takes"),
            ("anim.gif", "is a gif file"),
        ] {
            let e = reference_path(given, &task, &roots).unwrap_err();
            assert!(e.contains(why), "{given}: {e}");
        }
    }

    fn args(shape: Shape, references: &[&str]) -> GenerateArgs {
        GenerateArgs {
            prompt: "A jar of honey on a wooden table".into(),
            references: references.iter().map(PathBuf::from).collect(),
            shape,
            name: "jar".into(),
        }
    }

    #[test]
    fn the_generator_is_told_to_make_one_picture_and_nothing_else() {
        let plain = generator_prompt(&args(Shape::Auto, &[]));
        assert!(plain.starts_with("Make exactly one picture") && plain.ends_with("Description:\nA jar of honey on a wooden table\n"), "{plain}");
        assert!(plain.contains("`CANNOT:`") && !plain.contains("attached") && !plain.contains("pixels"), "{plain}");
        let shaped = generator_prompt(&args(Shape::Portrait, &["/t/a.png"]));
        assert!(shaped.contains("portrait (2:3") && shaped.contains("The attached picture is a reference"), "{shaped}");
        assert!(generator_prompt(&args(Shape::Square, &["/t/a.png", "/t/b.png"])).contains("The 2 attached pictures are references"));
        // It names no CLI's tool.
        assert!(!plain.contains("image_gen") && !plain.contains("codex"));

        assert_eq!(cannot("CANNOT: the image quota is used up").as_deref(), Some("the image quota is used up"));
        assert_eq!(cannot("Sorry.\n  CANNOT:no tool\n").as_deref(), Some("no tool"));
        assert_eq!(cannot("/home/u/.codex/generated_images/a.png"), None);
    }

    #[test]
    fn the_log_says_who_made_what_from_which_prompt() {
        let tmp = tempfile::tempdir().unwrap();
        let made = Generated {
            path: tmp.path().join("jar.png"),
            width: 1024,
            height: 1536,
            bytes: 2_000_000,
            format: "png".into(),
            generator: AgentKind::Codex,
            generator_version: Some("0.171.0".into()),
            seconds: 41,
        };
        let mut asked = args(Shape::Portrait, &["/t/assets/product.png"]);
        asked.prompt = "A jar of honey, label ```x``` hidden".into();
        let entry = log_entry(&made, &asked, "2026-12-08 10:00 UTC");
        assert!(
            entry.starts_with("## jar.png\n\n- Made: 2026-12-08 10:00 UTC, by Codex 0.171.0 (its own image tool, on its subscription), in 41 s\n"),
            "{entry}"
        );
        assert!(entry.contains("- Size: 1024 × 1536 px, png (asked for: portrait)\n- References: `/t/assets/product.png`\n"), "{entry}");
        // The fence is longer than the backticks in the prompt.
        assert!(entry.contains("Prompt:\n\n````\nA jar of honey, label ```x``` hidden\n````\n"), "{entry}");
        assert!(entry.ends_with("````\n"), "{entry}");

        append_log(tmp.path(), &entry).unwrap();
        append_log(tmp.path(), "## second.png\n").unwrap();
        let log = std::fs::read_to_string(tmp.path().join(LOG)).unwrap();
        assert!(log.starts_with(LOG_HEAD) && log.matches("# Generated pictures").count() == 1, "{log}");
        assert!(log.find("## jar.png").unwrap() < log.find("## second.png").unwrap());

        // The real size is what the log has, whatever was asked; the shapes by their sides.
        assert!(Shape::Square.fits(1254, 1254) && !Shape::Square.fits(1536, 1024));
        assert!(Shape::Landscape.fits(1536, 1024) && !Shape::Landscape.fits(1024, 1024) && Shape::Portrait.fits(1024, 1536));
        assert!(Shape::Auto.fits(1, 900) && !Shape::Portrait.fits(made.height, made.width));
    }
}
