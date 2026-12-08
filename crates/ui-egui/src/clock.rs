//! The window's clock: every moment on screen is in the computer's own time zone, written one way
//! (`18:34` within a day, `12 Oct 18:34` on its own), with the UTC time on hover where a record's
//! exact moment matters (the audit log). Days are calendar days of that zone, so "Today" starts
//! at the local midnight.

use jiff::Timestamp;
use jiff::tz::{Offset, TimeZone};

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The time zone the window shows its times in: the system's, or a fixed one in tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clock {
    zone: TimeZone,
}

impl Default for Clock {
    fn default() -> Self {
        Self::system()
    }
}

impl Clock {
    /// The computer's time zone (UTC when it cannot be read).
    pub fn system() -> Self {
        Self { zone: TimeZone::system() }
    }

    /// `hours` ahead of UTC, the whole year (tests).
    pub fn fixed(hours: i8) -> Self {
        Self { zone: Offset::from_hours(hours).map_or(TimeZone::UTC, TimeZone::fixed) }
    }

    /// How far ahead of UTC the zone is at unix ms `ms`, in seconds.
    fn offset(&self, ms: i64) -> i64 {
        Timestamp::from_millisecond(ms).map_or(0, |t| i64::from(self.zone.to_offset(t).seconds()))
    }

    /// The seconds since 1970 as a wall clock in the zone reads them.
    fn local(&self, ms: i64) -> i64 {
        ms.div_euclid(1000) + self.offset(ms)
    }

    /// The calendar day of `ms` in the zone, as a count of days since 1970-01-01.
    pub fn day(&self, ms: i64) -> i64 {
        self.local(ms).div_euclid(86_400)
    }

    /// `18:34`.
    pub fn time(&self, ms: i64) -> String {
        let rest = self.local(ms).rem_euclid(86_400);
        format!("{:02}:{:02}", rest / 3600, (rest % 3600) / 60)
    }

    /// `12 Oct 18:34`.
    pub fn short(&self, ms: i64) -> String {
        let (_, month, day) = civil(self.day(ms));
        format!("{day} {} {}", month_name(month), self.time(ms))
    }

    /// `2026-10-12 20:34 (UTC+2)`: the whole moment, with the zone it is read in.
    pub fn full(&self, ms: i64) -> String {
        let (year, month, day) = civil(self.day(ms));
        format!("{year:04}-{month:02}-{day:02} {} ({})", self.time(ms), self.zone_label(ms))
    }

    /// `UTC+2`, `UTC-3:30`, `UTC`.
    pub fn zone_label(&self, ms: i64) -> String {
        let offset = self.offset(ms);
        let (hours, minutes) = (offset.abs() / 3600, (offset.abs() % 3600) / 60);
        let sign = if offset < 0 { '-' } else { '+' };
        match (offset, minutes) {
            (0, _) => "UTC".to_owned(),
            (_, 0) => format!("UTC{sign}{hours}"),
            _ => format!("UTC{sign}{hours}:{minutes:02}"),
        }
    }

    /// What a time on screen says on hover: the whole local moment, then the same in UTC.
    pub fn hover(&self, ms: i64) -> String {
        format!("{}\n{}", self.full(ms), utc(ms))
    }
}

/// Unix ms now.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// `(year, month, day)` of a count of days since 1970-01-01 (Howard Hinnant's algorithm).
pub fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

fn month_name(month: i64) -> &'static str {
    usize::try_from(month - 1).ok().and_then(|m| MONTHS.get(m)).copied().unwrap_or("?")
}

/// `2026-10-12 18:34 UTC` for unix ms.
pub fn utc(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (year, month, day) = civil(days);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02} UTC", rest / 3600, (rest % 3600) / 60)
}

/// `12 Oct 2026`, with "Today · " or "Yesterday · " in front when it is (`day` and `today` are
/// days of the same [`Clock`]).
pub fn day_label(day: i64, today: i64) -> String {
    let (year, month, d) = civil(day);
    let date = format!("{d} {} {year}", month_name(month));
    match today - day {
        0 => format!("Today · {date}"),
        1 => format!("Yesterday · {date}"),
        _ => date,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-10-12 18:34:11 UTC.
    const MOMENT: i64 = 1_791_830_051_000;

    #[test]
    fn utc_dates() {
        assert_eq!(utc(0), "1970-01-01 00:00 UTC");
        assert_eq!(utc(MOMENT), "2026-10-12 18:34 UTC");
        assert_eq!(utc(951_782_400_000), "2000-02-29 00:00 UTC");
        let day = Clock::fixed(0).day(MOMENT);
        assert_eq!(day_label(day, day), "Today · 12 Oct 2026");
        assert_eq!(day_label(day, day + 1), "Yesterday · 12 Oct 2026");
        assert_eq!(day_label(day, day + 5), "12 Oct 2026");
    }

    #[test]
    fn a_moment_reads_in_the_zone_of_the_clock() {
        let (utc_clock, sarajevo, new_york, tokyo) = (Clock::fixed(0), Clock::fixed(2), Clock::fixed(-4), Clock::fixed(9));
        assert_eq!(
            (utc_clock.time(MOMENT), sarajevo.time(MOMENT), new_york.time(MOMENT), tokyo.time(MOMENT)),
            ("18:34".into(), "20:34".into(), "14:34".into(), "03:34".into())
        );
        // The day changes where the local midnight is, not UTC's.
        assert_eq!(tokyo.day(MOMENT), utc_clock.day(MOMENT) + 1);
        assert_eq!(tokyo.short(MOMENT), "13 Oct 03:34");
        assert_eq!(sarajevo.short(MOMENT), "12 Oct 20:34");
        assert_eq!(sarajevo.full(MOMENT), "2026-10-12 20:34 (UTC+2)");
        assert_eq!(new_york.full(MOMENT), "2026-10-12 14:34 (UTC-4)");
        assert_eq!(utc_clock.zone_label(MOMENT), "UTC");
        assert_eq!(sarajevo.hover(MOMENT), "2026-10-12 20:34 (UTC+2)\n2026-10-12 18:34 UTC");
        // 00:44 local on the 13th is "today" there, though UTC is still on the 12th (22:44).
        let late = MOMENT + (4 * 3600 + 10 * 60) * 1000;
        assert_eq!((utc(late), sarajevo.time(late)), ("2026-10-12 22:44 UTC".into(), "00:44".into()));
        assert_eq!(day_label(sarajevo.day(late), sarajevo.day(late)), "Today · 13 Oct 2026");
        // Before 1970 and an hour that is not whole.
        assert_eq!(Clock::fixed(-1).time(0), "23:00");
        assert_eq!(Clock::fixed(-1).day(0), -1);
    }

    #[test]
    fn the_system_zone_is_read() {
        // Whatever it is here, it is a real offset (under a day) and the same moment both ways.
        let clock = Clock::system();
        assert!(clock.offset(MOMENT).abs() < 86_400);
        assert_eq!(clock.local(MOMENT) - clock.offset(MOMENT), MOMENT / 1000);
    }
}
