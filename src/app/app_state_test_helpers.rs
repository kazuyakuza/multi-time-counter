//! Shared in-memory fixtures for the `AppState` test modules compiled via
//! `#[path]` from `app_state.rs`.

use rusqlite::Connection;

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

pub(super) fn sources(repository: TimerRepository) -> AppStateSources {
    AppStateSources {
        repository,
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}
