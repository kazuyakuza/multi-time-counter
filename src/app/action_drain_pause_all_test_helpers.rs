//! Local in-memory fixtures for the Pause-all drain tests (compiled via `#[path]`
//! from `action_drain.rs`; the app_state test helpers are unreachable here).

use std::path::PathBuf;

use rusqlite::Connection;

use super::*;
use crate::app::app_state_sources::AppStateSources;
use crate::app::window_geometry::WindowGeometryStore;
use crate::app::CheckpointStore;
use crate::app::ExitBehaviorStore;
use crate::domain::{EventKind, UnixSeconds};
use crate::persistence::{SettingsRepository, StoredTimer, TimerRepository, TimerTransition};

pub(super) fn local_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

pub(super) fn local_sources(repository: TimerRepository) -> AppStateSources {
    let settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    let exit_settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    AppStateSources {
        repository,
        window_geometry_store: WindowGeometryStore::new(settings).unwrap(),
        exit_behavior_store: ExitBehaviorStore::new(exit_settings).unwrap(),
        checkpoint_store: CheckpointStore::in_memory(UnixSeconds::new(0)).unwrap(),
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}

pub(super) fn local_state() -> AppState {
    AppState::new(local_sources(local_repository())).unwrap()
}

pub(super) fn create_running(state: &mut AppState, at: UnixSeconds) -> i64 {
    let segments = OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    };
    state.create_timer(at, segments).unwrap();
    state.active_timers_newest_first()[0].id()
}

pub(super) fn pause_in_place(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at,
        })
        .unwrap();
}

pub(super) fn stop_in_place(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at,
        })
        .unwrap();
}

pub(super) fn running_ids(state: &AppState) -> Vec<i64> {
    state.running_timers().iter().map(StoredTimer::id).collect()
}

pub(super) fn active_ids(state: &AppState) -> Vec<i64> {
    state
        .active_timers_newest_first()
        .iter()
        .map(StoredTimer::id)
        .collect()
}

pub(super) fn event_kinds(state: &AppState, timer_id: i64) -> Vec<EventKind> {
    state
        .stored_timer_by_id(timer_id)
        .unwrap()
        .timer()
        .events()
        .iter()
        .map(|event| event.kind())
        .collect()
}

pub(super) fn paused_event_count(state: &AppState, timer_id: i64) -> usize {
    event_kinds(state, timer_id)
        .iter()
        .filter(|kind| **kind == EventKind::Paused)
        .count()
}
