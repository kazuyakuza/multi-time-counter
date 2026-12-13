//! `AppState` tests (moved out of `app_state.rs` for the 200-line rule; compiled via `#[path]`).

use std::path::Path;

use rusqlite::Connection;

use super::*;
use crate::domain::{
    DomainError, InitialOffset, OffsetSegments, Timer, TimerAction, TimerStartRequest, TimerState,
    UnixSeconds,
};
use crate::persistence::{TimerTransition, TimerUpdateError};

fn start_request() -> TimerStartRequest {
    TimerStartRequest {
        name: None,
        comment: None,
        timezone: "Europe/Lisbon".to_string(),
        hourly_rate: None,
        initial_offset: InitialOffset::zero(),
    }
}

fn zero_segments() -> OffsetSegments {
    OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    }
}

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

#[test]
fn new_loads_running_timers_into_their_list() {
    let mut repository = in_memory_repository();
    let running = Timer::start(start_request(), UnixSeconds::new(1_700_000_000)).unwrap();
    repository.save(&running).unwrap();
    let state = AppState::new(sources(repository)).unwrap();
    assert_eq!(state.running_timers().len(), 1);
    assert_eq!(state.paused_timers().len(), 0);
    assert_eq!(state.stopped_timers().len(), 0);
}

#[test]
fn paused_and_stopped_timers_land_in_their_lists() {
    let mut repository = in_memory_repository();
    let paused_timer = Timer::start(start_request(), UnixSeconds::new(1_700_000_000)).unwrap();
    let paused_id = repository.save(&paused_timer).unwrap();
    let stopped_timer = Timer::start(start_request(), UnixSeconds::new(1_700_000_100)).unwrap();
    let stopped_id = repository.save(&stopped_timer).unwrap();
    repository
        .apply_transition(TimerTransition {
            timer_id: paused_id,
            action: TimerAction::Pause,
            at: UnixSeconds::new(1_700_000_200),
        })
        .unwrap();
    repository
        .apply_transition(TimerTransition {
            timer_id: stopped_id,
            action: TimerAction::Stop,
            at: UnixSeconds::new(1_700_000_300),
        })
        .unwrap();
    let state = AppState::new(sources(repository)).unwrap();
    assert_eq!(state.paused_timers().len(), 1);
    assert_eq!(state.stopped_timers().len(), 1);
    assert_eq!(state.running_timers().len(), 0);
}

#[test]
fn machine_timezone_and_database_path_are_exposed() {
    let state = AppState::new(sources(in_memory_repository())).unwrap();
    assert_eq!(state.machine_timezone(), "Europe/Lisbon");
    assert_eq!(state.database_path(), Path::new("unused.sqlite3"));
}

#[test]
fn create_timer_persists_a_running_timer_with_machine_timezone() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    assert_eq!(state.running_timers().len(), 1);
    assert_eq!(state.paused_timers().len(), 0);
    assert_eq!(state.stopped_timers().len(), 0);
    let timer = state.running_timers()[0].timer();
    assert_eq!(timer.state(), TimerState::Running);
    assert_eq!(timer.timezone(), "Europe/Lisbon");
    assert_eq!(timer.created_at(), UnixSeconds::new(1_700_000_000));
    assert!(timer.name().is_none());
    assert!(timer.hourly_rate().is_none());
}

#[test]
fn create_timer_rejects_an_empty_machine_timezone() {
    let mut source_values = sources(in_memory_repository());
    source_values.machine_timezone = String::new();
    let mut state = AppState::new(source_values).unwrap();
    let result = state.create_timer(UnixSeconds::new(1_700_000_000), zero_segments());
    assert!(matches!(
        result,
        Err(TimerUpdateError::Domain(DomainError::EmptyTimezone))
    ));
    assert_eq!(state.running_timers().len(), 0);
}

#[test]
fn apply_pause_moves_a_running_timer_to_paused() {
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
    assert_eq!(state.running_timers().len(), 0);
    assert_eq!(state.paused_timers().len(), 1);
}

#[test]
fn apply_resume_returns_a_paused_timer_to_running() {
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
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Resume,
            at: UnixSeconds::new(1_700_000_200),
        })
        .unwrap();
    assert_eq!(state.running_timers().len(), 1);
    assert_eq!(state.paused_timers().len(), 0);
}

#[test]
fn apply_stop_moves_a_running_timer_to_stopped() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at: UnixSeconds::new(1_700_000_100),
        })
        .unwrap();
    assert_eq!(state.stopped_timers().len(), 1);
    assert_eq!(state.running_timers().len(), 0);
}

#[test]
fn apply_an_invalid_transition_is_rejected() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at: UnixSeconds::new(1_700_000_100),
        })
        .unwrap();
    let result = state.apply(TimerTransition {
        timer_id,
        action: TimerAction::Resume,
        at: UnixSeconds::new(1_700_000_200),
    });
    assert!(matches!(
        result,
        Err(TimerUpdateError::Domain(
            DomainError::InvalidTransition { .. }
        ))
    ));
    assert_eq!(state.stopped_timers().len(), 1);
    assert_eq!(state.running_timers().len(), 0);
}
