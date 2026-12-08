//! Stand-ins for the media programs, as shell scripts: an `ffmpeg` that answers `-version`,
//! `-filters` and `-encoders` like a full or a plain build, a `python3` that answers `--version`,
//! and any other program by its script. No test needs FFmpeg or Python installed.

use std::path::{Path, PathBuf};

use crate::TestkitError;

/// The filters the media tools require (`craftcrew_core::deps::REQUIRED_FILTERS`; a test of the
/// daemon fails when the two lists differ).
const REQUIRED_FILTERS: &[&str] = &[
    "drawtext",
    "subtitles",
    "vidstabdetect",
    "vidstabtransform",
    "loudnorm",
    "xfade",
    "acrossfade",
    "amix",
    "overlay",
    "scdet",
    "silencedetect",
    "cropdetect",
    "tile",
    "tpad",
    "boxblur",
    "hqdn3d",
    "yadif",
    "reverse",
    "rotate",
    "showwaves",
    "v360",
    "xstack",
];
/// What Homebrew's plain `ffmpeg` formula is built without (no libass, freetype or vid.stab).
const NOT_IN_PLAIN: &[&str] = &["drawtext", "subtitles", "vidstabdetect", "vidstabtransform"];

/// Which build a fake `ffmpeg` answers as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FfmpegBuild {
    /// Every filter and encoder the media tools use (Homebrew's `ffmpeg-full`).
    Full,
    /// Homebrew's plain `ffmpeg`: no `drawtext`, `subtitles`, `vidstabdetect`, `vidstabtransform`.
    Plain,
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> TestkitError + '_ {
    move |source| TestkitError::Io { path: path.to_owned(), source }
}

/// An executable `dir/name` running `body` under `/bin/sh` (the folder is made).
pub fn fake_program(dir: &Path, name: &str, body: &str) -> Result<PathBuf, TestkitError> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir).map_err(io(dir))?;
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).map_err(io(&path))?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).map_err(io(&path))?;
    Ok(path)
}

/// What `ffmpeg -filters` of `build` prints.
pub fn filters_listing(build: FfmpegBuild) -> String {
    let mut text = String::from(
        "Filters:\n  T.. = Timeline support\n  .S. = Slice threading\n  A = Audio input/output\n  V = Video input/output\n  N = Dynamic number and/or type of input/output\n  | = Source or sink filter\n  ------\n",
    );
    for name in REQUIRED_FILTERS.iter().filter(|f| build == FfmpegBuild::Full || !NOT_IN_PLAIN.contains(f)) {
        text.push_str(&format!(" T. {name:<17} V->V       The {name} filter.\n"));
    }
    text.push_str(" .. anullsrc          |->A       Null audio source, return empty audio frames.\n");
    text
}

/// What `ffmpeg -encoders` prints.
pub const ENCODERS_LISTING: &str = "Encoders:\n V..... = Video\n A..... = Audio\n S..... = Subtitle\n .F.... = Frame-level multithreading\n ..S... = Slice-level multithreading\n ...X.. = Codec is experimental\n ....B. = Supports draw_horiz_band\n .....D = Supports direct rendering method 1\n ------\n V....D libx264              libx264 H.264 / AVC / MPEG-4 AVC / MPEG-4 part 10 (codec h264)\n V....D libx265              libx265 H.265 / HEVC (codec hevc)\n A....D aac                  AAC (Advanced Audio Coding)\n";

/// `dir/ffmpeg` and `dir/ffprobe` that answer as FFmpeg `version` of `build`; the path of `ffmpeg`.
pub fn fake_ffmpeg(dir: &Path, version: &str, build: FfmpegBuild) -> Result<PathBuf, TestkitError> {
    let script = |program: &str| {
        format!(
            "for a in \"$@\"; do\n  case \"$a\" in\n    -version) echo '{program} version {version} Copyright (c) 2000-2026 the FFmpeg developers'; echo 'built with a shell script'; exit 0;;\n    -filters) cat <<'LISTING'\n{}LISTING\n    exit 0;;\n    -encoders) cat <<'LISTING'\n{ENCODERS_LISTING}LISTING\n    exit 0;;\n  esac\ndone\necho '{program}: nothing to do' >&2\nexit 1",
            filters_listing(build)
        )
    };
    fake_program(dir, "ffprobe", &script("ffprobe"))?;
    fake_program(dir, "ffmpeg", &script("ffmpeg"))
}

/// `dir/name` that answers `--version` as Python `version`.
pub fn fake_python(dir: &Path, name: &str, version: &str) -> Result<PathBuf, TestkitError> {
    fake_program(
        dir,
        name,
        &format!("if [ \"$1\" = \"--version\" ]; then echo 'Python {version}'; exit 0; fi\necho 'fake python: only --version' >&2\nexit 2"),
    )
}

/// A Homebrew prefix at `prefix` with a `bin/brew` that notes its arguments in `prefix/brew.log`
/// and "installs" by copying: `install ffmpeg-full` puts a full `ffmpeg` and `ffprobe` under
/// `opt/ffmpeg-full/bin` (keg-only, as the real one), `install whisper-cpp` a `whisper-cli` into
/// `bin`. While `prefix/fail` exists every install fails as a formula without a bottle does.
/// The path of `brew`.
pub fn fake_brew(prefix: &Path) -> Result<PathBuf, TestkitError> {
    let stage = prefix.join("stage");
    fake_ffmpeg(&stage, "9.1", FfmpegBuild::Full)?;
    fake_program(&stage, "whisper-cli", "echo 'usage: whisper-cli [options] file0 file1 ...'")?;
    let p = prefix.display();
    fake_program(
        &prefix.join("bin"),
        "brew",
        &format!(
            "echo \"$*\" >> '{p}/brew.log'\ncase \"$1\" in\n  --version) echo 'Homebrew 7.0.20'; exit 0;;\n  install) ;;\n  *) echo \"Error: Unknown command: $1\" >&2; exit 1;;\nesac\nshift\nif [ -e '{p}/fail' ]; then echo \"==> Fetching $*\"; echo \"Error: $*: no bottle available!\" >&2; exit 1; fi\ncase \"$*\" in\n  ffmpeg-full)\n    echo '==> Fetching ffmpeg-full'\n    mkdir -p '{p}/opt/ffmpeg-full/bin' && cp '{p}/stage/ffmpeg' '{p}/stage/ffprobe' '{p}/opt/ffmpeg-full/bin/'\n    echo '==> Pouring ffmpeg-full'; echo 'ffmpeg-full was installed';;\n  whisper-cpp)\n    echo '==> Pouring whisper-cpp'; cp '{p}/stage/whisper-cli' '{p}/bin/';;\n  *) echo \"==> Pouring $*\";;\nesac"
        ),
    )
}
