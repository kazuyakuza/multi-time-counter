//! Repaint-predicate tests for `AppState::has_running_timers` (separate file:
//! `app_state_tests.rs` is at its 200-line limit; compiled via `#[path]`).

use rusqlite::Connection;

use super::*;
use crate::domain::{OffsetSegments, TimerAction};
use crate::persistence::TimerTransition;

fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

fn sources(repository: TimerRepository) -> AppStateSources {
    AppStateSources {
        repository,
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}

fn zero_segments() -> OffsetSegments {
    OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    }
}

#[test]
fn empty_state_reports_no_running_timers() {
    let state = AppState::new(sources(in_memory_repository())).unwrap();
    assert!(!state.has_running_timers());
}

#[test]
fn created_timer_is_reported_running() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    assert!(state.has_running_timers());
}

#[test]
fn paused_timers_are_not_reported_running() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at: UnixSeconds::new(1_700_000_100),
        })
        .unwrap();
    assert_eq!(state.paused_timers().len(), 1);
    assert!(!state.has_running_timers());
}

#[test]
fn stopped_timers_are_not_reported_running() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_010), zero_segments())
        .unwrap();
    let first_id = state.running_timers()[0].id();
    let second_id = state.running_timers()[1].id();
    state
        .apply(TimerTransition {
            timer_id: first_id,
            action: TimerAction::Stop,
            at: UnixSeconds::new(1_700_000_100),
        })
        .unwrap();
    state
        .apply(TimerTransition {
            timer_id: second_id,
            action: TimerAction::Stop,
            at: UnixSeconds::new(1_700_000_110),
        })
        .unwrap();
    assert_eq!(state.stopped_timers().len(), 2);
    assert!(!state.has_running_timers());
}
