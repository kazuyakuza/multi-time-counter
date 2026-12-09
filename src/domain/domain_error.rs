use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::domain::initial_offset::OffsetSegment;
use crate::domain::timer_state::{TimerAction, TimerState};
use crate::domain::unix_seconds::UnixSeconds;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidTransition {
        from: TimerState,
        action: TimerAction,
    },
    EmptyTimezone,
    InvalidHourlyRate,
    InvalidOffsetSegment {
        segment: OffsetSegment,
    },
    OffsetOverflow,
    EventOutOfOrder {
        previous: UnixSeconds,
        next: UnixSeconds,
    },
    EndBeforeStart {
        start: UnixSeconds,
        end: UnixSeconds,
    },
    InconsistentTimerRecord,
}

impl Display for DomainError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            DomainError::InvalidTransition { from, action } => {
                write!(
                    formatter,
                    "invalid transition from {from:?} with action {action:?}"
                )
            }
            DomainError::EmptyTimezone => write!(formatter, "timezone must not be empty"),
            DomainError::InvalidHourlyRate => {
                write!(formatter, "hourly rate must be finite and non-negative")
            }
            DomainError::InvalidOffsetSegment { segment } => {
                write!(formatter, "invalid initial offset segment: {segment:?}")
            }
            DomainError::OffsetOverflow => write!(formatter, "initial offset overflowed"),
            DomainError::EventOutOfOrder { previous, next } => {
                write!(
                    formatter,
                    "event at {next:?} precedes previous event at {previous:?}"
                )
            }
            DomainError::EndBeforeStart { start, end } => {
                write!(formatter, "end {end:?} precedes start {start:?}")
            }
            DomainError::InconsistentTimerRecord => {
                write!(formatter, "stored timer record is inconsistent")
            }
        }
    }
}

impl Error for DomainError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_timezone_message_is_not_empty() {
        assert!(!DomainError::EmptyTimezone.to_string().is_empty());
    }

    #[test]
    fn invalid_transition_message_names_the_state() {
        let error = DomainError::InvalidTransition {
            from: TimerState::Stopped,
            action: TimerAction::Pause,
        };
        assert!(error.to_string().contains("Stopped"));
    }

    #[test]
    fn inconsistent_record_message_names_the_record() {
        assert!(DomainError::InconsistentTimerRecord
            .to_string()
            .contains("record"));
    }
}
