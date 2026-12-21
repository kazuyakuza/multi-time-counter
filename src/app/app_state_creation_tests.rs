//! Rated-creation AppState integration tests (Task 3 R16.3): real in-memory
//! SQLite via the shared fixtures; no egui context, no injected wall clock.

use super::test_helpers;
use super::AppState;
use crate::app::timer_creation::TimerCreation;
use crate::domain::UnixSeconds;

#[test]
fn create_rated_timer_persists_rate_and_reloads() {
    let mut state =
        AppState::new(test_helpers::sources(test_helpers::in_memory_repository())).unwrap();
    state
        .create_rated_timer(
            UnixSeconds::new(1_000),
            TimerCreation {
                initial_segments: test_helpers::zero_segments(),
                hourly_rate: Some(25.0),
            },
        )
        .unwrap();
    let rate = state.running_timers()[0].timer().hourly_rate().unwrap();
    assert_eq!(rate.amount(), 25.0);
    let restarted = test_helpers::restart(state);
    let reloaded = restarted.running_timers()[0].timer().hourly_rate().unwrap();
    assert_eq!(reloaded.amount(), 25.0);
}

#[test]
fn create_rated_timer_without_rate_stores_none() {
    let mut state =
        AppState::new(test_helpers::sources(test_helpers::in_memory_repository())).unwrap();
    state
        .create_rated_timer(
            UnixSeconds::new(1_000),
            TimerCreation {
                initial_segments: test_helpers::zero_segments(),
                hourly_rate: None,
            },
        )
        .unwrap();
    assert!(state.running_timers()[0].timer().hourly_rate().is_none());
}

#[test]
fn create_rated_timer_rejects_an_invalid_rate_and_creates_nothing() {
    let mut state =
        AppState::new(test_helpers::sources(test_helpers::in_memory_repository())).unwrap();
    let outcome = state.create_rated_timer(
        UnixSeconds::new(1_000),
        TimerCreation {
            initial_segments: test_helpers::zero_segments(),
            hourly_rate: Some(-1.0),
        },
    );
    assert!(outcome.is_err());
    assert!(state.running_timers().is_empty());
    assert!(state.paused_timers().is_empty());
    assert!(state.stopped_timers().is_empty());
}

#[test]
fn legacy_create_timer_still_stores_none() {
    let mut state =
        AppState::new(test_helpers::sources(test_helpers::in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_000), test_helpers::zero_segments())
        .unwrap();
    assert!(state.running_timers()[0].timer().hourly_rate().is_none());
}
