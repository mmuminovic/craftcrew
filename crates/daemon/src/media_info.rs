//! `media.info` and `media.poster`: what a video or sound file holds (through `ffprobe`) and a
//! picture of a video (one frame, through `ffmpeg`), for the window to show a result as more
//! than a tile with its extension.
//!
//! Only files inside the workspace or a folder (or file) the user gave a task as material are
//! read. Posters are kept in `~/.craftcrew/cache/posters/`, named after the file's path, time of
//! change and size, so a changed file gets a new picture and an unchanged one costs nothing.

use std::ffi::OsString;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, UNIX_EPOCH};

use craftcrew_core::paths::Dir;
use craftcrew_proto::media::{MediaInfo, MediaKind, MediaPoster, POSTER_MAX_PX, POSTER_MIN_PX, POSTER_PX};
use serde_json::Value;

use crate::Daemon;

/// How long `ffprobe` may take to read a file's headers.
const PROBE_TIMEOUT: Duration = Duration::from_secs(20);
/// How long `ffmpeg` may take to write one frame.
const POSTER_TIMEOUT: Duration = Duration::from_secs(60);
/// How far into a video its poster is taken: the very first frame is often black or a title.
const POSTER_AT: f64 = 0.1;
/// Most posters kept; the oldest go when a new one is written.
const MAX_POSTERS: usize = 500;
/// Where FFmpeg's programs are looked for, before `PATH`: Homebrew's full build first (it has
/// every filter), then the usual places.
const TOOL_DIRS: &[&str] = &["/opt/homebrew/opt/ffmpeg-full/bin", "/opt/homebrew/bin", "/usr/local/bin"];

/// The two programs of FFmpeg this module runs. `None`: not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tools {
    pub ffprobe: Option<PathBuf>,
    pub ffmpeg: Option<PathBuf>,
}

impl Tools {
    /// `CRAFTCREW_FFPROBE` / `CRAFTCREW_FFMPEG` (tests point them at stand-ins, like
    /// `CRAFTCREW_CURL`), then [`TOOL_DIRS`], then `PATH`.
    // Wave 2 replaces this lookup with the dependency registry (`craftcrew_core::deps`).
    pub(crate) fn find() -> Self {
        let path = std::env::var_os("PATH");
        let dirs: Vec<PathBuf> = TOOL_DIRS.iter().map(PathBuf::from).collect();
        Self {
            ffprobe: find_tool("ffprobe", std::env::var_os("CRAFTCREW_FFPROBE"), &dirs, path.as_ref()),
            ffmpeg: find_tool("ffmpeg", std::env::var_os("CRAFTCREW_FFMPEG"), &dirs, path.as_ref()),
        }
    }
}

/// Program `name`: `given` (an environment variable) when it is set, and then nothing else, so a
/// test can also say "not installed"; otherwise the first of `dirs` and of `path` that has it.
fn find_tool(name: &str, given: Option<OsString>, dirs: &[PathBuf], path: Option<&OsString>) -> Option<PathBuf> {
    if let Some(given) = given.filter(|g| !g.is_empty()) {
        let given = PathBuf::from(given);
        return given.is_file().then_some(given);
    }
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let from_path = path.map(|p| std::env::split_paths(p).collect::<Vec<_>>()).unwrap_or_default();
    dirs.iter().chain(from_path.iter()).map(|dir| dir.join(&file)).find(|candidate| candidate.is_file())
}

/// What to tell the user when FFmpeg is not installed.
fn missing(tool: &str) -> String {
    format!("{tool} was not found: install FFmpeg (macOS: `brew install ffmpeg`) so CraftCrew can read videos and sound")
}

/// `media.info`.
pub(crate) fn info(d: &Daemon, path: &Path) -> Result<MediaInfo, String> {
    let file = allowed(path, &roots(d)?)?;
    probe(&Tools::find(), &file)
}

/// `media.poster`.
pub(crate) fn poster(d: &Daemon, path: &Path, max_px: Option<u32>) -> Result<MediaPoster, String> {
    let file = allowed(path, &roots(d)?)?;
    let max_px = max_px.unwrap_or(POSTER_PX).clamp(POSTER_MIN_PX, POSTER_MAX_PX);
    let png_path = poster_in(&Tools::find(), &d.paths.dir(Dir::Cache).join("posters"), &file, max_px)?;
    Ok(MediaPoster { png_path })
}

/// Where media may be read: the workspace, and everything any task was given as material.
fn roots(d: &Daemon) -> Result<Vec<PathBuf>, String> {
    let mut roots = vec![d.paths.workspace().to_path_buf()];
    roots.extend(d.db.with(craftcrew_core::repo::material_paths).map_err(|e| e.to_string())?);
    Ok(roots)
}

/// The real path of `path` when the daemon may read it (`media.play` plays only such files).
pub(crate) fn allowed_file(d: &Daemon, path: &Path) -> Result<PathBuf, String> {
    allowed(path, &roots(d)?)
}

/// The real path of `path` when it is a file inside one of `roots` (a folder, or the file
/// itself). Links are followed first, so one that points out of the roots does not count.
fn allowed(path: &Path, roots: &[PathBuf]) -> Result<PathBuf, String> {
    if !path.is_absolute() {
        return Err(format!("{}: the path must be absolute", path.display()));
    }
    let real = path.canonicalize().map_err(|_| format!("{}: no such file", path.display()))?;
    let inside = roots.iter().filter_map(|root| root.canonicalize().ok()).any(|root| real.starts_with(&root));
    if !inside {
        return Err(format!("{} is outside the workspace and the folders given as material", path.display()));
    }
    if !real.is_file() {
        return Err(format!("{} is not a file", path.display()));
    }
    Ok(real)
}

/// What `ffprobe` says about `file`.
fn probe(tools: &Tools, file: &Path) -> Result<MediaInfo, String> {
    let ffprobe = tools.ffprobe.as_ref().ok_or_else(|| missing("ffprobe"))?;
    let bytes = std::fs::metadata(file).map_err(|e| format!("{}: {e}", file.display()))?.len();
    let mut command = craftcrew_proto::process::command(ffprobe);
    command.args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams", "-i"]).arg(file);
    let out = run(command, PROBE_TIMEOUT, "ffprobe")?;
    if !out.ok {
        let why = out.stderr.lines().last().unwrap_or("it is not a video or sound file").trim().to_owned();
        return Err(format!("{} could not be read: {why}", name_of(file)));
    }
    parse_probe(&out.stdout, bytes).map_err(|e| format!("{}: {e}", name_of(file)))
}

fn name_of(file: &Path) -> String {
    file.file_name().map_or_else(|| file.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// The answer of `ffprobe -print_format json -show_format -show_streams` as a [`MediaInfo`].
fn parse_probe(json: &str, bytes: u64) -> Result<MediaInfo, String> {
    let probe: Value = serde_json::from_str(json).map_err(|e| format!("ffprobe answered something unexpected ({e})"))?;
    let streams: &[Value] = probe.get("streams").and_then(Value::as_array).map_or(&[], Vec::as_slice);
    let of_type = |kind: &'static str| streams.iter().filter(move |s| s.get("codec_type").and_then(Value::as_str) == Some(kind));
    // A cover picture in a sound file is a "video" stream to ffprobe, but not a video.
    let picture = of_type("video").find(|s| s.pointer("/disposition/attached_pic").and_then(Value::as_i64).unwrap_or(0) == 0);
    let sound = of_type("audio").next();
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let format = probe.get("format");
    let format_name = format.and_then(|f| text(f, "format_name")).unwrap_or_default();
    // One still picture: `png_pipe`, `jpeg_pipe`, `image2` (a GIF is `gif`: it moves).
    let still = format_name.split(',').any(|n| n == "image2" || n.ends_with("_pipe"));
    let kind = match (picture, sound) {
        (Some(_), _) if still => MediaKind::Image,
        (Some(_), _) => MediaKind::Video,
        (None, Some(_)) => MediaKind::Audio,
        (None, None) => return Err("it holds no picture and no sound".into()),
    };
    let seconds = |v: Option<&Value>| v.and_then(|v| v.get("duration")).and_then(Value::as_str).and_then(|d| d.parse::<f64>().ok());
    let duration_s = match kind {
        MediaKind::Image => None,
        _ => seconds(format).or_else(|| seconds(picture)).or_else(|| seconds(sound)).filter(|d| d.is_finite() && *d > 0.0).map(round3),
    };
    let size = |key: &str| picture.and_then(|p| p.get(key)).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).filter(|n| *n > 0);
    let (mut width, mut height) = (size("width"), size("height"));
    if picture.is_some_and(turned) {
        std::mem::swap(&mut width, &mut height);
    }
    let fps = match kind {
        MediaKind::Video => picture.and_then(|p| rate(p, "avg_frame_rate").or_else(|| rate(p, "r_frame_rate"))),
        _ => None,
    };
    Ok(MediaInfo {
        kind,
        width,
        height,
        duration_s,
        fps,
        video_codec: picture.and_then(|p| text(p, "codec_name")),
        audio_codec: sound.and_then(|s| text(s, "codec_name")),
        channels: sound.and_then(|s| s.get("channels")).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()),
        bytes,
    })
}

fn round3(n: f64) -> f64 {
    (n * 1000.0).round() / 1000.0
}

/// A rate such as `30000/1001` as frames a second; `0/0` (no rate) is `None`.
fn rate(stream: &Value, key: &str) -> Option<f64> {
    let (n, d) = stream.get(key)?.as_str()?.split_once('/')?;
    let (n, d) = (n.parse::<f64>().ok()?, d.parse::<f64>().ok()?);
    (n > 0.0 && d > 0.0).then(|| round3(n / d))
}

/// The picture is stored on its side (a phone held upright): shown, its sides are swapped.
fn turned(stream: &Value) -> bool {
    let number = |v: &Value| v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok()));
    let from_side_data =
        stream.get("side_data_list").and_then(Value::as_array).and_then(|list| list.iter().find_map(|d| d.get("rotation").and_then(number)));
    let rotation = from_side_data.or_else(|| stream.pointer("/tags/rotate").and_then(number)).unwrap_or(0.0);
    (rotation.abs().round() % 180.0 - 90.0).abs() < 0.5
}

/// The poster of `file` in `cache`, made when it is not there yet.
fn poster_in(tools: &Tools, cache: &Path, file: &Path, max_px: u32) -> Result<PathBuf, String> {
    let meta = std::fs::metadata(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let changed = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    let png = cache.join(format!("{}.png", poster_key(file, changed, meta.len(), max_px)));
    if std::fs::metadata(&png).is_ok_and(|m| m.is_file() && m.len() > 0) {
        return Ok(png);
    }
    let info = probe(tools, file)?;
    if info.kind == MediaKind::Audio {
        return Err(format!("no picture: {} is a sound file", name_of(file)));
    }
    let ffmpeg = tools.ffmpeg.as_ref().ok_or_else(|| missing("ffmpeg"))?;
    std::fs::create_dir_all(cache).map_err(|e| format!("cannot create {}: {e}", cache.display()))?;
    let at = info.duration_s.map_or(0.0, |d| d * POSTER_AT);
    // Written beside its place and renamed, so a half-written picture is never read.
    let part = cache.join(format!(".{}-{}.part.png", std::process::id(), part_number()));
    let wrote = frame(ffmpeg, file, at, max_px, &part).or_else(|first| {
        // Some files cannot be sought: the first frame then.
        if at > 0.0 { frame(ffmpeg, file, 0.0, max_px, &part) } else { Err(first) }
    });
    if let Err(e) = wrote {
        let _ = std::fs::remove_file(&part);
        return Err(format!("no picture could be made of {}: {e}", name_of(file)));
    }
    std::fs::rename(&part, &png).map_err(|e| format!("cannot write {}: {e}", png.display()))?;
    prune(cache, MAX_POSTERS, &png);
    Ok(png)
}

fn part_number() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// One frame of `file` at `at` seconds into `out`, its longer side at most `max_px` (never
/// made larger).
fn frame(ffmpeg: &Path, file: &Path, at: f64, max_px: u32, out: &Path) -> Result<(), String> {
    let _ = std::fs::remove_file(out);
    let scale = format!("scale='min({max_px},iw)':'min({max_px},ih)':force_original_aspect_ratio=decrease");
    let mut command = craftcrew_proto::process::command(ffmpeg);
    command.args(["-v", "error", "-nostdin", "-y", "-ss", &format!("{at:.3}"), "-i"]).arg(file);
    command.args(["-map", "0:v:0", "-frames:v", "1", "-vf", &scale, "-f", "image2", "-c:v", "png"]).arg(out);
    let ran = run(command, POSTER_TIMEOUT, "ffmpeg")?;
    let written = std::fs::metadata(out).is_ok_and(|m| m.len() > 0);
    match (ran.ok, written) {
        (true, true) => Ok(()),
        (true, false) => Err("ffmpeg wrote no frame".into()),
        (false, _) => Err(ran.stderr.lines().last().unwrap_or("ffmpeg failed").trim().to_owned()),
    }
}

/// The name of a poster: 128 bits of FNV-1a over the path, the file's time of change and size
/// and the picture's size. Stable from run to run (unlike `std`'s hasher), so the cache serves
/// the next start of the daemon too.
fn poster_key(file: &Path, changed_ns: u128, bytes: u64, max_px: u32) -> String {
    let text = format!("{}\n{changed_ns}\n{bytes}\n{max_px}", file.display());
    let fnv = |seed: u64| text.bytes().fold(seed, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3));
    // The standard offset basis, and a second one for the other half.
    format!("{:016x}{:016x}", fnv(0xcbf2_9ce4_8422_2325), fnv(0x6c62_272e_07bb_0142))
}

/// Keep at most `most` posters in `cache`: the ones changed longest ago go, never `keep`.
fn prune(cache: &Path, most: usize, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(cache) else { return };
    let mut posters: Vec<(std::time::SystemTime, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "png") && !name_of(p).starts_with('.') && p != keep)
        .filter_map(|p| std::fs::metadata(&p).and_then(|m| m.modified()).ok().map(|t| (t, p)))
        .collect();
    // `keep` is one of the `most`.
    let room = most.saturating_sub(1);
    if posters.len() <= room {
        return;
    }
    posters.sort();
    let extra = posters.len() - room;
    for (_, path) in posters.into_iter().take(extra) {
        let _ = std::fs::remove_file(path);
    }
}

/// What a program printed.
struct Ran {
    ok: bool,
    stdout: String,
    stderr: String,
}

/// Run `command` to its end, at most `timeout`; it is killed when it takes longer.
fn run(mut command: Command, timeout: Duration, name: &str) -> Result<Ran, String> {
    let mut child =
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("cannot run {name}: {e}"))?;
    // Read on threads: a full pipe would otherwise stop the program.
    let reader = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut text = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut text);
            }
            String::from_utf8_lossy(&text).into_owned()
        })
    };
    let stdout = reader(child.stdout.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>));
    let stderr = reader(child.stderr.take().map(|p| Box::new(p) as Box<dyn std::io::Read + Send>));
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() < timeout => std::thread::sleep(Duration::from_millis(20)),
            Ok(None) | Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    // Killed: its output is not waited for (something it started may still hold the pipes).
    let Some(status) = status else { return Err(format!("{name} did not finish in {} s", timeout.as_secs())) };
    Ok(Ran { ok: status.success(), stdout: stdout.join().unwrap_or_default(), stderr: stderr.join().unwrap_or_default() })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn video_with_sound() -> Value {
        craftcrew_testkit::probe_video_with_sound()
    }

    #[test]
    fn ffprobe_answers_become_media_info() {
        let info = parse_probe(&video_with_sound().to_string(), 4096).unwrap();
        assert_eq!(
            info,
            MediaInfo {
                kind: MediaKind::Video,
                width: Some(1920),
                height: Some(1080),
                duration_s: Some(12.513),
                fps: Some(29.97),
                video_codec: Some("h264".into()),
                audio_codec: Some("aac".into()),
                channels: Some(2),
                bytes: 4096,
            }
        );

        // A video without sound.
        let mut silent = video_with_sound();
        silent["streams"].as_array_mut().unwrap().pop();
        let info = parse_probe(&silent.to_string(), 1).unwrap();
        assert_eq!((info.kind, info.audio_codec, info.channels, info.fps), (MediaKind::Video, None, None, Some(29.97)));

        // Sound only, with its cover picture: still sound, and nothing about a picture.
        let song = json!({
            "streams": [
                {"codec_type": "audio", "codec_name": "mp3", "channels": 1, "duration": "3.004000"},
                {"codec_type": "video", "codec_name": "mjpeg", "width": 600, "height": 600, "avg_frame_rate": "0/0", "disposition": {"attached_pic": 1}}
            ],
            "format": {"format_name": "mp3", "duration": "3.004000"}
        });
        let info = parse_probe(&song.to_string(), 2).unwrap();
        assert_eq!(
            info,
            MediaInfo {
                kind: MediaKind::Audio,
                width: None,
                height: None,
                duration_s: Some(3.004),
                fps: None,
                video_codec: None,
                audio_codec: Some("mp3".into()),
                channels: Some(1),
                bytes: 2
            }
        );

        // A phone video recorded upright: stored 1920×1080 with a quarter turn, shown 1080×1920.
        let mut phone = video_with_sound();
        phone["streams"][0]["side_data_list"] = json!([{"side_data_type": "Display Matrix", "rotation": -90}]);
        let info = parse_probe(&phone.to_string(), 1).unwrap();
        assert_eq!((info.width, info.height), (Some(1080), Some(1920)));
        let mut old_phone = video_with_sound();
        old_phone["streams"][0]["tags"] = json!({"rotate": "270"});
        assert_eq!(parse_probe(&old_phone.to_string(), 1).unwrap().width, Some(1080));
        let mut upside_down = video_with_sound();
        upside_down["streams"][0]["tags"] = json!({"rotate": "180"});
        assert_eq!(parse_probe(&upside_down.to_string(), 1).unwrap().width, Some(1920));

        // A still picture has no length and no frame rate.
        let still = json!({
            "streams": [{"codec_type": "video", "codec_name": "png", "width": 800, "height": 600, "avg_frame_rate": "25/1", "duration": "0.040000"}],
            "format": {"format_name": "png_pipe", "duration": "0.040000"}
        });
        let info = parse_probe(&still.to_string(), 1).unwrap();
        assert_eq!((info.kind, info.duration_s, info.fps, info.width), (MediaKind::Image, None, None, Some(800)));

        // Nothing to show or hear, and no JSON at all.
        assert_eq!(parse_probe("{}", 1).unwrap_err(), "it holds no picture and no sound");
        assert!(parse_probe(r#"{"streams": [{"codec_type": "subtitle"}]}"#, 1).unwrap_err().contains("no picture and no sound"));
        assert!(parse_probe("<html>", 1).unwrap_err().contains("ffprobe answered something unexpected"));
    }

    #[test]
    fn rates_read_as_frames_a_second() {
        let stream = json!({"a": "25/1", "b": "0/0", "c": "24000/1001", "d": "soon", "e": 30});
        assert_eq!(rate(&stream, "a"), Some(25.0));
        assert_eq!(rate(&stream, "b"), None);
        assert_eq!(rate(&stream, "c"), Some(23.976));
        assert_eq!((rate(&stream, "d"), rate(&stream, "e"), rate(&stream, "missing")), (None, None, None));
    }

    #[test]
    fn only_files_in_the_workspace_or_the_material_are_read() {
        let tmp = tempfile::tempdir().unwrap();
        let (workspace, material, elsewhere) = (tmp.path().join("CraftCrew"), tmp.path().join("shoot"), tmp.path().join("private"));
        for dir in [&workspace, &material, &elsewhere] {
            std::fs::create_dir_all(dir.join("sub")).unwrap();
            std::fs::write(dir.join("sub/clip.mp4"), "x").unwrap();
        }
        std::fs::write(tmp.path().join("one.mov"), "x").unwrap();
        // A folder and a single file given as material; one of them is gone by now.
        let roots = [workspace.clone(), material.clone(), tmp.path().join("one.mov"), tmp.path().join("deleted")];
        let real = |p: &Path| p.canonicalize().unwrap();
        assert_eq!(allowed(&workspace.join("sub/clip.mp4"), &roots).unwrap(), real(&workspace.join("sub/clip.mp4")));
        assert_eq!(allowed(&material.join("sub/clip.mp4"), &roots).unwrap(), real(&material.join("sub/clip.mp4")));
        assert_eq!(allowed(&tmp.path().join("one.mov"), &roots).unwrap(), real(&tmp.path().join("one.mov")));

        let refused = |p: &Path| allowed(p, &roots).unwrap_err();
        assert!(refused(&elsewhere.join("sub/clip.mp4")).ends_with("is outside the workspace and the folders given as material"));
        assert!(refused(&workspace.join("sub/../../private/sub/clip.mp4")).contains("is outside the workspace"));
        assert!(refused(Path::new("clip.mp4")).ends_with("the path must be absolute"));
        assert!(refused(&workspace.join("missing.mp4")).ends_with("no such file"));
        assert!(refused(&workspace.join("sub")).ends_with("is not a file"));
        #[cfg(unix)]
        {
            // A link in the workspace to a file outside it is outside.
            std::os::unix::fs::symlink(elsewhere.join("sub/clip.mp4"), workspace.join("link.mp4")).unwrap();
            assert!(refused(&workspace.join("link.mp4")).contains("is outside the workspace"));
        }
    }

    #[test]
    fn tools_come_from_the_variable_then_the_usual_places_then_the_path() {
        let tmp = tempfile::tempdir().unwrap();
        let (brew, on_path) = (tmp.path().join("brew"), tmp.path().join("bin"));
        let file = format!("ffprobe{}", std::env::consts::EXE_SUFFIX);
        for dir in [&brew, &on_path] {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join(&file), "").unwrap();
        }
        let path = std::env::join_paths([&on_path]).unwrap();
        let dirs = [tmp.path().join("nothing-here"), brew.clone()];
        assert_eq!(find_tool("ffprobe", None, &dirs, Some(&path)), Some(brew.join(&file)));
        assert_eq!(find_tool("ffprobe", None, &[], Some(&path)), Some(on_path.join(&file)));
        assert_eq!(find_tool("ffprobe", Some(OsString::new()), &[], Some(&path)), Some(on_path.join(&file)), "an empty variable is not set");
        assert_eq!(find_tool("ffmpeg", None, &dirs, Some(&path)), None);
        assert_eq!(find_tool("ffprobe", None, &[], None), None);
        // The variable decides alone: a stand-in, or "not installed".
        let stand_in = tmp.path().join("fake-ffprobe");
        std::fs::write(&stand_in, "").unwrap();
        assert_eq!(find_tool("ffprobe", Some(stand_in.clone().into()), &dirs, Some(&path)), Some(stand_in));
        assert_eq!(find_tool("ffprobe", Some(tmp.path().join("gone").into()), &dirs, Some(&path)), None);
    }

    #[test]
    fn poster_names_follow_the_file() {
        let key = poster_key(Path::new("/w/a.mp4"), 1_700_000_000_000_000_000, 1024, 640);
        assert_eq!(key.len(), 32);
        assert!(key.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(key, poster_key(Path::new("/w/a.mp4"), 1_700_000_000_000_000_000, 1024, 640), "the same from run to run");
        let others = [
            poster_key(Path::new("/w/b.mp4"), 1_700_000_000_000_000_000, 1024, 640),
            poster_key(Path::new("/w/a.mp4"), 1_700_000_000_000_000_001, 1024, 640),
            poster_key(Path::new("/w/a.mp4"), 1_700_000_000_000_000_000, 1025, 640),
            poster_key(Path::new("/w/a.mp4"), 1_700_000_000_000_000_000, 1024, 320),
        ];
        for other in &others {
            assert_ne!(&key, other);
        }
    }

    #[test]
    fn old_posters_go_when_there_are_too_many() {
        let tmp = tempfile::tempdir().unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(3600);
        for n in 0..5u64 {
            let path = tmp.path().join(format!("{n}.png"));
            std::fs::write(&path, "x").unwrap();
            std::fs::File::options().write(true).open(&path).unwrap().set_modified(old + Duration::from_secs(n * 60)).unwrap();
        }
        std::fs::write(tmp.path().join("notes.txt"), "x").unwrap();
        let newest = tmp.path().join("new.png");
        std::fs::write(&newest, "x").unwrap();
        prune(tmp.path(), 3, &newest);
        let mut left: Vec<String> = std::fs::read_dir(tmp.path()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left, ["3.png", "4.png", "new.png", "notes.txt"]);
        // Room for all: nothing goes.
        prune(tmp.path(), 10, &newest);
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
    }

    /// With the real FFmpeg of this computer (`cargo test -p craftcrew-daemon -- --ignored
    /// real_ffmpeg`): a test video made by ffmpeg itself, read and pictured. No app is touched.
    #[test]
    #[ignore = "needs FFmpeg installed"]
    fn real_ffmpeg_reads_and_pictures_a_video() {
        let tools = Tools::find();
        let (ffmpeg, _ffprobe) = (tools.ffmpeg.clone().expect("ffmpeg installed"), tools.ffprobe.clone().expect("ffprobe installed"));
        let tmp = tempfile::tempdir().unwrap();
        let make = |args: &[&str], out: &Path| {
            let done = Command::new(&ffmpeg).args(["-v", "error", "-y"]).args(args).arg(out).output().unwrap();
            assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        };
        let (video, silent, voice) = (tmp.path().join("clip.mp4"), tmp.path().join("silent.mp4"), tmp.path().join("voice.wav"));
        let picture = ["-f", "lavfi", "-i", "testsrc=size=640x360:rate=30"];
        let tone = ["-f", "lavfi", "-i", "sine=frequency=440"];
        make(&[&picture[..], &tone[..], &["-t", "2", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac", "-ac", "2"]].concat(), &video);
        make(&[&picture[..], &["-t", "2", "-c:v", "libx264", "-pix_fmt", "yuv420p"]].concat(), &silent);
        make(&[&tone[..], &["-t", "2"]].concat(), &voice);

        let info = probe(&tools, &video).unwrap();
        assert_eq!((info.kind, info.width, info.height, info.fps), (MediaKind::Video, Some(640), Some(360), Some(30.0)));
        assert_eq!((info.video_codec.as_deref(), info.audio_codec.as_deref(), info.channels), (Some("h264"), Some("aac"), Some(2)));
        assert!(info.duration_s.is_some_and(|d| (1.9..=2.2).contains(&d)), "{info:?}");
        let info = probe(&tools, &silent).unwrap();
        assert_eq!((info.kind, info.audio_codec, info.channels), (MediaKind::Video, None, None));
        let info = probe(&tools, &voice).unwrap();
        assert_eq!((info.kind, info.width, info.audio_codec.as_deref(), info.channels), (MediaKind::Audio, None, Some("pcm_s16le"), Some(1)));

        // The poster is a real PNG, 320 px on its longer side.
        let cache = tmp.path().join("posters");
        let png = poster_in(&tools, &cache, &video, 320).unwrap();
        let bytes = std::fs::read(&png).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        assert_eq!((side(16), side(20)), (320, 180));
        assert_eq!(poster_in(&tools, &cache, &video, 320).unwrap(), png);
        // And a poster is itself a still picture.
        let info = probe(&tools, &png).unwrap();
        assert_eq!((info.kind, info.width, info.duration_s, info.fps), (MediaKind::Image, Some(320), None, None));
        assert_eq!(poster_in(&tools, &cache, &voice, 320).unwrap_err(), "no picture: voice.wav is a sound file");
        let text = tmp.path().join("notes.txt");
        std::fs::write(&text, "hello").unwrap();
        assert!(probe(&tools, &text).unwrap_err().starts_with("notes.txt could not be read:"));
    }

    /// Stand-ins for `ffprobe` and `ffmpeg` (shell scripts), as `CRAFTCREW_CURL` is for `curl`.
    #[cfg(unix)]
    mod with_stand_ins {
        use super::*;

        struct Lab {
            tmp: tempfile::TempDir,
            tools: Tools,
        }

        impl Lab {
            /// The testkit's `ffprobe` (prints what the test says a file holds) and `ffmpeg`
            /// (writes "PNG at <-ss>" into its output).
            fn new() -> Self {
                let tmp = tempfile::tempdir().unwrap();
                let tools = Tools {
                    ffprobe: Some(craftcrew_testkit::fake_media::fake_ffprobe(tmp.path()).unwrap()),
                    ffmpeg: Some(craftcrew_testkit::fake_media::fake_ffmpeg(tmp.path()).unwrap()),
                };
                Self { tmp, tools }
            }

            /// A media file and what the stand-in `ffprobe` says about it.
            fn media(&self, name: &str, probe: &Value) -> PathBuf {
                let path = self.tmp.path().join(name);
                std::fs::write(&path, "media bytes").unwrap();
                craftcrew_testkit::set_fake_probe(&path, probe).unwrap();
                path
            }

            fn cache(&self) -> PathBuf {
                self.tmp.path().join("cache/posters")
            }

            fn log(&self, name: &str) -> Vec<String> {
                std::fs::read_to_string(self.tmp.path().join(name)).unwrap_or_default().lines().map(str::to_owned).collect()
            }
        }

        fn sound() -> Value {
            craftcrew_testkit::probe_sound()
        }

        #[test]
        fn info_of_a_video_with_and_without_sound_a_sound_file_and_no_tool() {
            let lab = Lab::new();
            let with_sound = lab.media("promo.mp4", &video_with_sound());
            let info = probe(&lab.tools, &with_sound).unwrap();
            assert_eq!(
                (info.kind, info.width, info.height, info.duration_s, info.fps),
                (MediaKind::Video, Some(1920), Some(1080), Some(12.513), Some(29.97))
            );
            assert_eq!(
                (info.video_codec.as_deref(), info.audio_codec.as_deref(), info.channels, info.bytes),
                (Some("h264"), Some("aac"), Some(2), 11)
            );
            let asked = lab.log("ffprobe.log");
            assert_eq!(asked, [format!("-v error -print_format json -show_format -show_streams -i {}", with_sound.display())]);

            let mut silent = video_with_sound();
            silent["streams"].as_array_mut().unwrap().pop();
            let info = probe(&lab.tools, &lab.media("silent.mov", &silent)).unwrap();
            assert_eq!((info.kind, info.video_codec.as_deref(), info.audio_codec, info.channels), (MediaKind::Video, Some("h264"), None, None));

            let info = probe(&lab.tools, &lab.media("voice.wav", &sound())).unwrap();
            assert_eq!((info.kind, info.width, info.fps, info.duration_s), (MediaKind::Audio, None, None, Some(2.0)));
            assert_eq!((info.audio_codec.as_deref(), info.channels), (Some("pcm_s16le"), Some(1)));

            // A file that is no media: ffprobe's own reason.
            let text = lab.tmp.path().join("notes.txt");
            std::fs::write(&text, "hello").unwrap();
            let e = probe(&lab.tools, &text).unwrap_err();
            assert!(e.starts_with("notes.txt could not be read:") && e.ends_with("Invalid data found when processing input"), "{e}");

            // FFmpeg is not installed: said plainly, and nothing is run.
            let none = Tools { ffprobe: None, ffmpeg: None };
            let e = probe(&none, &with_sound).unwrap_err();
            assert!(e.starts_with("ffprobe was not found: install FFmpeg"), "{e}");
            let e = poster_in(&none, &lab.cache(), &with_sound, 640).unwrap_err();
            assert!(e.starts_with("ffprobe was not found"), "{e}");
            let only_probe = Tools { ffprobe: lab.tools.ffprobe.clone(), ffmpeg: None };
            let e = poster_in(&only_probe, &lab.cache(), &with_sound, 640).unwrap_err();
            assert!(e.starts_with("ffmpeg was not found: install FFmpeg"), "{e}");
            assert!(lab.log("ffmpeg.log").is_empty());
        }

        #[test]
        fn a_poster_is_made_once_and_again_when_the_file_changes() {
            let lab = Lab::new();
            let video = lab.media("promo.mp4", &video_with_sound());
            let first = poster_in(&lab.tools, &lab.cache(), &video, 640).unwrap();
            assert_eq!(first.parent(), Some(lab.cache().as_path()));
            assert_eq!(first.extension().and_then(|e| e.to_str()), Some("png"));
            // A tenth into its 12.513 s.
            assert_eq!(std::fs::read_to_string(&first).unwrap(), "PNG at 1.251");
            let made = lab.log("ffmpeg.log");
            assert_eq!(made.len(), 1);
            assert!(
                made[0].starts_with(&format!(
                    "-v error -nostdin -y -ss 1.251 -i {} -map 0:v:0 -frames:v 1 -vf scale='min(640,iw)':'min(640,ih)'",
                    video.display()
                )),
                "{}",
                made[0]
            );

            // Asked again: from the cache, neither program runs.
            let probes = lab.log("ffprobe.log").len();
            assert_eq!(poster_in(&lab.tools, &lab.cache(), &video, 640).unwrap(), first);
            assert_eq!((lab.log("ffmpeg.log").len(), lab.log("ffprobe.log").len()), (1, probes));

            // Another size is another picture.
            let small = poster_in(&lab.tools, &lab.cache(), &video, 160).unwrap();
            assert_ne!(small, first);
            assert_eq!(lab.log("ffmpeg.log").len(), 2);

            // The file changed (its size, and its time): a new poster; the old one is not served.
            std::fs::write(&video, "other media bytes, longer").unwrap();
            let second = poster_in(&lab.tools, &lab.cache(), &video, 640).unwrap();
            assert_ne!(second, first);
            assert_eq!(lab.log("ffmpeg.log").len(), 3);
            // The same bytes, a later time of change: new again.
            let later = std::time::SystemTime::now() + Duration::from_secs(120);
            std::fs::File::options().write(true).open(&video).unwrap().set_modified(later).unwrap();
            let third = poster_in(&lab.tools, &lab.cache(), &video, 640).unwrap();
            assert!(third != second && third != first);
            assert_eq!(lab.log("ffmpeg.log").len(), 4);
            // No half-written pictures are left behind.
            let parts =
                std::fs::read_dir(lab.cache()).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().contains(".part")).count();
            assert_eq!(parts, 0);
        }

        #[test]
        fn sound_has_no_picture_and_failures_say_why() {
            let lab = Lab::new();
            let voice = lab.media("voice.wav", &sound());
            let e = poster_in(&lab.tools, &lab.cache(), &voice, 640).unwrap_err();
            assert_eq!(e, "no picture: voice.wav is a sound file");
            assert!(lab.log("ffmpeg.log").is_empty());

            // A file that cannot be sought: the first frame instead.
            let video = lab.media("stream.ts", &video_with_sound());
            std::fs::write(lab.tmp.path().join("no-seek"), "").unwrap();
            let png = poster_in(&lab.tools, &lab.cache(), &video, 640).unwrap();
            assert_eq!(std::fs::read_to_string(&png).unwrap(), "PNG at 0.000");
            assert_eq!(lab.log("ffmpeg.log").len(), 2);

            // ffmpeg fails: its reason, and nothing in the cache for that file.
            let broken = lab.media("broken.mp4", &video_with_sound());
            std::fs::write(lab.tmp.path().join("ffmpeg-fails"), "").unwrap();
            let before = std::fs::read_dir(lab.cache()).unwrap().count();
            let e = poster_in(&lab.tools, &lab.cache(), &broken, 640).unwrap_err();
            assert_eq!(e, "no picture could be made of broken.mp4: Conversion failed!");
            assert_eq!(std::fs::read_dir(lab.cache()).unwrap().count(), before);
        }

        #[test]
        fn a_program_that_hangs_is_stopped() {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", "sleep 30"]);
            let started = Instant::now();
            let e = run(command, Duration::from_millis(1200), "ffprobe").err().unwrap();
            assert_eq!(e, "ffprobe did not finish in 1 s");
            assert!(started.elapsed() < Duration::from_secs(10));
        }
    }
}
