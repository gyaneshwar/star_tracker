//! Behavioural tests for the Countdown seam: Stages, Ping, auto-restart, and Pause.

mod common;

use common::TestHarness;
use star_tracker_lib::domain::{Error, Stage};

const START: &str = "2026-01-01T00:00:00Z";

fn assert_invalid_input<T: std::fmt::Debug>(result: Result<T, Error>) {
    match result {
        Err(Error::InvalidInput(_)) => {}
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

fn stage(color: &str, percentage: f64) -> Stage {
    Stage {
        color: color.to_owned(),
        percentage,
    }
}

#[test]
fn defaults_to_sixty_minutes_and_four_equal_stages() {
    let mut harness = TestHarness::new();

    let state = harness.tracker.countdown(START).unwrap();

    assert_eq!(state.duration_seconds, 3600);
    assert_eq!(state.remaining_seconds, 3600);
    assert_eq!(state.active_stage, 0);
    assert!(!state.paused);
    assert_eq!(state.next_ping_at.as_deref(), Some("2026-01-01T01:00:00Z"));
    assert!(state.last_ping_at.is_none());
    let colors: Vec<&str> = state
        .stages
        .iter()
        .map(|stage| stage.color.as_str())
        .collect();
    assert_eq!(colors, vec!["#4CAF50", "#FFEB3B", "#FF9800", "#F44336"]);
    assert!(
        state
            .stages
            .iter()
            .all(|stage| (stage.percentage - 25.0).abs() < f64::EPSILON)
    );
    let total: f64 = state.stages.iter().map(|stage| stage.percentage).sum();
    assert!((total - 100.0).abs() < 1e-9);
}

#[test]
fn stages_advance_in_order_at_percentage_boundaries() {
    let mut harness = TestHarness::new();
    harness.tracker.countdown(START).unwrap();
    let checks = [
        ("2026-01-01T00:14:59Z", 0, 2701),
        ("2026-01-01T00:15:00Z", 1, 2700),
        ("2026-01-01T00:29:59Z", 1, 1801),
        ("2026-01-01T00:30:00Z", 2, 1800),
        ("2026-01-01T00:44:59Z", 2, 901),
        ("2026-01-01T00:45:00Z", 3, 900),
        ("2026-01-01T00:59:59Z", 3, 1),
    ];

    for (now, expected_stage, expected_remaining) in checks {
        let state = harness.tracker.countdown(now).unwrap();

        assert_eq!(state.active_stage, expected_stage, "at {now}");
        assert_eq!(state.remaining_seconds, expected_remaining, "at {now}");
        assert_eq!(
            state.next_ping_at.as_deref(),
            Some("2026-01-01T01:00:00Z"),
            "at {now}"
        );
    }
}

#[test]
fn ping_fires_at_zero_and_countdown_auto_restarts() {
    let mut harness = TestHarness::new();
    harness.tracker.countdown(START).unwrap();

    let before = harness.tracker.countdown("2026-01-01T00:59:59Z").unwrap();
    assert!(before.last_ping_at.is_none());
    assert_eq!(before.remaining_seconds, 1);

    let pinged = harness.tracker.countdown("2026-01-01T01:00:00Z").unwrap();
    assert_eq!(pinged.last_ping_at.as_deref(), Some("2026-01-01T01:00:00Z"));
    assert_eq!(pinged.remaining_seconds, 3600);
    assert_eq!(pinged.active_stage, 0);
    assert!(!pinged.paused);
    assert_eq!(pinged.next_ping_at.as_deref(), Some("2026-01-01T02:00:00Z"));

    let after = harness.tracker.countdown("2026-01-01T01:15:00Z").unwrap();
    assert_eq!(after.last_ping_at.as_deref(), Some("2026-01-01T01:00:00Z"));
    assert_eq!(after.remaining_seconds, 2700);
    assert_eq!(after.active_stage, 1);

    let second = harness.tracker.countdown("2026-01-01T02:00:00Z").unwrap();
    assert_eq!(second.last_ping_at.as_deref(), Some("2026-01-01T02:00:00Z"));
    assert_eq!(second.remaining_seconds, 3600);
    assert_eq!(second.active_stage, 0);
    assert_eq!(second.next_ping_at.as_deref(), Some("2026-01-01T03:00:00Z"));
}

#[test]
fn missed_pings_catch_up_to_the_latest_boundary() {
    let mut harness = TestHarness::new();
    harness.tracker.countdown(START).unwrap();

    let state = harness.tracker.countdown("2026-01-01T03:10:00Z").unwrap();
    assert_eq!(state.last_ping_at.as_deref(), Some("2026-01-01T03:00:00Z"));
    assert_eq!(state.remaining_seconds, 3000);
    assert_eq!(state.active_stage, 0);
    assert_eq!(state.next_ping_at.as_deref(), Some("2026-01-01T04:00:00Z"));

    let exact = harness.tracker.countdown("2026-01-01T06:00:00Z").unwrap();
    assert_eq!(exact.last_ping_at.as_deref(), Some("2026-01-01T06:00:00Z"));
    assert_eq!(exact.remaining_seconds, 3600);
    assert_eq!(exact.next_ping_at.as_deref(), Some("2026-01-01T07:00:00Z"));
}

#[test]
fn pause_freezes_the_countdown_and_resume_continues_it() {
    let mut harness = TestHarness::new();
    harness.tracker.countdown(START).unwrap();

    let paused = harness
        .tracker
        .pause_countdown("2026-01-01T00:10:00Z")
        .unwrap();
    assert!(paused.paused);
    assert_eq!(paused.remaining_seconds, 3000);
    assert_eq!(paused.active_stage, 0);
    assert!(paused.next_ping_at.is_none());
    assert!(paused.last_ping_at.is_none());

    let frozen = harness.tracker.countdown("2026-01-01T02:40:00Z").unwrap();
    assert!(frozen.paused);
    assert_eq!(frozen.remaining_seconds, 3000);
    assert_eq!(frozen.active_stage, 0);
    assert!(frozen.next_ping_at.is_none());
    assert!(frozen.last_ping_at.is_none());

    let resumed = harness
        .tracker
        .resume_countdown("2026-01-01T02:40:00Z")
        .unwrap();
    assert!(!resumed.paused);
    assert_eq!(resumed.remaining_seconds, 3000);
    assert_eq!(resumed.active_stage, 0);
    assert_eq!(resumed.next_ping_at.as_deref(), Some("2026-01-01T03:30:00Z"));

    let later = harness.tracker.countdown("2026-01-01T03:00:00Z").unwrap();
    assert_eq!(later.remaining_seconds, 1800);
    assert_eq!(later.active_stage, 2);

    let pinged = harness.tracker.countdown("2026-01-01T03:30:00Z").unwrap();
    assert_eq!(pinged.last_ping_at.as_deref(), Some("2026-01-01T03:30:00Z"));
    assert_eq!(pinged.remaining_seconds, 3600);
    assert_eq!(pinged.next_ping_at.as_deref(), Some("2026-01-01T04:30:00Z"));
}

#[test]
fn pause_before_first_countdown_starts_with_full_duration() {
    let mut harness = TestHarness::new();

    let paused = harness.tracker.pause_countdown(START).unwrap();
    assert!(paused.paused);
    assert_eq!(paused.remaining_seconds, 3600);
    assert_eq!(paused.active_stage, 0);
    assert!(paused.next_ping_at.is_none());

    let frozen = harness.tracker.countdown("2026-01-01T01:00:00Z").unwrap();
    assert!(frozen.paused);
    assert_eq!(frozen.remaining_seconds, 3600);
    assert!(frozen.last_ping_at.is_none());

    let resumed = harness
        .tracker
        .resume_countdown("2026-01-01T01:00:00Z")
        .unwrap();
    assert!(!resumed.paused);
    assert_eq!(resumed.remaining_seconds, 3600);
    assert_eq!(resumed.next_ping_at.as_deref(), Some("2026-01-01T02:00:00Z"));

    let state = harness.tracker.countdown("2026-01-01T01:15:00Z").unwrap();
    assert_eq!(state.remaining_seconds, 2700);
    assert_eq!(state.active_stage, 1);
}

#[test]
fn pause_and_resume_are_idempotent_toggles() {
    let mut harness = TestHarness::new();
    harness.tracker.countdown(START).unwrap();

    let first_pause = harness
        .tracker
        .pause_countdown("2026-01-01T00:20:00Z")
        .unwrap();
    assert_eq!(first_pause.remaining_seconds, 2400);

    let second_pause = harness
        .tracker
        .pause_countdown("2026-01-01T00:30:00Z")
        .unwrap();
    assert!(second_pause.paused);
    assert_eq!(second_pause.remaining_seconds, 2400);

    let first_resume = harness
        .tracker
        .resume_countdown("2026-01-01T01:00:00Z")
        .unwrap();
    assert!(!first_resume.paused);
    assert_eq!(first_resume.remaining_seconds, 2400);
    assert_eq!(first_resume.next_ping_at.as_deref(), Some("2026-01-01T01:40:00Z"));

    let second_resume = harness
        .tracker
        .resume_countdown("2026-01-01T01:10:00Z")
        .unwrap();
    assert!(!second_resume.paused);
    assert_eq!(second_resume.remaining_seconds, 1800);
    assert_eq!(second_resume.next_ping_at.as_deref(), Some("2026-01-01T01:40:00Z"));
}

#[test]
fn countdown_uses_configured_duration_and_stages() {
    let mut harness = TestHarness::new();
    let mut configuration = harness.tracker.configuration().unwrap();
    configuration.countdown_duration_seconds = 600;
    configuration.stages = vec![
        stage("#111111", 20.0),
        stage("#222222", 30.0),
        stage("#333333", 50.0),
    ];
    harness.tracker.update_configuration(configuration).unwrap();

    let start = harness.tracker.countdown(START).unwrap();
    assert_eq!(start.duration_seconds, 600);
    assert_eq!(start.remaining_seconds, 600);
    assert_eq!(start.stages.len(), 3);
    assert_eq!(start.next_ping_at.as_deref(), Some("2026-01-01T00:10:00Z"));

    let stage_one = harness.tracker.countdown("2026-01-01T00:02:00Z").unwrap();
    assert_eq!(stage_one.active_stage, 1);
    assert_eq!(stage_one.remaining_seconds, 480);

    let stage_two = harness.tracker.countdown("2026-01-01T00:05:00Z").unwrap();
    assert_eq!(stage_two.active_stage, 2);
    assert_eq!(stage_two.remaining_seconds, 300);

    let pinged = harness.tracker.countdown("2026-01-01T00:10:00Z").unwrap();
    assert_eq!(pinged.last_ping_at.as_deref(), Some("2026-01-01T00:10:00Z"));
    assert_eq!(pinged.remaining_seconds, 600);
    assert_eq!(pinged.next_ping_at.as_deref(), Some("2026-01-01T00:20:00Z"));
}

#[test]
fn configuration_changes_apply_without_resetting_the_anchor() {
    let mut harness = TestHarness::new();
    harness.tracker.countdown(START).unwrap();
    let before = harness.tracker.countdown("2026-01-01T00:10:00Z").unwrap();
    assert_eq!(before.remaining_seconds, 3000);

    let mut configuration = harness.tracker.configuration().unwrap();
    configuration.countdown_duration_seconds = 1800;
    configuration.stages = vec![stage("#AAAAAA", 50.0), stage("#BBBBBB", 50.0)];
    harness.tracker.update_configuration(configuration).unwrap();

    let after = harness.tracker.countdown("2026-01-01T00:10:00Z").unwrap();
    assert_eq!(after.duration_seconds, 1800);
    assert_eq!(after.remaining_seconds, 1200);
    assert_eq!(after.active_stage, 0);
    assert_eq!(after.next_ping_at.as_deref(), Some("2026-01-01T00:30:00Z"));
}

#[test]
fn invalid_timestamps_and_backwards_time_are_rejected() {
    let mut harness = TestHarness::new();

    assert_invalid_input(harness.tracker.countdown("not-a-timestamp"));

    harness.tracker.countdown(START).unwrap();
    assert_invalid_input(harness.tracker.countdown("2025-12-31T23:59:59Z"));
    assert_invalid_input(
        harness
            .tracker
            .pause_countdown("2025-12-31T23:59:59Z"),
    );

    harness
        .tracker
        .pause_countdown("2026-01-01T00:10:00Z")
        .unwrap();
    assert_invalid_input(harness.tracker.countdown("2026-01-01T00:09:59Z"));
    assert_invalid_input(
        harness
            .tracker
            .resume_countdown("2026-01-01T00:09:59Z"),
    );
}
