//! Shared in-memory fixtures for every `AppState`-sources test module in the crate.
//! `#[path]` from `app_state.rs`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use rusqlite::Connection;

use crate::app::CheckpointStore;
use crate::persistence::SettingsRepository;
use crate::settings::AppSettingsStore;

use super::*;

fn unique_settings_directory() -> PathBuf {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let directory = PathBuf::from("target/settings-tests").join(format!(
        "fixture-{}-{}",
        std::process::id(),
        id
    ));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

pub(super) fn fixture_portable_path() -> PathBuf {
    unique_settings_directory().join("tempusdeck-settings.txt")
}

pub(super) fn zero_segments() -> OffsetSegments {
    OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    }
}

pub(crate) fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

pub(super) fn in_memory_geometry_store() -> WindowGeometryStore {
    let settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    WindowGeometryStore::new(settings).unwrap()
}

/// Default unified settings store on a settings connection SEPARATE from the
/// geometry store's, with a unique nonexistent portable file.
pub(super) fn in_memory_settings_store() -> AppSettingsStore {
    in_memory_settings_store_at(fixture_portable_path())
}

pub(super) fn in_memory_settings_store_at(portable_path: PathBuf) -> AppSettingsStore {
    let settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    AppSettingsStore::boot(settings, portable_path).unwrap()
}

/// Empty in-memory checkpoint store with a FIXED injected boot time for the
/// existing `AppState` fixtures; no fixture writes a checkpoint.
pub(super) fn in_memory_checkpoint_store() -> CheckpointStore {
    CheckpointStore::in_memory(UnixSeconds::new(0)).unwrap()
}

pub(crate) fn sources(repository: TimerRepository) -> AppStateSources {
    AppStateSources {
        repository,
        window_geometry_store: in_memory_geometry_store(),
        settings_store: in_memory_settings_store(),
        checkpoint_store: in_memory_checkpoint_store(),
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}

/// Simulates an app restart over the SAME in-memory database.
pub(super) fn restart(state: AppState) -> AppState {
    let AppState { repository, .. } = state;
    AppState::new(sources(repository)).unwrap()
}
