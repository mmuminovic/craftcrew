//! Waiting in tests, and the real CLIs a test may be allowed to start.

use std::path::PathBuf;
use std::time::{Duration, Instant};

/// `CRAFTCREW_TEST_TIMEOUT_SCALE`: every wait of a test is this many times longer (a loaded or
/// slow machine: `CRAFTCREW_TEST_TIMEOUT_SCALE=3 cargo test`). 1 when it is not set or is no
/// number; between 0.1 and 100.
pub fn timeout_scale() -> f64 {
    scale_of(std::env::var("CRAFTCREW_TEST_TIMEOUT_SCALE").ok().as_deref())
}

pub(crate) fn scale_of(value: Option<&str>) -> f64 {
    value.and_then(|v| v.trim().parse::<f64>().ok()).filter(|s| s.is_finite() && *s > 0.0).map_or(1.0, |s| s.clamp(0.1, 100.0))
}

/// `timeout` times [`timeout_scale`].
pub fn scaled(timeout: Duration) -> Duration {
    timeout.mul_f64(timeout_scale())
}

/// Wait until `done`, looking every 10 ms, for at most `timeout` (times [`timeout_scale`]);
/// panics with `what` when it does not come.
pub fn wait_until(what: &str, timeout: Duration, mut done: impl FnMut() -> bool) {
    let limit = scaled(timeout);
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < limit, "{what}: not after {:.1} s", limit.as_secs_f64());
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The installed `name` (`claude`, `codex`, `agy`) for a test that checks the real CLI, and only
/// when the user asked for such tests with `CRAFTCREW_TEST_REAL_CLI=1`. Without it `None`, and a
/// line saying so: a plain `cargo test` never starts an installed agent CLI (they run with the
/// user's sign-in and reach the network even without a prompt). With it, `None` also when the
/// program is not on `PATH`.
pub fn real_cli(name: &str) -> Option<PathBuf> {
    if !real_cli_asked(std::env::var("CRAFTCREW_TEST_REAL_CLI").ok().as_deref()) {
        eprintln!("the installed {name} is not started: this check runs only with CRAFTCREW_TEST_REAL_CLI=1");
        return None;
    }
    let found = std::env::split_paths(&std::env::var_os("PATH")?).map(|dir| dir.join(name)).find(|p| p.is_file());
    if found.is_none() {
        eprintln!("{name} is not on PATH: check skipped");
    }
    found
}

pub(crate) fn real_cli_asked(value: Option<&str>) -> bool {
    matches!(value.map(str::trim), Some("1" | "true" | "yes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_is_a_positive_number_within_bounds() {
        assert_eq!(scale_of(None), 1.0);
        assert_eq!(scale_of(Some("3")), 3.0);
        assert_eq!(scale_of(Some(" 2.5 ")), 2.5);
        for bad in ["", "fast", "0", "-2", "NaN", "inf"] {
            assert_eq!(scale_of(Some(bad)), 1.0, "{bad:?}");
        }
        assert_eq!((scale_of(Some("0.001")), scale_of(Some("5000"))), (0.1, 100.0));
    }

    #[test]
    fn waiting_ends_when_the_thing_is_there() {
        let mut looks = 0;
        wait_until("three looks", Duration::from_secs(5), || {
            looks += 1;
            looks == 3
        });
        assert_eq!(looks, 3);
    }

    #[test]
    #[should_panic(expected = "the moon: not after")]
    fn waiting_gives_up_with_what_it_waited_for() {
        wait_until("the moon", Duration::from_millis(30), || false);
    }

    #[test]
    fn real_clis_only_when_asked_for() {
        assert!(real_cli_asked(Some("1")) && real_cli_asked(Some("true")) && real_cli_asked(Some(" yes ")));
        for no in [None, Some(""), Some("0"), Some("no"), Some("false")] {
            assert!(!real_cli_asked(no), "{no:?}");
        }
        // This test run did not ask (the whole suite runs without it): nothing is found, whatever is installed.
        if !real_cli_asked(std::env::var("CRAFTCREW_TEST_REAL_CLI").ok().as_deref()) {
            assert_eq!(real_cli("sh"), None);
        }
    }
}
