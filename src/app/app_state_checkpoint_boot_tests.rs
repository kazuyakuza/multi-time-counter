//! Wave 4 Task 4 boot-decision tests: a crash leaves the checkpoint row, and
//! rebooting `AppState` over it flags the cached crash decision.

use rusqlite::Connection;

use super::super::test_helpers::{in_memory_repository, sources, zero_segments};
use super::super::AppState;
use crate::app::{AppStateSources, CheckpointStore};
use crate::domain::{TimerState, UnixSeconds};
use crate::persistence::{CheckpointRepository, CheckpointSnapshot};

const SAVED_AT: i64 = 1_000;
const STALE_BOOT_NOW: i64 = SAVED_AT + 300;

fn stale_row_repository() -> CheckpointRepository {
    let mut repository = CheckpointRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    repository
        .save(CheckpointSnapshot {
            active_timer_id: None,
            snapshot_state: TimerState::Running,
            saved_at: UnixSeconds::new(SAVED_AT),
        })
        .unwrap();
    repository
}

fn sources_with_stale_checkpoint_row(mut base: AppStateSources) -> AppStateSources {
    base.checkpoint_store =
        CheckpointStore::new(stale_row_repository(), UnixSeconds::new(STALE_BOOT_NOW)).unwrap();
    base
}

#[test]
fn reboot_over_a_stale_checkpoint_row_flags_the_crash_decision() {
    let mut crashed_session = AppState::new(sources(in_memory_repository())).unwrap();
    crashed_session
        .create_timer(UnixSeconds::new(SAVED_AT), zero_segments())
        .unwrap();
    let AppState { repository, .. } = crashed_session;
    let rebooted = AppState::new(sources_with_stale_checkpoint_row(sources(repository))).unwrap();
    assert!(rebooted.stale_crash_checkpoint_exists());
    assert_eq!(rebooted.running_timers().len(), 1);
}

#[test]
fn clean_boot_and_cleared_checkpoint_keep_no_stale_decision() {
    let clean = AppState::new(sources(in_memory_repository())).unwrap();
    assert!(!clean.stale_crash_checkpoint_exists());
    let mut crashed = AppState::new(sources_with_stale_checkpoint_row(sources(
        in_memory_repository(),
    )))
    .unwrap();
    assert!(crashed.stale_crash_checkpoint_exists());
    crashed.clear_checkpoint().unwrap();
    assert!(!crashed.stale_crash_checkpoint_exists());
}
