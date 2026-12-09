//! Transition, FK and cascade tests for the timer repository.

use rusqlite::params;

use super::fixtures::{at, open_repository, request};
use crate::domain::{DomainError, EventKind, Timer, TimerAction, TimerState};
use crate::persistence::statements::{
    COUNT_EVENTS_BY_TIMER_SQL, DELETE_TIMER_SQL, INSERT_TIMER_EVENT_SQL,
};
use crate::persistence::{StorageError, TimerRepository, TimerTransition, TimerUpdateError};

#[test]
fn repository_transitions_match_in_memory_domain_timer() {
    let mut repository = open_repository();
    let timer = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let id = repository.save(&timer).unwrap();
    apply(&mut repository, id, TimerAction::Pause, 1200);
    apply(&mut repository, id, TimerAction::Resume, 1300);
    apply(&mut repository, id, TimerAction::Stop, 1500);
    let mut expected = Timer::start(request(None, None, 0), at(1000)).unwrap();
    expected.pause(at(1200)).unwrap();
    expected.resume(at(1300)).unwrap();
    expected.stop(at(1500)).unwrap();
    let loaded = repository.load_by_id(id).unwrap().unwrap();
    assert_eq!(loaded.timer(), &expected);
    assert_eq!(loaded.timer().events().len(), 4);
    let kinds: Vec<EventKind> = loaded
        .timer()
        .events()
        .iter()
        .map(|event| event.kind())
        .collect();
    assert_eq!(
        kinds,
        [
            EventKind::Started,
            EventKind::Paused,
            EventKind::Resumed,
            EventKind::Stopped,
        ]
    );
}

fn apply(repository: &mut TimerRepository, timer_id: i64, action: TimerAction, second: i64) {
    repository
        .apply_transition(TimerTransition {
            timer_id,
            action,
            at: at(second),
        })
        .unwrap();
}

#[test]
fn invalid_transition_leaves_stored_state_unchanged() {
    let mut repository = open_repository();
    let timer = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let id = repository.save(&timer).unwrap();
    apply(&mut repository, id, TimerAction::Stop, 1100);
    let result = repository.apply_transition(TimerTransition {
        timer_id: id,
        action: TimerAction::Pause,
        at: at(1200),
    });
    assert!(matches!(
        result,
        Err(TimerUpdateError::Domain(DomainError::InvalidTransition {
            from: TimerState::Stopped,
            action: TimerAction::Pause,
        }))
    ));
    let loaded = repository.load_by_id(id).unwrap().unwrap();
    assert_eq!(loaded.timer().events().len(), 2);
    assert_eq!(loaded.timer().state(), TimerState::Stopped);
}

#[test]
fn out_of_order_transition_is_rejected_without_writing() {
    let mut repository = open_repository();
    let timer = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let id = repository.save(&timer).unwrap();
    apply(&mut repository, id, TimerAction::Pause, 1200);
    let result = repository.apply_transition(TimerTransition {
        timer_id: id,
        action: TimerAction::Resume,
        at: at(1100),
    });
    assert!(matches!(
        result,
        Err(TimerUpdateError::Domain(
            DomainError::EventOutOfOrder { .. }
        ))
    ));
    let loaded = repository.load_by_id(id).unwrap().unwrap();
    assert_eq!(loaded.timer().events().len(), 2);
}

#[test]
fn transition_on_unknown_timer_is_missing_row() {
    let mut repository = open_repository();
    let result = repository.apply_transition(TimerTransition {
        timer_id: 999,
        action: TimerAction::Pause,
        at: at(1200),
    });
    assert!(matches!(
        result,
        Err(TimerUpdateError::Storage(StorageError::MissingRow {
            entity: "timer"
        }))
    ));
}

#[test]
fn list_by_state_returns_only_matching_timers() {
    let mut repository = open_repository();
    let first = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let second = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let first_id = repository.save(&first).unwrap();
    let second_id = repository.save(&second).unwrap();
    apply(&mut repository, second_id, TimerAction::Stop, 1200);
    let running: Vec<i64> = repository
        .list_by_state(TimerState::Running)
        .unwrap()
        .iter()
        .map(|stored| stored.id())
        .collect();
    let stopped: Vec<i64> = repository
        .list_by_state(TimerState::Stopped)
        .unwrap()
        .iter()
        .map(|stored| stored.id())
        .collect();
    assert_eq!(running, [first_id]);
    assert_eq!(stopped, [second_id]);
    assert!(repository
        .list_by_state(TimerState::Paused)
        .unwrap()
        .is_empty());
}

#[test]
fn event_row_with_unknown_timer_is_rejected_by_foreign_key() {
    let repository = open_repository();
    let result = repository.connection().execute(
        INSERT_TIMER_EVENT_SQL,
        params![999_i64, 0_i64, "started", "1970-01-01T00:00:00Z"],
    );
    let error = StorageError::from_rusqlite(result.unwrap_err());
    assert!(matches!(error, StorageError::ConstraintViolation { .. }));
}

#[test]
fn deleting_timer_cascades_to_its_events() {
    let mut repository = open_repository();
    let timer = Timer::start(request(None, None, 0), at(1000)).unwrap();
    let id = repository.save(&timer).unwrap();
    apply(&mut repository, id, TimerAction::Pause, 1200);
    repository
        .connection()
        .execute(DELETE_TIMER_SQL, params![id])
        .unwrap();
    let count: i64 = repository
        .connection()
        .query_row(COUNT_EVENTS_BY_TIMER_SQL, params![id], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 0);
}
