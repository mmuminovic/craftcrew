//! Shared by the UI tests: the one wait for the window.
//!
//! The UI crate's tests do not use `craftcrew-testkit` (the crate depends on `craftcrew-proto` and
//! `craftcrew-ipc` only), so the scale of the test kit's waits (`craftcrew_testkit::timeout_scale`)
//! is read here again, the same way.

// Not every test file uses every helper.
#![allow(dead_code)]

use std::time::{Duration, Instant};

use craftcrew_ui_egui::CraftCrewApp;
use egui_kittest::Harness;

/// How long the window is waited for, times `CRAFTCREW_TEST_TIMEOUT_SCALE`.
pub const WAIT: Duration = Duration::from_secs(10);

/// `CRAFTCREW_TEST_TIMEOUT_SCALE`: every wait is this many times longer (a loaded or slow machine).
/// 1 when it is not set or is no number; between 0.1 and 100.
pub fn timeout_scale() -> f64 {
    scale_of(std::env::var("CRAFTCREW_TEST_TIMEOUT_SCALE").ok().as_deref())
}

pub fn scale_of(value: Option<&str>) -> f64 {
    value.and_then(|v| v.trim().parse::<f64>().ok()).filter(|s| s.is_finite() && *s > 0.0).map_or(1.0, |s| s.clamp(0.1, 100.0))
}

/// `timeout` times [`timeout_scale`].
pub fn scaled(timeout: Duration) -> Duration {
    timeout.mul_f64(timeout_scale())
}

/// Draw frames until `done` (the answers of the daemon arrive between them), then two more, so
/// what the last answer changed is on the screen. After [`WAIT`] the test fails with `what` and
/// the whole state of the window.
pub fn until(h: &mut Harness<'static, CraftCrewApp>, what: &str, done: impl Fn(&CraftCrewApp) -> bool) {
    until_settled(h, what, 2, done);
}

/// [`until`] with `frames` more frames after `done`, for a screen that needs another number to
/// settle.
pub fn until_settled(h: &mut Harness<'static, CraftCrewApp>, what: &str, frames: usize, done: impl Fn(&CraftCrewApp) -> bool) {
    let limit = scaled(WAIT);
    let started = Instant::now();
    loop {
        h.step();
        if done(h.state()) {
            h.run_steps(frames);
            return;
        }
        assert!(started.elapsed() < limit, "{what}: not after {:.0} s\n{:#?}", limit.as_secs_f64(), h.state().state);
        std::thread::sleep(Duration::from_millis(10));
    }
}
