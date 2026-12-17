//! Boot failure types surfaced by app wiring (data dir, storage, timezone).

use std::fmt::{Display, Formatter};

use iana_time_zone::GetTimezoneError;

use crate::persistence::StorageError;
use crate::settings::SettingsError;

#[derive(Debug)]
pub enum BootError {
    DataDir(std::io::Error),
    Storage(StorageError),
    Timezone(GetTimezoneError),
    Settings(SettingsError),
}

impl Display for BootError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            BootError::DataDir(error) => write!(formatter, "data dir failure: {error}"),
            BootError::Storage(error) => write!(formatter, "storage failure: {error}"),
            BootError::Timezone(error) => write!(formatter, "timezone failure: {error}"),
            BootError::Settings(error) => write!(formatter, "settings failure: {error}"),
        }
    }
}

impl std::error::Error for BootError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BootError::DataDir(error) => Some(error),
            BootError::Storage(error) => Some(error),
            BootError::Timezone(error) => Some(error),
            BootError::Settings(error) => Some(error),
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

impl From<SettingsError> for BootError {
    fn from(error: SettingsError) -> Self {
        BootError::Settings(error)
    }
}
