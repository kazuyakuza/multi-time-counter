//! `AppState` backdating tests for `create_timer` (compiled via `#[path]` from app_state.rs).

use rusqlite::Connection;

use super::*;
use crate::domain::{
    elapsed_seconds, DomainError, EventKind, OffsetSegment, OffsetSegments, TimerState, UnixSeconds,
};
use crate::persistence::TimerUpdateError;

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
fn backdated_creation_shifts_start_and_persists_the_offset() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    let now = UnixSeconds::new(1_700_000_000);
    state
        .create_timer(
            now,
            OffsetSegments {
                hours: 1,
                minutes: 2,
                seconds: 3,
            },
        )
        .unwrap();

    assert_eq!(state.running_timers().len(), 1);
    assert!(state.paused_timers().is_empty());
    assert!(state.stopped_timers().is_empty());

    let timer = state.running_timers()[0].timer();
    assert_eq!(timer.state(), TimerState::Running);
    assert_eq!(timer.created_at(), now);
    assert_eq!(timer.started_at(), UnixSeconds::new(1_699_996_277));
    assert_eq!(elapsed_seconds(timer, now), Ok(3_723));
    assert_eq!(timer.events().len(), 1);
    assert_eq!(timer.events()[0].kind(), EventKind::Started);
    assert_eq!(timer.events()[0].at(), timer.started_at());
    assert_eq!(
        timer.created_at().value() - timer.started_at().value(),
        3_723
    );
    assert_eq!(timer.timezone(), "Europe/Lisbon");
    assert!(timer.name().is_none());
    assert!(timer.hourly_rate().is_none());
}

#[test]
fn invalid_minutes_input_is_rejected_without_creating_a_timer() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    let result = state.create_timer(
        UnixSeconds::new(1_700_000_000),
        OffsetSegments {
            hours: 0,
            minutes: 60,
            seconds: 0,
        },
    );
    assert!(matches!(
        result,
        Err(TimerUpdateError::Domain(
            DomainError::InvalidOffsetSegment {
                segment: OffsetSegment::Minutes
            }
        ))
    ));
    assert!(state.running_timers().is_empty());
}

#[test]
fn invalid_seconds_input_is_rejected_without_creating_a_timer() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    let result = state.create_timer(
        UnixSeconds::new(1_700_000_000),
        OffsetSegments {
            hours: 0,
            minutes: 0,
            seconds: 60,
        },
    );
    assert!(matches!(
        result,
        Err(TimerUpdateError::Domain(
            DomainError::InvalidOffsetSegment {
                segment: OffsetSegment::Seconds
            }
        ))
    ));
    assert!(state.running_timers().is_empty());
}
