//! egui-free application state: repositories, loaded timers and boot error type.

use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};

use iana_time_zone::GetTimezoneError;

use crate::domain::TimerState;
use crate::persistence::{StorageError, StoredTimer, TimerRepository};

pub struct AppState {
    repository: TimerRepository,
    machine_timezone: String,
    database_path: PathBuf,
    running_timers: Vec<StoredTimer>,
    paused_timers: Vec<StoredTimer>,
    stopped_timers: Vec<StoredTimer>,
}

/// DTO exception to the max-args rule (same precedent as `TimerStartRequest`).
pub struct AppStateSources {
    pub repository: TimerRepository,
    pub machine_timezone: String,
    pub database_path: PathBuf,
}

impl AppState {
    pub fn new(sources: AppStateSources) -> Result<Self, StorageError> {
        let mut state = Self {
            repository: sources.repository,
            machine_timezone: sources.machine_timezone,
            database_path: sources.database_path,
            running_timers: Vec::new(),
            paused_timers: Vec::new(),
            stopped_timers: Vec::new(),
        };
        state.reload_from_db()?;
        Ok(state)
    }

    pub(crate) fn reload_from_db(&mut self) -> Result<(), StorageError> {
        self.running_timers = self.repository.list_by_state(TimerState::Running)?;
        self.paused_timers = self.repository.list_by_state(TimerState::Paused)?;
        self.stopped_timers = self.repository.list_by_state(TimerState::Stopped)?;
        Ok(())
    }

    pub fn running_timers(&self) -> &[StoredTimer] {
        &self.running_timers
    }

    pub fn paused_timers(&self) -> &[StoredTimer] {
        &self.paused_timers
    }

    pub fn stopped_timers(&self) -> &[StoredTimer] {
        &self.stopped_timers
    }

    pub fn machine_timezone(&self) -> &str {
        &self.machine_timezone
    }

    pub fn database_path(&self) -> &Path {
        &self.database_path
    }
}

#[derive(Debug)]
pub enum BootError {
    DataDir(std::io::Error),
    Storage(StorageError),
    Timezone(GetTimezoneError),
}

impl Display for BootError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            BootError::DataDir(error) => write!(formatter, "data dir failure: {error}"),
            BootError::Storage(error) => write!(formatter, "storage failure: {error}"),
            BootError::Timezone(error) => write!(formatter, "timezone failure: {error}"),
        }
    }
}

impl std::error::Error for BootError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BootError::DataDir(error) => Some(error),
            BootError::Storage(error) => Some(error),
            BootError::Timezone(error) => Some(error),
        }
    }
}

impl From<StorageError> for BootError {
    fn from(error: StorageError) -> Self {
        BootError::Storage(error)
    }
}

impl From<GetTimezoneError> for BootError {
    fn from(error: GetTimezoneError) -> Self {
        BootError::Timezone(error)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use rusqlite::Connection;

    use super::*;
    use crate::domain::{InitialOffset, Timer, TimerAction, TimerStartRequest, UnixSeconds};
    use crate::persistence::TimerTransition;

    fn start_request() -> TimerStartRequest {
        TimerStartRequest {
            name: None,
            comment: None,
            timezone: "Europe/Lisbon".to_string(),
            hourly_rate: None,
            initial_offset: InitialOffset::zero(),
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
}
