//! Subtitles (SRT) from the timings of the spoken words.

use craftcrew_proto::WordTiming;
use craftcrew_proto::captions::{Cue, to_srt};

/// The usual longest subtitle line, in characters.
pub const MAX_CHARS: usize = 42;
/// The usual longest time one subtitle stays on screen.
pub const MAX_MS: u64 = 3500;
/// The shortest time a subtitle stays on screen, unless the next one starts sooner: a word
/// spoken in a quarter of a second cannot be read in one.
pub const MIN_MS: u64 = 1000;
/// How long a subtitle stays after its last word ends, unless the next one starts sooner.
pub const LINGER_MS: u64 = 200;

/// An SRT file of `words`: [`cues_from_words`], each kept on screen long enough to read
/// ([`hold`]).
pub fn srt_from_words(words: &[WordTiming], max_chars: usize, max_ms: u64) -> String {
    let mut cues = cues_from_words(words, max_chars, max_ms);
    hold(&mut cues, max_ms);
    to_srt(&cues)
}

/// `words` grouped into subtitles: a subtitle ends after a sentence (`.`, `?`, `!`), after a
/// comma once its line is half full, before it would pass `max_chars` characters or `max_ms`
/// milliseconds. A single word longer than `max_chars` stands alone. A word of only punctuation
/// (Edge reports some) joins the word before it. Each lasts from its first word's start to its
/// last word's end.
pub fn cues_from_words(words: &[WordTiming], max_chars: usize, max_ms: u64) -> Vec<Cue> {
    let chars = |cue: &Cue| cue.text.chars().count();
    let mut cues: Vec<Cue> = Vec::new();
    let mut current: Option<Cue> = None;
    for word in words {
        let text = word.text.trim();
        if text.is_empty() {
            continue;
        }
        let punctuation_only = !text.chars().any(char::is_alphanumeric);
        let end_ms = word.end_ms.max(word.start_ms);
        if punctuation_only && let Some(cue) = current.as_mut().or_else(|| cues.last_mut()) {
            cue.text.push_str(text);
            cue.end_ms = cue.end_ms.max(end_ms);
        } else {
            if let Some(cue) =
                current.take_if(|cue| chars(cue) + 1 + text.chars().count() > max_chars || end_ms.saturating_sub(cue.start_ms) > max_ms)
            {
                cues.push(cue);
            }
            match current.as_mut() {
                Some(cue) => {
                    cue.text.push(' ');
                    cue.text.push_str(text);
                    cue.end_ms = cue.end_ms.max(end_ms);
                }
                None => current = Some(Cue { text: text.to_owned(), start_ms: word.start_ms, end_ms }),
            }
        }
        let Some(cue) = current.as_ref() else { continue };
        if ends_sentence(&cue.text) || (ends_clause(&cue.text) && chars(cue) * 2 >= max_chars) {
            cues.extend(current.take());
        }
    }
    cues.extend(current);
    cues
}

/// Keep each subtitle on screen long enough to read: [`LINGER_MS`] after its last word and at
/// least [`MIN_MS`] in all, but never past the start of the next one, and never longer than
/// `max_ms` (one that already is stays as it is). Nothing is made shorter.
pub fn hold(cues: &mut [Cue], max_ms: u64) {
    let starts: Vec<u64> = cues.iter().map(|c| c.start_ms).collect();
    for (i, cue) in cues.iter_mut().enumerate() {
        let mut end = cue.end_ms.saturating_add(LINGER_MS).max(cue.start_ms.saturating_add(MIN_MS));
        end = end.min(cue.start_ms.saturating_add(max_ms));
        if let Some(next) = starts.get(i + 1) {
            end = end.min(*next);
        }
        cue.end_ms = cue.end_ms.max(end);
    }
}

/// The text without closing quotes and brackets at its end.
fn last_mark(text: &str) -> Option<char> {
    text.trim_end_matches(['"', '\'', ')', ']', '»', '”', '’']).chars().last()
}

fn ends_sentence(text: &str) -> bool {
    matches!(last_mark(text), Some('.' | '?' | '!' | '…'))
}

fn ends_clause(text: &str) -> bool {
    matches!(last_mark(text), Some(',' | ';' | ':' | '—'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[(&str, u64, u64)]) -> Vec<WordTiming> {
        list.iter().map(|(text, start_ms, end_ms)| WordTiming { text: (*text).into(), start_ms: *start_ms, end_ms: *end_ms }).collect()
    }

    /// Words of `text` spoken one after another, each 300 ms.
    fn spoken(text: &str) -> Vec<WordTiming> {
        text.split_whitespace()
            .enumerate()
            .map(|(i, w)| WordTiming { text: w.into(), start_ms: i as u64 * 300, end_ms: i as u64 * 300 + 250 })
            .collect()
    }

    fn texts(srt: &str) -> Vec<&str> {
        srt.split("\n\n").filter(|b| !b.is_empty()).filter_map(|b| b.lines().nth(2)).collect()
    }

    #[test]
    fn nothing_gives_an_empty_file() {
        assert_eq!(srt_from_words(&[], MAX_CHARS, MAX_MS), "");
        assert_eq!(srt_from_words(&words(&[(" ", 0, 10)]), MAX_CHARS, MAX_MS), "");
    }

    #[test]
    fn one_word() {
        // A word spoken in half a second stays a whole one.
        assert_eq!(srt_from_words(&words(&[("Hello", 100, 600)]), MAX_CHARS, MAX_MS), "1\n00:00:00,100 --> 00:00:01,100\nHello\n\n");
    }

    #[test]
    fn timestamps_count_hours() {
        let srt = srt_from_words(&words(&[("Late", 3_723_004, 3_724_500)]), MAX_CHARS, MAX_MS);
        assert_eq!(srt, "1\n01:02:03,004 --> 01:02:04,700\nLate\n\n");
    }

    #[test]
    fn sentences_end_subtitles() {
        let srt = srt_from_words(&spoken("Welcome to CraftCrew. Is it ready? Yes!"), MAX_CHARS, MAX_MS);
        assert_eq!(
            srt,
            "1\n00:00:00,000 --> 00:00:00,900\nWelcome to CraftCrew.\n\n\
             2\n00:00:00,900 --> 00:00:01,800\nIs it ready?\n\n\
             3\n00:00:01,800 --> 00:00:02,800\nYes!\n\n"
        );
        assert_eq!(texts(&srt_from_words(&spoken("He said \"stop.\" Then left."), MAX_CHARS, MAX_MS)), ["He said \"stop.\"", "Then left."]);
    }

    #[test]
    fn a_comma_ends_a_long_line_only() {
        assert_eq!(texts(&srt_from_words(&spoken("Red, green and blue."), MAX_CHARS, MAX_MS)), ["Red, green and blue."]);
        let srt = srt_from_words(&spoken("The quick brown fox jumps over, the lazy dog sleeps."), MAX_CHARS, MAX_MS);
        assert_eq!(texts(&srt), ["The quick brown fox jumps over,", "the lazy dog sleeps."]);
    }

    #[test]
    fn punctuation_words_join_the_word_before() {
        let srt = srt_from_words(
            &words(&[("Hello", 0, 400), (",", 400, 400), ("world", 500, 900), (".", 900, 950), ("Again", 1000, 1400)]),
            MAX_CHARS,
            MAX_MS,
        );
        assert_eq!(texts(&srt), ["Hello, world.", "Again"]);
        assert!(srt.starts_with("1\n00:00:00,000 --> 00:00:01,000\n"), "{srt}");
    }

    #[test]
    fn long_text_never_passes_the_limits() {
        let text = "CraftCrew drives the official ArtCraft apps from one window and lets Claude Code and Codex \
                    work in them through your subscription while you watch every step they take and approve \
                    the risky ones before anything happens to your documents or files on this computer";
        let words = spoken(text);
        let srt = srt_from_words(&words, MAX_CHARS, MAX_MS);
        let lines = texts(&srt);
        assert!(lines.len() > 4, "{srt}");
        for line in &lines {
            assert!(line.chars().count() <= MAX_CHARS, "{line:?} is longer than {MAX_CHARS}");
        }
        assert_eq!(lines.join(" "), text.split_whitespace().collect::<Vec<_>>().join(" "), "no word is lost");
        for block in srt.split("\n\n").filter(|b| !b.is_empty()) {
            let times = block.lines().nth(1).unwrap();
            let (from, to) = times.split_once(" --> ").unwrap();
            let ms = |t: &str| -> u64 {
                let (hms, ms) = t.split_once(',').unwrap();
                let p: Vec<u64> = hms.split(':').map(|n| n.parse().unwrap()).collect();
                ((p[0] * 60 + p[1]) * 60 + p[2]) * 1000 + ms.parse::<u64>().unwrap()
            };
            assert!(ms(to) - ms(from) <= MAX_MS, "{block}");
        }
        let numbers: Vec<usize> = srt.split("\n\n").filter(|b| !b.is_empty()).map(|b| b.lines().next().unwrap().parse().unwrap()).collect();
        assert_eq!(numbers, (1..=lines.len()).collect::<Vec<_>>());
    }

    #[test]
    fn slow_speech_splits_by_time() {
        let srt = srt_from_words(&words(&[("One", 0, 1000), ("two", 1500, 2500), ("three", 3000, 4000)]), MAX_CHARS, MAX_MS);
        assert_eq!(texts(&srt), ["One two", "three"]);
    }

    #[test]
    fn a_word_longer_than_the_line_stands_alone() {
        let srt = srt_from_words(&words(&[("a", 0, 100), ("Donaudampfschifffahrtsgesellschaft", 100, 900), ("b", 900, 1000)]), 20, MAX_MS);
        assert_eq!(texts(&srt), ["a", "Donaudampfschifffahrtsgesellschaft", "b"]);
    }

    /// (start, end) of every subtitle of `srt`, in milliseconds.
    fn times(srt: &str) -> Vec<(u64, u64)> {
        craftcrew_proto::captions::parse_srt(srt).unwrap().iter().map(|c| (c.start_ms, c.end_ms)).collect()
    }

    #[test]
    fn no_subtitle_is_shorter_than_a_second_unless_the_next_one_starts() {
        // Short sentences, one after another and then after a pause.
        let spoken = words(&[("Yes!", 0, 250), ("No.", 300, 500), ("Maybe?", 2000, 2400), ("Stop.", 9000, 9100)]);
        let srt = srt_from_words(&spoken, MAX_CHARS, MAX_MS);
        assert_eq!(texts(&srt), ["Yes!", "No.", "Maybe?", "Stop."]);
        let times = times(&srt);
        assert_eq!(times, [(0, 300), (300, 1300), (2000, 3000), (9000, 10_000)]);
        for (i, (start, end)) in times.iter().enumerate() {
            let next_starts_now = times.get(i + 1).is_some_and(|(next, _)| next == end);
            assert!(end - start >= MIN_MS || next_starts_now, "subtitle {} lasts {} ms", i + 1, end - start);
        }
        // Without the hold the first would flash by.
        assert_eq!(cues_from_words(&spoken, MAX_CHARS, MAX_MS).first().map(|c| (c.start_ms, c.end_ms)), Some((0, 250)));
    }

    #[test]
    fn a_subtitle_lingers_after_its_last_word_but_never_into_the_next() {
        // Long enough already: only the linger is added.
        let srt = srt_from_words(&words(&[("A", 0, 500), ("longer", 600, 1400), ("line.", 1500, 2000), ("Next.", 5000, 5600)]), MAX_CHARS, MAX_MS);
        assert_eq!(times(&srt), [(0, 2200), (5000, 6000)]);
        // The next one starts 50 ms after the last word: it ends there.
        let srt = srt_from_words(&words(&[("One", 0, 400), ("more.", 500, 1500), ("Then", 1550, 1900), ("this.", 2000, 2600)]), MAX_CHARS, MAX_MS);
        assert_eq!(times(&srt), [(0, 1550), (1550, 2800)]);
    }

    #[test]
    fn the_hold_never_passes_the_longest_time_or_shortens() {
        let mut cues = vec![
            Cue { text: "Almost full".into(), start_ms: 0, end_ms: 3400 },
            Cue { text: "Too long already".into(), start_ms: 10_000, end_ms: 15_000 },
        ];
        hold(&mut cues, MAX_MS);
        assert_eq!(cues.iter().map(|c| (c.start_ms, c.end_ms)).collect::<Vec<_>>(), [(0, 3500), (10_000, 15_000)]);
        // Overlapping subtitles (never made by `cues_from_words`) are left alone.
        let mut odd = vec![Cue { text: "a".into(), start_ms: 0, end_ms: 2000 }, Cue { text: "b".into(), start_ms: 1000, end_ms: 1100 }];
        hold(&mut odd, MAX_MS);
        assert_eq!(odd.iter().map(|c| (c.start_ms, c.end_ms)).collect::<Vec<_>>(), [(0, 2000), (1000, 2000)]);
    }
}
