//! In-memory tests for single-row checkpoint persistence.

use rusqlite::Connection;

use super::fixtures::at;
use crate::domain::TimerState;
use crate::persistence::{CheckpointRepository, CheckpointSnapshot, StorageError};

fn open_checkpoint() -> CheckpointRepository {
    CheckpointRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

#[test]
fn empty_checkpoint_loads_as_none() {
    assert!(open_checkpoint().load().unwrap().is_none());
}

#[test]
fn saved_snapshot_round_trips() {
    let mut repository = open_checkpoint();
    let snapshot = CheckpointSnapshot {
        active_timer_id: None,
        snapshot_state: TimerState::Paused,
        saved_at: at(1000),
    };
    repository.save(snapshot).unwrap();
    assert_eq!(repository.load().unwrap(), Some(snapshot));
}

#[test]
fn second_save_overwrites_single_row() {
    let mut repository = open_checkpoint();
    repository
        .save(CheckpointSnapshot {
            active_timer_id: None,
            snapshot_state: TimerState::Paused,
            saved_at: at(1000),
        })
        .unwrap();
    let replacement = CheckpointSnapshot {
        active_timer_id: None,
        snapshot_state: TimerState::Running,
        saved_at: at(2000),
    };
    repository.save(replacement).unwrap();
    assert_eq!(repository.load().unwrap(), Some(replacement));
}

#[test]
fn clear_removes_snapshot() {
    let mut repository = open_checkpoint();
    let snapshot = CheckpointSnapshot {
        active_timer_id: None,
        snapshot_state: TimerState::Paused,
        saved_at: at(1000),
    };
    repository.save(snapshot).unwrap();
    repository.clear().unwrap();
    assert!(repository.load().unwrap().is_none());
    assert!(open_checkpoint().clear().is_ok());
}

#[test]
fn unknown_active_timer_is_rejected() {
    let mut repository = open_checkpoint();
    let result = repository.save(CheckpointSnapshot {
        active_timer_id: Some(999),
        snapshot_state: TimerState::Paused,
        saved_at: at(1000),
    });
    assert!(matches!(
        result,
        Err(StorageError::ConstraintViolation { .. })
    ));
}
