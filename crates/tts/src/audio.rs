//! WAV files: raw samples wrapped in a RIFF header, the length of a WAV, and MP3 → WAV through
//! `ffmpeg` (any system; the caller says where it is) or the system `afconvert` (macOS).

use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::TtsError;

/// The system tools for audio; tests point them at stand-ins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioTools {
    /// Converts MP3 to WAV.
    pub afconvert: PathBuf,
    /// Plays a voice sample.
    pub afplay: PathBuf,
}

impl AudioTools {
    pub fn system() -> Self {
        Self { afconvert: "/usr/bin/afconvert".into(), afplay: "/usr/bin/afplay".into() }
    }
}

impl Default for AudioTools {
    fn default() -> Self {
        Self::system()
    }
}

const BITS_PER_SAMPLE: u16 = 16;

/// The MP3 Edge TTS sends (`audio-24khz-48kbitrate-mono-mp3`) is 48 kbit/s at a constant rate:
/// 6 bytes a millisecond. The one place that knows it.
pub const MP3_BYTES_PER_MS: u64 = 6;

/// How long `bytes` of that MP3 play, in milliseconds (an estimate: the file's own headers are
/// counted as sound).
pub fn mp3_duration_ms(bytes: usize) -> u64 {
    u64::try_from(bytes).unwrap_or(u64::MAX) / MP3_BYTES_PER_MS
}

/// A WAV file of signed 16-bit little-endian PCM `samples` (a trailing half sample is dropped).
pub fn wav_from_pcm16(samples: &[u8], sample_rate: u32, channels: u16) -> Vec<u8> {
    let channels = channels.max(1);
    let block_align = channels.saturating_mul(BITS_PER_SAMPLE / 8);
    let usable = samples.len() - samples.len() % usize::from(block_align);
    let data = samples.get(..usable).unwrap_or_default();
    let data_len = u32::try_from(data.len()).unwrap_or(u32::MAX - 36);
    let byte_rate = sample_rate.saturating_mul(u32::from(block_align));

    let mut out = Vec::with_capacity(44 + data.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&data_len.saturating_add(36).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&BITS_PER_SAMPLE.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(data);
    out
}

/// How long a WAV file plays, in milliseconds; `None` when it is not a PCM WAV this can read.
pub fn wav_duration_ms(wav: &[u8]) -> Option<u64> {
    if wav.get(0..4)? != b"RIFF" || wav.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut format: Option<(u64, u64, u64)> = None;
    let mut at = 12usize;
    while let Some(id) = wav.get(at..at.checked_add(4)?) {
        let size = u64::from(u32_at(wav, at.checked_add(4)?)?);
        let body = at.checked_add(8)?;
        match id {
            b"fmt " => {
                let channels = u64::from(u16_at(wav, body.checked_add(2)?)?);
                let rate = u64::from(u32_at(wav, body.checked_add(4)?)?);
                let bits = u64::from(u16_at(wav, body.checked_add(14)?)?);
                format = Some((channels, rate, bits.div_ceil(8)));
            }
            b"data" => {
                let (channels, rate, bytes) = format?;
                // A file written while streaming may claim more data than it holds.
                let held = u64::try_from(wav.len().saturating_sub(body)).ok()?;
                let data_len = size.min(held);
                let per_second = rate.checked_mul(channels)?.checked_mul(bytes)?;
                if per_second == 0 {
                    return None;
                }
                return data_len.checked_mul(1000).map(|n| n / per_second);
            }
            _ => {}
        }
        // Chunks are padded to an even size.
        let next = size.checked_add(size % 2)?;
        at = body.checked_add(usize::try_from(next).ok()?)?;
    }
    None
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// `ffmpeg -i <mp3> -c:a pcm_s16le -f wav <wav>`: an MP3 made into a 16-bit WAV of the same
/// sample rate and channels, on every system. `ffmpeg` is the program to run (the caller found
/// it); a `wav` that exists is not written over.
pub fn to_wav_with_ffmpeg(ffmpeg: &Path, mp3: &Path, wav: &Path) -> Result<(), TtsError> {
    let out = craftcrew_proto::process::command(ffmpeg)
        .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-n", "-i"])
        .arg(mp3)
        .args(["-vn", "-c:a", "pcm_s16le", "-f", "wav"])
        .arg(wav)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| TtsError::Io(format!("cannot run {}: {e}", ffmpeg.display())))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let reason = stderr.lines().map(str::trim).rfind(|line| !line.is_empty()).map_or_else(|| out.status.to_string(), str::to_owned);
        return Err(TtsError::Io(format!("ffmpeg could not make {} into a WAV: {reason}", mp3.display())));
    }
    if !wav.is_file() {
        return Err(TtsError::Io(format!("ffmpeg wrote no {}", wav.display())));
    }
    Ok(())
}

/// `afconvert -f WAVE -d LEI16 <mp3> <wav>`: an MP3 made into a 16-bit WAV (macOS).
pub fn to_wav(tools: &AudioTools, mp3: &Path, wav: &Path) -> Result<(), TtsError> {
    if cfg!(windows) {
        return Err(TtsError::Io(format!("making {} a WAV needs FFmpeg here (macOS's afconvert is not on Windows)", mp3.display())));
    }
    let out = craftcrew_proto::process::command(&tools.afconvert)
        .args(["-f", "WAVE", "-d", "LEI16"])
        .arg(mp3)
        .arg(wav)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| TtsError::Io(format!("cannot run {}: {e}", tools.afconvert.display())))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let reason = stderr.trim();
        let reason = if reason.is_empty() { out.status.to_string() } else { reason.to_owned() };
        return Err(TtsError::Io(format!("afconvert could not make {} into a WAV: {reason}", mp3.display())));
    }
    if !wav.is_file() {
        return Err(TtsError::Io(format!("afconvert wrote no {}", wav.display())));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn pcm_becomes_a_wav_with_its_duration() {
        // One second of silence at 24 kHz mono.
        let samples = vec![0u8; 48_000];
        let wav = wav_from_pcm16(&samples, 24_000, 1);
        assert_eq!(wav.len(), 44 + 48_000);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(u32_at(&wav, 4), Some(36 + 48_000));
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(u16_at(&wav, 20), Some(1));
        assert_eq!(u16_at(&wav, 22), Some(1));
        assert_eq!(u32_at(&wav, 24), Some(24_000));
        assert_eq!(u32_at(&wav, 28), Some(48_000));
        assert_eq!(u16_at(&wav, 32), Some(2));
        assert_eq!(u16_at(&wav, 34), Some(16));
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(u32_at(&wav, 40), Some(48_000));
        assert_eq!(wav_duration_ms(&wav), Some(1000));

        assert_eq!(wav_duration_ms(&wav_from_pcm16(&[0; 12_000], 24_000, 1)), Some(250));
        assert_eq!(wav_duration_ms(&wav_from_pcm16(&[0; 44_100 * 4], 44_100, 2)), Some(1000));
    }

    #[test]
    fn a_half_sample_is_dropped() {
        let wav = wav_from_pcm16(&[1, 2, 3], 24_000, 1);
        assert_eq!(wav.len(), 46);
        assert_eq!(u32_at(&wav, 40), Some(2));
        assert_eq!(wav_duration_ms(&wav_from_pcm16(&[], 24_000, 1)), Some(0));
    }

    #[test]
    fn other_chunks_are_skipped() {
        let wav = wav_from_pcm16(&[0; 4800], 24_000, 1);
        let mut with_list = wav[..36].to_vec();
        with_list.extend_from_slice(b"LIST");
        with_list.extend_from_slice(&3u32.to_le_bytes());
        with_list.extend_from_slice(b"abc\0"); // 3 bytes and the pad byte
        with_list.extend_from_slice(&wav[36..]);
        assert_eq!(wav_duration_ms(&with_list), Some(100));
    }

    #[test]
    fn a_streamed_wav_counts_what_it_holds() {
        let mut wav = wav_from_pcm16(&[0; 4800], 24_000, 1);
        wav[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(wav_duration_ms(&wav), Some(100));
    }

    #[test]
    fn bad_files_never_panic() {
        let good = wav_from_pcm16(&[0; 4800], 24_000, 1);
        for cut in 0..44 {
            assert_eq!(wav_duration_ms(&good[..cut]), None, "cut at {cut}");
        }
        assert_eq!(wav_duration_ms(b""), None);
        assert_eq!(wav_duration_ms(b"ID3\x04 not a wav at all"), None);
        let mut no_rate = good.clone();
        no_rate[24..28].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(wav_duration_ms(&no_rate), None);
        let mut huge_chunk = good.clone();
        huge_chunk[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(wav_duration_ms(&huge_chunk), None);
        let mut data_first = good[..12].to_vec();
        data_first.extend_from_slice(&good[36..]);
        assert_eq!(wav_duration_ms(&data_first), None, "data before fmt");
        for len in 0..64 {
            let junk: Vec<u8> = (0..len).map(|i| (i * 37 % 251) as u8).collect();
            let _ = wav_duration_ms(&junk);
            let mut riff = b"RIFF\0\0\0\0WAVE".to_vec();
            riff.extend_from_slice(&junk);
            let _ = wav_duration_ms(&riff);
        }
    }

    fn script(dir: &Path, body: &str) -> PathBuf {
        let path = dir.join("afconvert");
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn to_wav_runs_afconvert() {
        let tmp = tempfile::tempdir().unwrap();
        let args = tmp.path().join("args");
        let afconvert = script(tmp.path(), &format!("echo \"$@\" > '{}'\ncp \"$5\" \"$6\"", args.display()));
        let tools = AudioTools { afconvert, afplay: "/nonexistent/afplay".into() };
        let mp3 = tmp.path().join("narration.mp3");
        let wav = tmp.path().join("narration.wav");
        fs::write(&mp3, b"mp3 bytes").unwrap();
        to_wav(&tools, &mp3, &wav).unwrap();
        assert_eq!(fs::read(&wav).unwrap(), b"mp3 bytes");
        assert_eq!(fs::read_to_string(&args).unwrap().trim(), format!("-f WAVE -d LEI16 {} {}", mp3.display(), wav.display()));
    }

    #[test]
    fn to_wav_reports_a_failing_or_missing_afconvert() {
        let tmp = tempfile::tempdir().unwrap();
        let mp3 = tmp.path().join("a.mp3");
        let wav = tmp.path().join("a.wav");
        fs::write(&mp3, b"x").unwrap();

        let failing = AudioTools { afconvert: script(tmp.path(), "echo 'Error: unsupported file' >&2\nexit 1"), ..AudioTools::system() };
        let e = to_wav(&failing, &mp3, &wav).unwrap_err();
        assert!(matches!(&e, TtsError::Io(m) if m.contains("unsupported file")), "{e}");

        let silent = AudioTools { afconvert: script(tmp.path(), "exit 0"), ..AudioTools::system() };
        assert!(matches!(to_wav(&silent, &mp3, &wav), Err(TtsError::Io(m)) if m.contains("wrote no")));

        let missing = AudioTools { afconvert: tmp.path().join("no-such-tool"), ..AudioTools::system() };
        assert!(matches!(to_wav(&missing, &mp3, &wav), Err(TtsError::Io(m)) if m.contains("cannot run")));
    }

    #[test]
    fn to_wav_with_ffmpeg_runs_the_program_it_is_given() {
        let tmp = tempfile::tempdir().unwrap();
        let args = tmp.path().join("args");
        let last = "for a; do out=\"$a\"; done";
        let ffmpeg = script(tmp.path(), &format!("echo \"$@\" > '{}'\n{last}\ncp \"$7\" \"$out\"", args.display()));
        let mp3 = tmp.path().join("narration.mp3");
        let wav = tmp.path().join("narration.wav");
        fs::write(&mp3, b"mp3 bytes").unwrap();
        to_wav_with_ffmpeg(&ffmpeg, &mp3, &wav).unwrap();
        assert_eq!(fs::read(&wav).unwrap(), b"mp3 bytes");
        // Never over a file (`-n`), the sound only, 16-bit samples at the MP3's own rate.
        assert_eq!(
            fs::read_to_string(&args).unwrap().trim(),
            format!("-nostdin -hide_banner -loglevel error -n -i {} -vn -c:a pcm_s16le -f wav {}", mp3.display(), wav.display())
        );

        fs::remove_file(&wav).unwrap();
        let failing = script(tmp.path(), "echo 'warming up' >&2\necho 'a.mp3: Invalid data found when processing input' >&2\nexit 1");
        let e = to_wav_with_ffmpeg(&failing, &mp3, &wav).unwrap_err();
        assert!(
            matches!(&e, TtsError::Io(m) if m.starts_with("ffmpeg could not make") && m.ends_with("Invalid data found when processing input")),
            "{e}"
        );
        let silent = script(tmp.path(), "exit 0");
        assert!(matches!(to_wav_with_ffmpeg(&silent, &mp3, &wav), Err(TtsError::Io(m)) if m.contains("ffmpeg wrote no")));
        let missing = tmp.path().join("no-such-tool");
        assert!(matches!(to_wav_with_ffmpeg(&missing, &mp3, &wav), Err(TtsError::Io(m)) if m.contains("cannot run")));
    }

    /// With the real FFmpeg named by `CRAFTCREW_FFMPEG` (`CRAFTCREW_FFMPEG=… cargo test -p
    /// craftcrew-tts -- --ignored real_ffmpeg`): an MP3 like Edge's (24 kHz mono, 48 kbit/s), made
    /// by ffmpeg itself, becomes a 16-bit WAV of the same rate and length.
    #[test]
    #[ignore = "needs CRAFTCREW_FFMPEG set to a real FFmpeg"]
    fn real_ffmpeg_makes_an_mp3_a_wav() {
        let ffmpeg = PathBuf::from(std::env::var_os("CRAFTCREW_FFMPEG").expect("set CRAFTCREW_FFMPEG to the real program"));
        let tmp = tempfile::tempdir().unwrap();
        let (mp3, wav) = (tmp.path().join("line.mp3"), tmp.path().join("line.wav"));
        let made = std::process::Command::new(&ffmpeg)
            .args(["-v", "error", "-y", "-f", "lavfi", "-i", "sine=frequency=220:sample_rate=24000:duration=2"])
            .args(["-ac", "1", "-c:a", "libmp3lame", "-b:a", "48k"])
            .arg(&mp3)
            .output()
            .unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        to_wav_with_ffmpeg(&ffmpeg, &mp3, &wav).unwrap();
        let bytes = fs::read(&wav).unwrap();
        assert_eq!((u16_at(&bytes, 20), u16_at(&bytes, 22), u32_at(&bytes, 24), u16_at(&bytes, 34)), (Some(1), Some(1), Some(24_000), Some(16)));
        let length = wav_duration_ms(&bytes).unwrap();
        assert!((1950..=2150).contains(&length), "{length} ms");
        println!("{} bytes of MP3 -> {} bytes of WAV, {length} ms, 24 kHz mono 16-bit", fs::metadata(&mp3).unwrap().len(), bytes.len());
        // Never over a file that is there.
        let e = to_wav_with_ffmpeg(&ffmpeg, &mp3, &wav).unwrap_err();
        assert!(matches!(&e, TtsError::Io(m) if m.contains("File exists")), "{e}");
        assert_eq!(fs::read(&wav).unwrap(), bytes);
    }

    #[test]
    fn system_tools() {
        assert_eq!(AudioTools::default().afconvert, PathBuf::from("/usr/bin/afconvert"));
        assert_eq!(AudioTools::default().afplay, PathBuf::from("/usr/bin/afplay"));
    }
}
