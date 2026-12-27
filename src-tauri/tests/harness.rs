//! Smoke test proving the shared `TestHarness` builds isolated `Tracker`s.

mod common;

use common::TestHarness;

#[test]
fn harness_constructs_fresh_isolated_trackers() {
    let first = TestHarness::new();
    let second = TestHarness::new();

    assert_ne!(
        std::ptr::from_ref(&first.tracker),
        std::ptr::from_ref(&second.tracker)
    );
}
