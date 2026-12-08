//! The shared wait of the UI tests (`common::until`): its time limit follows
//! `CRAFTCREW_TEST_TIMEOUT_SCALE`.

mod common;

use std::time::Duration;

#[test]
fn the_scale_is_a_positive_number_within_bounds() {
    assert_eq!(common::scale_of(None), 1.0);
    assert_eq!((common::scale_of(Some("3")), common::scale_of(Some(" 2.5 "))), (3.0, 2.5));
    for bad in ["", "fast", "0", "-2", "NaN", "inf"] {
        assert_eq!(common::scale_of(Some(bad)), 1.0, "{bad:?}");
    }
    assert_eq!((common::scale_of(Some("0.001")), common::scale_of(Some("5000"))), (0.1, 100.0));
}

#[test]
fn the_wait_is_ten_seconds_times_the_scale() {
    assert_eq!(common::WAIT, Duration::from_secs(10));
    assert_eq!(common::scaled(common::WAIT), common::WAIT.mul_f64(common::timeout_scale()));
}
