//! Subtitles as text: SubRip (`.srt`) cues, read, written and merged, and the file of word
//! timings (`<name>.words.json`) the narrator writes beside a voice-over. Shared by the narrator
//! (`craftcrew-tts`) and the hub's `captions_merge` (`craftcrew-core`).

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::WordTiming;

/// One subtitle: its text (lines joined with `\n`) and when it shows, in milliseconds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cue {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

/// What `<name>.words.json` holds: when each word of a spoken text is heard, for word-by-word
/// captions and cuts on words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Words {
    /// The language spoken, when known (`en-US`, `bs`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The length of the audio in milliseconds, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    pub words: Vec<WordTiming>,
}

/// `cues` as an SRT file, numbered from 1.
pub fn to_srt(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        let _ = write!(out, "{}\n{} --> {}\n{}\n\n", i + 1, timestamp(cue.start_ms), timestamp(cue.end_ms), cue.text);
    }
    out
}

/// `HH:MM:SS,mmm`.
pub fn timestamp(ms: u64) -> String {
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// The cues of an SRT file, in the file's order. The numbers are not read (a merged file gets
/// new ones); a block without text is left out. An error names the line that is not a time.
pub fn parse_srt(text: &str) -> Result<Vec<Cue>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches('\r')).collect();
    let mut cues = Vec::new();
    let mut at = 0;
    while let Some(line) = lines.get(at) {
        let Some((from, to)) = line.split_once("-->") else {
            at += 1;
            continue;
        };
        let bad = || format!("line {}: \"{}\" is not a subtitle time (00:00:01,000 --> 00:00:02,500)", at + 1, line.trim());
        let start_ms = parse_timestamp(from).ok_or_else(bad)?;
        // Position hints may follow the end time (`X1:… Y1:…`).
        let end_ms = to.split_whitespace().next().and_then(parse_timestamp).ok_or_else(bad)?;
        at += 1;
        let mut body = Vec::new();
        while let Some(line) = lines.get(at).filter(|l| !l.trim().is_empty()) {
            body.push(line.trim());
            at += 1;
        }
        if !body.is_empty() {
            cues.push(Cue { text: body.join("\n"), start_ms, end_ms: end_ms.max(start_ms) });
        }
    }
    Ok(cues)
}

/// `HH:MM:SS,mmm` (also with `.` before the milliseconds, or without hours) in milliseconds.
fn parse_timestamp(text: &str) -> Option<u64> {
    let text = text.trim();
    let (clock, fraction) = match text.rsplit_once([',', '.']) {
        Some((clock, fraction)) => (clock, fraction),
        None => (text, "0"),
    };
    if fraction.is_empty() || fraction.len() > 3 || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // "5" is 500 ms, "05" is 50 ms.
    let ms = fraction.parse::<u64>().ok()? * 10u64.pow(3 - u32::try_from(fraction.len()).ok()?);
    let mut seconds = 0u64;
    let mut parts = 0;
    for part in clock.split(':') {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        seconds = seconds.checked_mul(60)?.checked_add(part.parse().ok()?)?;
        parts += 1;
    }
    if !(2..=3).contains(&parts) {
        return None;
    }
    seconds.checked_mul(1000)?.checked_add(ms)
}

/// One list of cues from several clips, each moved to where its clip starts in the cut
/// (`at_ms`), in order of time, and how many of them were shortened: a cue that would still
/// show when the next one starts ends there.
pub fn merge(clips: Vec<(u64, Vec<Cue>)>) -> (Vec<Cue>, usize) {
    let mut all: Vec<Cue> = clips
        .into_iter()
        .flat_map(|(at_ms, cues)| {
            cues.into_iter().map(move |c| Cue { text: c.text, start_ms: c.start_ms.saturating_add(at_ms), end_ms: c.end_ms.saturating_add(at_ms) })
        })
        .collect();
    // Stable: cues of the same start keep the clips' order.
    all.sort_by_key(|c| c.start_ms);
    let starts: Vec<u64> = all.iter().map(|c| c.start_ms).collect();
    let mut shortened = 0;
    for (cue, next_start) in all.iter_mut().zip(starts.iter().skip(1)) {
        if *next_start > cue.start_ms && *next_start < cue.end_ms {
            cue.end_ms = *next_start;
            shortened += 1;
        }
    }
    (all, shortened)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(text: &str, start_ms: u64, end_ms: u64) -> Cue {
        Cue { text: text.into(), start_ms, end_ms }
    }

    #[test]
    fn an_srt_file_reads_back_as_it_was_written() {
        let cues = vec![cue("Welcome.", 100, 1200), cue("Two lines\nof text", 3_723_004, 3_724_500)];
        let srt = to_srt(&cues);
        assert_eq!(srt, "1\n00:00:00,100 --> 00:00:01,200\nWelcome.\n\n2\n01:02:03,004 --> 01:02:04,500\nTwo lines\nof text\n\n");
        assert_eq!(parse_srt(&srt).unwrap(), cues);
        assert_eq!(to_srt(&[]), "");
        assert_eq!(parse_srt("").unwrap(), []);
    }

    #[test]
    fn other_peoples_srt_files_read_too() {
        // A byte order mark, Windows line ends, no numbers, a dot before the milliseconds,
        // position hints, a block without text and no blank line at the end.
        let srt = "\u{feff}1\r\n00:00:01.5 --> 00:00:02.25 X1:10 Y1:20\r\nHello\r\n\r\n00:03,000 --> 00:04,000\r\nNo hours\r\n\r\n3\r\n00:00:05,000 --> 00:00:06,000\r\n\r\n4\r\n00:00:07,000 --> 00:00:06,000\r\nEnds early";
        assert_eq!(parse_srt(srt).unwrap(), [cue("Hello", 1500, 2250), cue("No hours", 3000, 4000), cue("Ends early", 7000, 7000)]);
    }

    #[test]
    fn a_bad_time_names_its_line() {
        let e = parse_srt("1\n00:00:01,000 --> soon\nHello\n").unwrap_err();
        assert!(e.starts_with("line 2:") && e.contains("soon"), "{e}");
        assert!(parse_srt("1\n1:2:3:4,000 --> 00:00:02,000\nx\n").is_err());
        assert!(parse_srt("1\n00:00:01,0000 --> 00:00:02,000\nx\n").is_err());
        assert!(parse_srt("1\n-1:00,000 --> 00:00:02,000\nx\n").is_err());
        // Plain text is no subtitles, not an error.
        assert_eq!(parse_srt("just a note\nwith two lines\n").unwrap(), []);
    }

    #[test]
    fn clips_are_moved_to_their_place_and_put_in_order() {
        let intro = vec![cue("Welcome to the show.", 0, 1400), cue("Stay with us.", 1500, 2600)];
        let outro = vec![cue("See you soon.", 100, 1300)];
        // Given out of order: the outro first.
        let (merged, shortened) = merge(vec![(10_000, outro), (2000, intro)]);
        assert_eq!(shortened, 0);
        assert_eq!(merged, [cue("Welcome to the show.", 2000, 3400), cue("Stay with us.", 3500, 4600), cue("See you soon.", 10_100, 11_300)]);
        assert_eq!(
            to_srt(&merged),
            "1\n00:00:02,000 --> 00:00:03,400\nWelcome to the show.\n\n\
             2\n00:00:03,500 --> 00:00:04,600\nStay with us.\n\n\
             3\n00:00:10,100 --> 00:00:11,300\nSee you soon.\n\n"
        );
    }

    #[test]
    fn a_cue_ends_when_the_next_clips_first_one_starts() {
        let a = vec![cue("The first clip runs long", 0, 3000)];
        let b = vec![cue("The second starts", 0, 1000)];
        assert_eq!(
            merge(vec![(0, a.clone()), (2000, b.clone())]),
            (vec![cue("The first clip runs long", 0, 2000), cue("The second starts", 2000, 3000)], 1)
        );
        // The same start: both stay as they are, in the clips' order.
        assert_eq!(merge(vec![(0, a), (0, b)]), (vec![cue("The first clip runs long", 0, 3000), cue("The second starts", 0, 1000)], 0));
        assert_eq!(merge(Vec::new()), (Vec::new(), 0));
    }

    #[test]
    fn words_files_read_and_write() {
        let words = Words {
            language: Some("en-US".into()),
            duration_ms: Some(1050),
            words: vec![WordTiming { text: "Hello".into(), start_ms: 100, end_ms: 600 }],
        };
        let json = serde_json::to_value(&words).unwrap();
        assert_eq!(json, serde_json::json!({"language": "en-US", "duration_ms": 1050, "words": [{"text": "Hello", "start_ms": 100, "end_ms": 600}]}));
        assert_eq!(serde_json::from_value::<Words>(json).unwrap(), words);
        assert_eq!(serde_json::to_value(Words::default()).unwrap(), serde_json::json!({"words": []}));
    }
}
