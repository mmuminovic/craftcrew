//! Has an agent hit its subscription's usage limit, and until when?
//!
//! The CLIs say so in text that changes between versions, so every known wording is one entry
//! of [`PATTERNS`] and every way a reset time is written is one step of [`reset_time`]. Text no
//! pattern knows is not a limit: it stays an ordinary error.
//!
//! Feed [`detect_limit`] what the CLI reports as a failure (stderr, an error event, the text of
//! a failed result), never the assistant's own text, which may well talk about limits.
//!
//! Wordings, from the CLIs themselves:
//! - Claude Code 2.1: `You've hit your session limit · resets 3pm (Europe/Belgrade)` (also
//!   `weekly`, `Opus`, `Sonnet`, `usage` limit; past 24 h `resets Oct 15, 9am (…)`), `Usage
//!   limit reached · limit resets 3pm`; older: `Claude AI usage limit reached|<unix seconds>`,
//!   `5-hour limit reached ∙ resets 3pm`, `Your limit will reset at 7pm (America/New_York)`.
//! - Codex 0.162: `You've hit your usage limit. … or try again at Oct 14th, 2026 3:05 PM.` (local
//!   time), `You've hit your usage limit for <model>. …`; older: `… try again in 2 days 4 hours
//!   13 minutes.`; from the server: `usage_limit_reached` with `resets_at`; a rate limit with
//!   `try again in …`.
//! - Gemini (`agy`): its docs give no wording, so these follow the Gemini CLI it replaces: `You
//!   have exhausted your capacity on this model. Your quota will reset after 2h30m.` (also
//!   `… your quota …`), `RESOURCE_EXHAUSTED` from the server, `Quota exceeded for …`, a rate limit
//!   with `retry in 45s`.
//!
//! [`LimitTracker`] remembers until when each agent is limited: the reset time when it is known,
//! [`UNKNOWN_RESET_WAIT_MS`] otherwise.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use craftcrew_proto::{AgentEvent, AgentKind};
use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;

/// How long an agent waits when its limit gave no reset time.
pub const UNKNOWN_RESET_WAIT_MS: i64 = 30 * 60 * 1000;

/// How much of the matching line is kept in [`LimitInfo::raw`].
const RAW_MAX_CHARS: usize = 500;

/// One known wording of "the usage limit was reached".
#[derive(Debug, Clone, Copy)]
pub struct LimitPattern {
    /// A name for logs and tests.
    pub name: &'static str,
    /// The agent that writes it; `None`: either.
    pub agent: Option<AgentKind>,
    /// All of these must be in one line (compared in lowercase, `’` read as `'`).
    pub all: &'static [&'static str],
}

/// Every wording CraftCrew knows; add new ones here.
pub const PATTERNS: &[LimitPattern] = &[
    // Claude Code
    LimitPattern { name: "claude-epoch", agent: Some(AgentKind::Claude), all: &["usage limit reached|"] },
    LimitPattern { name: "claude-hit-limit", agent: Some(AgentKind::Claude), all: &["you've hit your", "limit"] },
    LimitPattern { name: "claude-usage-limit-reached", agent: Some(AgentKind::Claude), all: &["usage limit reached"] },
    LimitPattern { name: "claude-5-hour-limit", agent: Some(AgentKind::Claude), all: &["5-hour limit reached"] },
    LimitPattern { name: "claude-limit-reached-resets", agent: Some(AgentKind::Claude), all: &["limit reached", "resets"] },
    LimitPattern { name: "claude-limit-will-reset", agent: Some(AgentKind::Claude), all: &["limit will reset at"] },
    LimitPattern { name: "claude-reached-weekly", agent: Some(AgentKind::Claude), all: &["reached your weekly usage limit"] },
    // Codex
    LimitPattern { name: "codex-hit-usage-limit", agent: Some(AgentKind::Codex), all: &["you've hit your usage limit"] },
    LimitPattern { name: "codex-usage-limit-reached", agent: Some(AgentKind::Codex), all: &["usage_limit_reached"] },
    LimitPattern { name: "codex-rate-limit-try-again", agent: Some(AgentKind::Codex), all: &["rate limit", "try again in"] },
    LimitPattern { name: "codex-rate-limit-resets-at", agent: Some(AgentKind::Codex), all: &["rate_limit", "resets_at"] },
    // Gemini (`agy`)
    LimitPattern { name: "gemini-exhausted-quota", agent: Some(AgentKind::Gemini), all: &["exhausted your", "quota"] },
    LimitPattern { name: "gemini-exhausted-capacity", agent: Some(AgentKind::Gemini), all: &["exhausted your capacity"] },
    LimitPattern { name: "gemini-quota-will-reset", agent: Some(AgentKind::Gemini), all: &["quota will reset"] },
    LimitPattern { name: "gemini-quota-exceeded", agent: Some(AgentKind::Gemini), all: &["quota", "exceeded"] },
    LimitPattern { name: "gemini-resource-exhausted", agent: Some(AgentKind::Gemini), all: &["resource_exhausted"] },
    LimitPattern { name: "gemini-usage-limit", agent: Some(AgentKind::Gemini), all: &["usage limit"] },
    LimitPattern { name: "gemini-rate-limit", agent: Some(AgentKind::Gemini), all: &["rate limit"] },
];

/// A usage limit found in an agent's output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitInfo {
    pub agent: AgentKind,
    /// When the limit resets (unix ms), if the text says.
    pub resets_at_ms: Option<i64>,
    /// The line that said so.
    pub raw: String,
    /// [`LimitPattern::name`] of the wording that matched.
    pub pattern: &'static str,
}

impl LimitInfo {
    /// The event a task reports.
    pub fn event(&self) -> AgentEvent {
        AgentEvent::LimitReached { resets_at_ms: self.resets_at_ms, raw: self.raw.clone() }
    }
}

/// A usage limit in `text`, with the reset time read against the clock and the Mac's time zone.
pub fn detect_limit(agent: AgentKind, text: &str) -> Option<LimitInfo> {
    detect_limit_at(agent, text, Timestamp::now().as_millisecond(), &TimeZone::system())
}

/// [`detect_limit`] at `now_ms`, reading times without a zone in `local`.
pub fn detect_limit_at(agent: AgentKind, text: &str, now_ms: i64, local: &TimeZone) -> Option<LimitInfo> {
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let lower = normalize(line);
        let Some(pattern) = PATTERNS.iter().find(|p| p.agent.is_none_or(|a| a == agent) && p.all.iter().all(|n| lower.contains(n))) else {
            continue;
        };
        // The reset time may follow on the next line (`… limit reached\nresets 3pm`).
        let window = lines.get(i..(i + 2).min(lines.len())).map(|l| l.join("\n")).unwrap_or_default();
        return Some(LimitInfo {
            agent,
            resets_at_ms: reset_time(&normalize(&window), now_ms, local),
            raw: line.trim().chars().take(RAW_MAX_CHARS).collect(),
            pattern: pattern.name,
        });
    }
    None
}

/// Lowercase, with typographic apostrophes and JSON-escaped middle dots made plain.
fn normalize(text: &str) -> String {
    text.to_lowercase().replace(['’', '‘'], "'").replace("\\u00b7", "·").replace("\\u2019", "'")
}

/// The reset time in `text` (normalized), trying each way it is written.
pub fn reset_time(text: &str, now_ms: i64, local: &TimeZone) -> Option<i64> {
    epoch_after(text, "limit reached|")
        .or_else(|| ["\"resets_at\"", "\"resetsat\"", "\"reset_at\"", "resets_at=", "resets_at:"].iter().find_map(|k| epoch_after(text, k)))
        .or_else(|| {
            ["try again in", "resets in", "reset in", "reset after", "retry in", "retry after"]
                .iter()
                .find_map(|k| after(text, k).and_then(parse_duration_ms))
                .map(|d| now_ms.saturating_add(d))
        })
        .or_else(|| {
            ["try again at", "will reset at", "limit resets", "resets at", "resets", "reset at"]
                .iter()
                .find_map(|k| after_all(text, k).find_map(|rest| parse_when(rest, now_ms, local)))
        })
}

/// What follows the first `key` in `text`.
fn after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.find(key).and_then(|i| text.get(i + key.len()..))
}

/// What follows each `key` in `text`.
fn after_all<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    text.match_indices(key).filter_map(move |(i, _)| text.get(i + key.len()..))
}

/// A unix time right after `key` (skipping `:`, spaces, quotes): seconds, or ms when that big.
fn epoch_after(text: &str, key: &str) -> Option<i64> {
    let rest = after(text, key)?.trim_start_matches([':', ' ', '"', '=']);
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let n: i64 = digits.parse().ok()?;
    let ms = if n > 100_000_000_000 { n } else { n.checked_mul(1000)? };
    (ms > 0).then_some(ms)
}

/// `2 days 4 hours 13 minutes`, `1h 30m`, `20s`, `1.5s`, `500ms` at the start of `text`.
fn parse_duration_ms(text: &str) -> Option<i64> {
    let mut total = 0f64;
    let mut found = false;
    let mut rest = text.trim_start();
    loop {
        rest = rest.trim_start_matches([' ', ',']).trim_start_matches("and ").trim_start();
        let number: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        let Ok(value) = number.parse::<f64>() else { break };
        let after_number = rest.get(number.len()..).unwrap_or_default().trim_start();
        let unit: String = after_number.chars().take_while(char::is_ascii_alphabetic).collect();
        let ms = match unit.as_str() {
            "d" | "day" | "days" => 86_400_000.0,
            "h" | "hr" | "hrs" | "hour" | "hours" => 3_600_000.0,
            "m" | "min" | "mins" | "minute" | "minutes" => 60_000.0,
            "s" | "sec" | "secs" | "second" | "seconds" => 1000.0,
            "ms" => 1.0,
            _ => break,
        };
        total += value * ms;
        found = true;
        rest = after_number.get(unit.len()..).unwrap_or_default();
    }
    // Whole milliseconds well inside i64.
    (found && total.is_finite() && total < 1e15).then(|| total.round() as i64)
}

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

/// A clock time, maybe with a date and a zone: `3pm`, `3:30pm`, `15:00`, `oct 15, 9am`,
/// `oct 14th, 2026 3:05 pm`, then `(europe/belgrade)` or `utc`. Without a date it is the next
/// such time after `now_ms`; without a year, the next such date.
fn parse_when(text: &str, now_ms: i64, local: &TimeZone) -> Option<i64> {
    let words: Vec<&str> = text.split_whitespace().take(8).collect();
    let mut i = 0;
    // An optional date: month, day, year.
    let mut date: Option<(Option<i16>, i8, i8)> = None;
    if let Some(month) = words.first().and_then(|w| MONTHS.iter().position(|m| w.starts_with(m))) {
        let day = words.get(1).map(|w| w.trim_end_matches(',')).map(|w| w.trim_end_matches(|c: char| c.is_ascii_alphabetic()))?;
        let day: i8 = day.parse().ok()?;
        i = 2;
        let year = words.get(2).map(|w| w.trim_end_matches(',')).and_then(|w| w.parse::<i16>().ok()).filter(|y| *y > 1970);
        if year.is_some() {
            i = 3;
        }
        date = Some((year, i8::try_from(month + 1).ok()?, day));
    }
    // The time: `3pm`, `3:05pm`, `3:05 pm`, `15:00`.
    let word = words.get(i)?.trim_end_matches(['.', ',', ';']);
    let (clock, mut suffix) = split_suffix(word);
    if suffix.is_none()
        && let Some(next) = words.get(i + 1).map(|w| w.trim_end_matches(['.', ',', ';']))
        && (next == "am" || next == "pm")
    {
        suffix = Some(next == "pm");
        i += 1;
    }
    let (h, m) = match clock.split_once(':') {
        Some((h, m)) => (h.parse::<i8>().ok()?, m.get(..2)?.parse::<i8>().ok()?),
        None if suffix.is_some() => (clock.parse::<i8>().ok()?, 0),
        None => return None,
    };
    let hour = match suffix {
        Some(pm) if (1..=12).contains(&h) => h % 12 + if pm { 12 } else { 0 },
        Some(_) => return None,
        None => h,
    };
    let time = Time::new(hour, m, 0, 0).ok()?;
    // The zone: `(area/city)` or `utc`; the Mac's own otherwise.
    let tz = match words.get(i + 1).map(|w| w.trim_matches(|c: char| c == '(' || c == ')' || c == '.' || c == ',')) {
        Some("utc" | "gmt") => TimeZone::UTC,
        Some(name) if name.contains('/') => zone(name).unwrap_or_else(|| local.clone()),
        _ => local.clone(),
    };

    let now = Timestamp::from_millisecond(now_ms).ok()?.to_zoned(tz.clone());
    let ms_at = |d: Date| d.to_datetime(time).to_zoned(tz.clone()).ok().map(|z| z.timestamp().as_millisecond());
    let slack = 60_000;
    match date {
        None => {
            let today = ms_at(now.date())?;
            if today + slack >= now_ms { Some(today) } else { ms_at(now.date().tomorrow().ok()?) }
        }
        Some((Some(year), month, day)) => ms_at(Date::new(year, month, day).ok()?),
        Some((None, month, day)) => {
            let this_year = ms_at(Date::new(now.year(), month, day).ok()?)?;
            if this_year + 86_400_000 >= now_ms { Some(this_year) } else { ms_at(Date::new(now.year().checked_add(1)?, month, day).ok()?) }
        }
    }
}

/// `3pm` → (`3`, Some(true)), `15:00` → (`15:00`, None).
fn split_suffix(word: &str) -> (&str, Option<bool>) {
    if let Some(clock) = word.strip_suffix("pm") {
        (clock, Some(true))
    } else if let Some(clock) = word.strip_suffix("am") {
        (clock, Some(false))
    } else {
        (word, None)
    }
}

/// An IANA zone by its lowercased name (`europe/belgrade`).
fn zone(lower: &str) -> Option<TimeZone> {
    TimeZone::get(lower).ok().or_else(|| {
        // The database may be case-sensitive: `Europe/Belgrade`, `America/Argentina/Buenos_Aires`.
        let proper: Vec<String> = lower.split('/').map(|part| part.split('_').map(capitalize).collect::<Vec<_>>().join("_")).collect();
        TimeZone::get(&proper.join("/")).ok()
    })
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// Until when each agent is limited (unix ms). Shared by every task of the daemon.
#[derive(Debug, Default)]
pub struct LimitTracker {
    until: Mutex<HashMap<AgentKind, i64>>,
}

impl LimitTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Remember `limit` seen at `now_ms`: limited until its reset time, or for
    /// [`UNKNOWN_RESET_WAIT_MS`] when it has none (or one already past). Returns that time.
    pub fn record_at(&self, limit: &LimitInfo, now_ms: i64) -> i64 {
        let until = limit.resets_at_ms.filter(|t| *t > now_ms).unwrap_or(now_ms.saturating_add(UNKNOWN_RESET_WAIT_MS));
        self.until.lock().unwrap_or_else(PoisonError::into_inner).insert(limit.agent, until);
        until
    }

    pub fn record(&self, limit: &LimitInfo) -> i64 {
        self.record_at(limit, Timestamp::now().as_millisecond())
    }

    /// When `agent`'s limit resets, if it is limited at `now_ms`.
    pub fn limited_until_at(&self, agent: AgentKind, now_ms: i64) -> Option<i64> {
        let mut until = self.until.lock().unwrap_or_else(PoisonError::into_inner);
        match until.get(&agent).copied() {
            Some(t) if t > now_ms => Some(t),
            Some(_) => {
                until.remove(&agent);
                None
            }
            None => None,
        }
    }

    pub fn limited_until(&self, agent: AgentKind) -> Option<i64> {
        self.limited_until_at(agent, Timestamp::now().as_millisecond())
    }

    pub fn is_limited_at(&self, agent: AgentKind, now_ms: i64) -> bool {
        self.limited_until_at(agent, now_ms).is_some()
    }

    /// Whether `agent`'s tasks must wait now.
    pub fn is_limited(&self, agent: AgentKind) -> bool {
        self.is_limited_at(agent, Timestamp::now().as_millisecond())
    }

    /// Forget `agent`'s limit (e.g. a run went through after all).
    pub fn clear(&self, agent: AgentKind) {
        self.until.lock().unwrap_or_else(PoisonError::into_inner).remove(&agent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-10-12 10:00:00 UTC (12:00 in Belgrade, summer time).
    const NOW: i64 = 1_791_799_200_000;
    const HOUR: i64 = 3_600_000;

    fn belgrade() -> TimeZone {
        TimeZone::get("Europe/Belgrade").unwrap()
    }

    fn at(text: &str) -> Option<i64> {
        reset_time(&normalize(text), NOW, &belgrade())
    }

    #[test]
    fn durations() {
        assert_eq!(parse_duration_ms("2 days 4 hours 13 minutes."), Some((2 * 24 + 4) * HOUR + 13 * 60_000));
        assert_eq!(parse_duration_ms("1h 30m"), Some(90 * 60_000));
        assert_eq!(parse_duration_ms("1.5s."), Some(1500));
        assert_eq!(parse_duration_ms("5 minutes and 20 seconds"), Some(320_000));
        assert_eq!(parse_duration_ms("a moment"), None);
    }

    #[test]
    fn clock_times() {
        assert_eq!(at("resets 3pm (Europe/Belgrade)"), Some(NOW + 3 * HOUR));
        assert_eq!(at("resets 3:30pm (Europe/Belgrade)"), Some(NOW + 3 * HOUR + 30 * 60_000));
        // Already past today: tomorrow.
        assert_eq!(at("resets 9am (Europe/Belgrade)"), Some(NOW + 21 * HOUR));
        assert_eq!(at("resets 3pm"), Some(NOW + 3 * HOUR), "the local zone");
        assert_eq!(at("resets 15:00 UTC"), Some(NOW + 5 * HOUR));
        assert_eq!(at("will reset at 12am (Europe/Belgrade)"), Some(NOW + 12 * HOUR), "midnight");
        assert_eq!(at("resets Oct 15, 9am (Europe/Belgrade)"), Some(NOW + 3 * 24 * HOUR - 3 * HOUR));
        assert_eq!(at("try again at Oct 14th, 2026 3:05 PM."), Some(NOW + 2 * 24 * HOUR + 3 * HOUR + 5 * 60_000));
        // Winter time in Belgrade by then: one hour later in UTC than the summer offset gives.
        assert_eq!(at("resets Nov 2, 9am (Europe/Belgrade)"), Some(1_793_577_600_000 + 8 * HOUR));
        assert_eq!(at("resets Jan 3, 9am (Europe/Belgrade)").map(|t| t > NOW + 80 * 24 * HOUR), Some(true), "next year");
        assert_eq!(at("resets 13pm"), None);
        assert_eq!(at("resets soon"), None);
    }

    #[test]
    fn unix_times() {
        assert_eq!(at("Claude AI usage limit reached|1791817200"), Some(1_791_817_200_000));
        assert_eq!(at(r#"{"type":"usage_limit_reached","resets_at":1791817200}"#), Some(1_791_817_200_000));
        assert_eq!(at(r#"{"resetsAt": 1791817200000}"#), Some(1_791_817_200_000));
    }

    #[test]
    fn patterns_are_per_agent() {
        let text = "You've hit your usage limit. Upgrade to Plus to continue using Codex.";
        assert_eq!(detect_limit_at(AgentKind::Codex, text, NOW, &belgrade()).map(|l| l.pattern), Some("codex-hit-usage-limit"));
        // The same words from Claude match Claude's own pattern.
        assert_eq!(detect_limit_at(AgentKind::Claude, text, NOW, &belgrade()).map(|l| l.pattern), Some("claude-hit-limit"));
        assert_eq!(detect_limit_at(AgentKind::Claude, "usage_limit_reached", NOW, &belgrade()), None);
    }

    #[test]
    fn the_reset_time_may_be_on_the_next_line() {
        let l = detect_limit_at(AgentKind::Claude, "5-hour limit reached\n∙ resets 3pm (Europe/Belgrade)", NOW, &belgrade()).unwrap();
        assert_eq!(l.resets_at_ms, Some(NOW + 3 * HOUR));
        assert_eq!(l.raw, "5-hour limit reached");
    }

    #[test]
    fn tracker() {
        let t = LimitTracker::new();
        let info = |resets_at_ms| LimitInfo { agent: AgentKind::Claude, resets_at_ms, raw: String::new(), pattern: "x" };
        assert!(!t.is_limited_at(AgentKind::Claude, NOW));
        assert_eq!(t.record_at(&info(Some(NOW + HOUR)), NOW), NOW + HOUR);
        assert!(t.is_limited_at(AgentKind::Claude, NOW + HOUR - 1));
        assert!(!t.is_limited_at(AgentKind::Codex, NOW), "the other agent goes on");
        assert!(!t.is_limited_at(AgentKind::Claude, NOW + HOUR));
        // No reset time (or one already past): 30 minutes.
        assert_eq!(t.record_at(&info(None), NOW), NOW + UNKNOWN_RESET_WAIT_MS);
        assert_eq!(t.limited_until_at(AgentKind::Claude, NOW + 29 * 60_000), Some(NOW + UNKNOWN_RESET_WAIT_MS));
        assert!(!t.is_limited_at(AgentKind::Claude, NOW + UNKNOWN_RESET_WAIT_MS));
        assert_eq!(t.record_at(&info(Some(NOW - 1)), NOW), NOW + UNKNOWN_RESET_WAIT_MS);
        t.clear(AgentKind::Claude);
        assert!(!t.is_limited_at(AgentKind::Claude, NOW));
    }
}
