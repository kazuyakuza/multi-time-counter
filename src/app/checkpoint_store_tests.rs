//! Egui-free tests for `CheckpointStore` using real in-memory SQLite and
//! supplied `UnixSeconds` values; no clock function appears anywhere.

use rusqlite::Connection;

use super::*;

fn in_memory_repository() -> CheckpointRepository {
    CheckpointRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

fn open_store(now: i64) -> CheckpointStore {
    CheckpointStore::in_memory(UnixSeconds::new(now)).unwrap()
}

fn seed_row(saved_at: i64, state: TimerState) -> CheckpointRepository {
    let mut repository = in_memory_repository();
    repository
        .save(CheckpointSnapshot {
            active_timer_id: None,
            snapshot_state: state,
            saved_at: UnixSeconds::new(saved_at),
        })
        .unwrap();
    repository
}

fn repository_of(store: CheckpointStore) -> CheckpointRepository {
    let CheckpointStore { repository, .. } = store;
    repository
}

fn saved_at_of(store: &CheckpointStore) -> Option<UnixSeconds> {
    store
        .repository
        .load()
        .unwrap()
        .map(|snapshot| snapshot.saved_at)
}

#[test]
fn first_running_checkpoint_saves_immediately() {
    let mut store = open_store(1000);
    assert!(store.save_if_due(true, UnixSeconds::new(1000)).unwrap());
    assert_eq!(store.last_saved_at, Some(UnixSeconds::new(1000)));
    assert_eq!(store.last_save_attempt_at, Some(UnixSeconds::new(1000)));
    let loaded = repository_of(store).load().unwrap().unwrap();
    assert_eq!(loaded.saved_at, UnixSeconds::new(1000));
    assert_eq!(loaded.active_timer_id, None);
    assert_eq!(loaded.snapshot_state, TimerState::Running);
}

#[test]
fn checkpoint_cadence_has_exact_299_300_boundaries() {
    let mut store = open_store(1000);
    assert!(store.save_if_due(true, UnixSeconds::new(1000)).unwrap());
    assert!(!store.save_if_due(true, UnixSeconds::new(1299)).unwrap());
    assert_eq!(saved_at_of(&store), Some(UnixSeconds::new(1000)));
    assert!(store.save_if_due(true, UnixSeconds::new(1300)).unwrap());
    assert_eq!(saved_at_of(&store), Some(UnixSeconds::new(1300)));
    assert!(!store.save_if_due(true, UnixSeconds::new(1599)).unwrap());
    assert_eq!(saved_at_of(&store), Some(UnixSeconds::new(1300)));
    assert!(store.save_if_due(true, UnixSeconds::new(1600)).unwrap());
    assert_eq!(saved_at_of(&store), Some(UnixSeconds::new(1600)));
}

#[test]
fn loaded_checkpoint_seeds_cadence_across_restart() {
    let mut store = open_store(1000);
    store.save_if_due(true, UnixSeconds::new(1000)).unwrap();
    let repository = repository_of(store);
    let mut store = CheckpointStore::new(repository, UnixSeconds::new(1100)).unwrap();
    assert_eq!(store.startup_crash_checkpoint(), None);
    assert!(!store.save_if_due(true, UnixSeconds::new(1299)).unwrap());
    assert!(store.save_if_due(true, UnixSeconds::new(1300)).unwrap());
}

#[test]
fn startup_staleness_has_exact_299_300_boundaries() {
    assert_eq!(open_store(1000).startup_crash_checkpoint(), None);
    assert_eq!(
        CheckpointStore::new(seed_row(1000, TimerState::Running), UnixSeconds::new(1299))
            .unwrap()
            .startup_crash_checkpoint(),
        None
    );
    assert_eq!(
        CheckpointStore::new(seed_row(1000, TimerState::Running), UnixSeconds::new(900))
            .unwrap()
            .startup_crash_checkpoint(),
        None
    );
    let cached = CheckpointStore::new(seed_row(1000, TimerState::Running), UnixSeconds::new(1300))
        .unwrap()
        .startup_crash_checkpoint()
        .unwrap();
    assert_eq!(cached.saved_at, UnixSeconds::new(1000));
}

#[test]
fn no_running_or_backward_clock_does_not_save() {
    let mut store = open_store(1000);
    assert!(!store.save_if_due(false, UnixSeconds::new(5000)).unwrap());
    assert!(store.save_if_due(true, UnixSeconds::new(1000)).unwrap());
    assert_eq!(saved_at_of(&store), Some(UnixSeconds::new(1000)));
    assert!(!store.save_if_due(true, UnixSeconds::new(999)).unwrap());
    assert_eq!(saved_at_of(&store), Some(UnixSeconds::new(1000)));
}

#[test]
fn legacy_snapshot_fields_do_not_drive_recovery() {
    let repository = seed_row(1000, TimerState::Paused);
    let mut store = CheckpointStore::new(repository, UnixSeconds::new(1300)).unwrap();
    assert!(store.startup_crash_checkpoint().is_some());
    assert!(store.save_if_due(true, UnixSeconds::new(1300)).unwrap());
    let loaded = repository_of(store).load().unwrap().unwrap();
    assert_eq!(loaded.snapshot_state, TimerState::Running);
    assert_eq!(loaded.active_timer_id, None);
}

#[test]
fn clear_removes_checkpoint_and_restarts_schedule() {
    let mut store = open_store(1000);
    store.save_if_due(true, UnixSeconds::new(1000)).unwrap();
    store.clear().unwrap();
    assert_eq!(store.startup_crash_checkpoint(), None);
    assert_eq!(saved_at_of(&store), None);
    assert!(store.save_if_due(true, UnixSeconds::new(1001)).unwrap());
    assert_eq!(saved_at_of(&store), Some(UnixSeconds::new(1001)));
    store.clear().unwrap();
    let repository = repository_of(store);
    assert_eq!(repository.load().unwrap(), None);
    let mut fresh = CheckpointStore::new(repository, UnixSeconds::new(5000)).unwrap();
    assert!(fresh.save_if_due(true, UnixSeconds::new(5000)).unwrap());
}

#[test]
fn failed_save_is_throttled_for_300_seconds() {
    let mut connection = Connection::open_in_memory().unwrap();
    crate::persistence::apply_schema(&mut connection).unwrap();
    connection.execute_batch("PRAGMA query_only = ON;").unwrap();
    let repository = CheckpointRepository::new(connection).unwrap();
    let mut store = CheckpointStore::new(repository, UnixSeconds::new(1000)).unwrap();
    assert!(store.save_if_due(true, UnixSeconds::new(1000)).is_err());
    assert_eq!(store.last_saved_at, None);
    assert_eq!(store.last_save_attempt_at, Some(UnixSeconds::new(1000)));
    assert!(!store.save_if_due(true, UnixSeconds::new(1299)).unwrap());
    assert_eq!(store.last_save_attempt_at, Some(UnixSeconds::new(1000)));
    assert!(store.save_if_due(true, UnixSeconds::new(1300)).is_err());
    assert_eq!(store.last_saved_at, None);
    assert_eq!(store.last_save_attempt_at, Some(UnixSeconds::new(1300)));
    assert!(repository_of(store).load().unwrap().is_none());
}

#[test]
fn startup_decision_is_cached_from_single_boot_load() {
    let repository = seed_row(1000, TimerState::Running);
    let mut store = CheckpointStore::new(repository, UnixSeconds::new(1300)).unwrap();
    let cached = store.startup_crash_checkpoint().unwrap();
    assert_eq!(cached.saved_at, UnixSeconds::new(1000));
    store
        .repository
        .save(timestamp_only_snapshot(UnixSeconds::new(9000)))
        .unwrap();
    assert_eq!(
        store.startup_crash_checkpoint().unwrap().saved_at,
        UnixSeconds::new(1000)
    );
    assert!(!store.save_if_due(true, UnixSeconds::new(1299)).unwrap());
    assert!(store.save_if_due(true, UnixSeconds::new(1300)).unwrap());
}
