//! Errors returned when a persisted timer update is rejected.

use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::domain::DomainError;
use crate::persistence::StorageError;

#[derive(Debug)]
pub enum TimerUpdateError {
    Storage(StorageError),
    Domain(DomainError),
}

impl From<StorageError> for TimerUpdateError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

impl From<DomainError> for TimerUpdateError {
    fn from(error: DomainError) -> Self {
        Self::Domain(error)
    }
}

impl Display for TimerUpdateError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Storage(error) => write!(formatter, "storage failure: {error}"),
            Self::Domain(error) => write!(formatter, "domain rejected update: {error}"),
        }
    }
}

impl Error for TimerUpdateError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Storage(error) => Some(error),
            Self::Domain(error) => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_rejection_message_names_domain_error() {
        let error = TimerUpdateError::Domain(DomainError::EmptyTimezone);
        assert!(error.to_string().contains("timezone"));
    }
}
