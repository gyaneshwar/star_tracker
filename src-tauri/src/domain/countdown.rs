//! Countdown feature: Stages, Ping, auto-restart, and Pause.

use super::{Configuration, CountdownState, Error, Stage, Tracker, timestamp};

/// Tolerance when matching the elapsed fraction against a Stage boundary.
const STAGE_BOUNDARY_TOLERANCE: f64 = 1e-9;

/// In-memory Countdown state owned by [`Tracker`] for the app run.
///
/// A fresh app launch starts with no anchor, so the first `countdown(now)` call
/// establishes the cycle start.
#[derive(Debug, Default)]
pub(super) struct CountdownClock {
    anchor_seconds: Option<i64>,
    paused: Option<PausedCountdown>,
    last_ping_seconds: Option<i64>,
}

#[derive(Debug, Clone, Copy)]
struct PausedCountdown {
    paused_at_seconds: i64,
    remaining_seconds: u64,
    active_stage: usize,
}

impl Tracker {
    /// Returns the countdown state at `now`, firing a Ping and restarting when due.
    ///
    /// # Errors
    /// Returns an error if `now` is not a valid ISO-8601 UTC timestamp, if `now`
    /// precedes the countdown anchor or Pause instant, or if the configuration
    /// cannot be loaded.
    pub fn countdown(&mut self, now: &str) -> Result<CountdownState, Error> {
        let now_seconds = timestamp::parse(now)?;
        let configuration = self.configuration()?;
        self.countdown.evaluate(now_seconds, &configuration)
    }

    /// Pauses the countdown at `now`.
    ///
    /// Calling Pause while the countdown is already paused is an idempotent no-op.
    ///
    /// # Errors
    /// Returns an error if `now` is not a valid ISO-8601 UTC timestamp, if `now`
    /// precedes the countdown anchor or Pause instant, or if the configuration
    /// cannot be loaded.
    pub fn pause_countdown(&mut self, now: &str) -> Result<CountdownState, Error> {
        let now_seconds = timestamp::parse(now)?;
        let configuration = self.configuration()?;
        self.countdown.pause(now_seconds, &configuration)
    }

    /// Resumes a paused countdown at `now`.
    ///
    /// Calling Resume while the countdown is already running is an idempotent no-op.
    ///
    /// # Errors
    /// Returns an error if `now` is not a valid ISO-8601 UTC timestamp, if `now`
    /// precedes the countdown anchor or Pause instant, or if the configuration
    /// cannot be loaded.
    pub fn resume_countdown(&mut self, now: &str) -> Result<CountdownState, Error> {
        let now_seconds = timestamp::parse(now)?;
        let configuration = self.configuration()?;
        self.countdown.resume(now_seconds, &configuration)
    }
}

impl CountdownClock {
    fn evaluate(
        &mut self,
        now_seconds: i64,
        configuration: &Configuration,
    ) -> Result<CountdownState, Error> {
        if let Some(paused) = self.paused {
            if now_seconds < paused.paused_at_seconds {
                return Err(Error::InvalidInput(
                    "now precedes the Pause instant".to_owned(),
                ));
            }
            return self.frozen_state(paused, configuration);
        }
        let anchor = self.anchor_or_start(now_seconds);
        self.advance(now_seconds, anchor, configuration)
    }

    fn pause(
        &mut self,
        now_seconds: i64,
        configuration: &Configuration,
    ) -> Result<CountdownState, Error> {
        if let Some(paused) = self.paused {
            if now_seconds < paused.paused_at_seconds {
                return Err(Error::InvalidInput(
                    "now precedes the Pause instant".to_owned(),
                ));
            }
            return self.frozen_state(paused, configuration);
        }
        let anchor = self.anchor_or_start(now_seconds);
        let running = self.advance(now_seconds, anchor, configuration)?;
        let paused = PausedCountdown {
            paused_at_seconds: now_seconds,
            remaining_seconds: running.remaining_seconds,
            active_stage: running.active_stage,
        };
        self.paused = Some(paused);
        self.frozen_state(paused, configuration)
    }

    fn resume(
        &mut self,
        now_seconds: i64,
        configuration: &Configuration,
    ) -> Result<CountdownState, Error> {
        let Some(paused) = self.paused else {
            let anchor = self.anchor_or_start(now_seconds);
            return self.advance(now_seconds, anchor, configuration);
        };
        if now_seconds < paused.paused_at_seconds {
            return Err(Error::InvalidInput(
                "now precedes the Pause instant".to_owned(),
            ));
        }
        let duration = configuration.countdown_duration_seconds;
        let elapsed_before_pause = duration.saturating_sub(paused.remaining_seconds);
        let elapsed_seconds = to_i64(elapsed_before_pause, "elapsed countdown time")?;
        let Some(anchor) = now_seconds.checked_sub(elapsed_seconds) else {
            return Err(Error::InvalidInput(
                "resumed countdown anchor is out of range".to_owned(),
            ));
        };
        self.anchor_seconds = Some(anchor);
        self.paused = None;
        self.advance(now_seconds, anchor, configuration)
    }

    fn anchor_or_start(&mut self, now_seconds: i64) -> i64 {
        if let Some(anchor) = self.anchor_seconds {
            anchor
        } else {
            self.anchor_seconds = Some(now_seconds);
            now_seconds
        }
    }

    fn advance(
        &mut self,
        now_seconds: i64,
        anchor_seconds: i64,
        configuration: &Configuration,
    ) -> Result<CountdownState, Error> {
        if now_seconds < anchor_seconds {
            return Err(Error::InvalidInput(
                "now precedes the countdown anchor".to_owned(),
            ));
        }
        let duration_seconds = configuration.countdown_duration_seconds;
        let elapsed_seconds = to_u64(now_seconds - anchor_seconds, "elapsed countdown time")?;
        let cycles = elapsed_seconds / duration_seconds;
        let position_seconds = elapsed_seconds % duration_seconds;
        let cycle_start_seconds = if cycles == 0 {
            anchor_seconds
        } else {
            let offset_seconds = to_i64(cycles * duration_seconds, "countdown cycle offset")?;
            let Some(cycle_start) = anchor_seconds.checked_add(offset_seconds) else {
                return Err(Error::InvalidInput(
                    "countdown Ping instant is out of range".to_owned(),
                ));
            };
            self.anchor_seconds = Some(cycle_start);
            self.last_ping_seconds = Some(cycle_start);
            cycle_start
        };
        let duration_i64 = to_i64(duration_seconds, "countdown duration")?;
        let Some(next_ping_seconds) = cycle_start_seconds.checked_add(duration_i64) else {
            return Err(Error::InvalidInput(
                "next Ping instant is out of range".to_owned(),
            ));
        };
        Ok(CountdownState {
            stages: configuration.stages.clone(),
            duration_seconds,
            remaining_seconds: duration_seconds - position_seconds,
            active_stage: stage_index(position_seconds, duration_seconds, &configuration.stages),
            paused: false,
            next_ping_at: Some(timestamp::format(next_ping_seconds)?),
            last_ping_at: self
                .last_ping_seconds
                .map(timestamp::format)
                .transpose()?,
        })
    }

    fn frozen_state(
        &self,
        paused: PausedCountdown,
        configuration: &Configuration,
    ) -> Result<CountdownState, Error> {
        let last_index = configuration.stages.len().saturating_sub(1);
        Ok(CountdownState {
            stages: configuration.stages.clone(),
            duration_seconds: configuration.countdown_duration_seconds,
            remaining_seconds: paused.remaining_seconds,
            active_stage: paused.active_stage.min(last_index),
            paused: true,
            next_ping_at: None,
            last_ping_at: self
                .last_ping_seconds
                .map(timestamp::format)
                .transpose()?,
        })
    }
}

#[allow(
    clippy::cast_precision_loss,
    reason = "countdown positions are small second counts that fit exactly in f64"
)]
fn stage_index(position_seconds: u64, duration_seconds: u64, stages: &[Stage]) -> usize {
    let elapsed_fraction = position_seconds as f64 / duration_seconds as f64;
    let mut cumulative_fraction = 0.0;
    for (index, stage) in stages.iter().enumerate() {
        cumulative_fraction += stage.percentage / 100.0;
        if elapsed_fraction + STAGE_BOUNDARY_TOLERANCE < cumulative_fraction {
            return index;
        }
    }
    stages.len().saturating_sub(1)
}

fn to_u64(value: i64, label: &str) -> Result<u64, Error> {
    u64::try_from(value)
        .map_err(|_error| Error::InvalidInput(format!("{label} {value} is out of range")))
}

fn to_i64(value: u64, label: &str) -> Result<i64, Error> {
    i64::try_from(value)
        .map_err(|_error| Error::InvalidInput(format!("{label} {value} is out of range")))
}
