//! Shared in-memory fixtures for the `AppState` test modules compiled via
//! `#[path]` from `app_state.rs`.

use rusqlite::Connection;

use crate::app::CheckpointStore;
use crate::persistence::{CheckpointRepository, SettingsRepository};

use super::*;

pub(super) fn zero_segments() -> OffsetSegments {
    OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    }
}

pub(super) fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

pub(super) fn in_memory_geometry_store() -> WindowGeometryStore {
    let settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    WindowGeometryStore::new(settings).unwrap()
}

/// Empty in-memory checkpoint store with a FIXED injected boot time for the
/// existing `AppState` fixtures (spec 3.1); no fixture writes a checkpoint.
pub(super) fn in_memory_checkpoint_store() -> CheckpointStore {
    let repository = CheckpointRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    CheckpointStore::new(repository, UnixSeconds::new(0)).unwrap()
}

pub(super) fn sources(repository: TimerRepository) -> AppStateSources {
    AppStateSources {
        repository,
        window_geometry_store: in_memory_geometry_store(),
        checkpoint_store: in_memory_checkpoint_store(),
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}

/// Simulates an app restart over the SAME in-memory database: destructures the
/// state to recover its repository (connection and every persisted row) and
/// boots a fresh `AppState` from it, exactly like the production boot chain
/// (`main.rs::boot_app_state` → `AppState::new` → `reload_from_db`).
pub(super) fn restart(state: AppState) -> AppState {
    let AppState { repository, .. } = state;
    AppState::new(sources(repository)).unwrap()
}
