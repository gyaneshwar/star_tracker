//! Behavioural tests for the `configuration` and `update_configuration` seam functions.

mod common;

use common::TestHarness;
use star_tracker_lib::domain::{Configuration, Error, Shape, Sizes, Stage};

fn stage(color: &str, percentage: f64) -> Stage {
    Stage {
        color: color.to_owned(),
        percentage,
    }
}

#[test]
fn defaults_match_seeded_configuration() {
    let harness = TestHarness::new();

    let configuration = harness.tracker.configuration().unwrap();

    assert_eq!(configuration.countdown_duration_seconds, 3600);
    assert_eq!(configuration.ideal_timeout_seconds, 5);
    assert_eq!(configuration.shape, Shape::Square);
    assert_eq!(
        configuration.sizes,
        Sizes {
            small: 80,
            regular: 128,
            expanded: 256
        }
    );
    assert_eq!(
        configuration.categorization_keywords,
        vec!["MEETING", "JIRA", "DEBUG"]
    );
    let colors: Vec<&str> = configuration
        .stages
        .iter()
        .map(|stage| stage.color.as_str())
        .collect();
    assert_eq!(colors, vec!["#4CAF50", "#FFEB3B", "#FF9800", "#F44336"]);
    let percentages: Vec<f64> = configuration
        .stages
        .iter()
        .map(|stage| stage.percentage)
        .collect();
    assert_eq!(percentages, vec![25.0, 25.0, 25.0, 25.0]);
}

#[test]
fn update_configuration_persists_every_field() {
    let mut harness = TestHarness::new();
    let updated = Configuration {
        stages: vec![
            stage("#111111", 33.33),
            stage("#222222", 33.33),
            stage("#333333", 33.34),
        ],
        categorization_keywords: vec!["MEETING".to_owned(), "REVIEW".to_owned()],
        ideal_timeout_seconds: 10,
        shape: Shape::Circle,
        sizes: Sizes {
            small: 64,
            regular: 120,
            expanded: 240,
        },
        countdown_duration_seconds: 1800,
    };

    let stored = harness.tracker.update_configuration(updated.clone()).unwrap();

    assert_eq!(stored, updated);
    assert_eq!(harness.tracker.configuration().unwrap(), updated);
}

#[test]
fn update_configuration_rejects_invalid_stages_and_duration() {
    let mut harness = TestHarness::new();
    let defaults = harness.tracker.configuration().unwrap();
    let invalid_cases = [
        Configuration {
            stages: vec![],
            ..defaults.clone()
        },
        Configuration {
            stages: vec![stage("#4CAF50", 50.0), stage("#F44336", 40.0)],
            ..defaults.clone()
        },
        Configuration {
            stages: vec![stage("#4CAF50", 100.000_002)],
            ..defaults.clone()
        },
        Configuration {
            stages: vec![stage("#4CAF50", 0.0), stage("#F44336", 100.0)],
            ..defaults.clone()
        },
        Configuration {
            stages: vec![stage("#4CAF50", -10.0), stage("#F44336", 110.0)],
            ..defaults.clone()
        },
        Configuration {
            stages: vec![stage("#4CAF50", f64::NAN), stage("#F44336", 100.0)],
            ..defaults.clone()
        },
        Configuration {
            stages: vec![stage("   ", 100.0)],
            ..defaults.clone()
        },
        Configuration {
            countdown_duration_seconds: 0,
            ..defaults.clone()
        },
    ];

    for invalid in invalid_cases {
        let result = harness.tracker.update_configuration(invalid);

        assert!(
            matches!(result, Err(Error::InvalidInput(_))),
            "expected InvalidInput, got {result:?}"
        );
    }
    assert_eq!(harness.tracker.configuration().unwrap(), defaults);
}

#[test]
fn update_configuration_accepts_percentages_within_sum_tolerance() {
    let mut harness = TestHarness::new();
    let defaults = harness.tracker.configuration().unwrap();
    let valid = Configuration {
        stages: vec![
            stage("#111111", 50.000_000_5),
            stage("#222222", 49.999_999_5),
        ],
        ..defaults
    };

    let stored = harness.tracker.update_configuration(valid.clone()).unwrap();

    assert_eq!(stored, valid);
    assert_eq!(harness.tracker.configuration().unwrap(), valid);
}
