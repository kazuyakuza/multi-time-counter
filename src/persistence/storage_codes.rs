//! Encoding and decoding of enum and timestamp values stored as SQL text.

use crate::domain::{EventKind, TimerState, UnixSeconds};
use crate::persistence::StorageError;
use crate::time::{format_iso_utc, parse_iso_utc};

pub(super) fn encode_state(state: TimerState) -> &'static str {
    match state {
        TimerState::Running => "running",
        TimerState::Paused => "paused",
        TimerState::Stopped => "stopped",
    }
}

pub(super) fn decode_state(text: &str) -> Result<TimerState, StorageError> {
    match text {
        "running" => Ok(TimerState::Running),
        "paused" => Ok(TimerState::Paused),
        "stopped" => Ok(TimerState::Stopped),
        _ => Err(malformed_value("state", text)),
    }
}

pub(super) fn encode_kind(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Started => "started",
        EventKind::Paused => "paused",
        EventKind::Resumed => "resumed",
        EventKind::Stopped => "stopped",
    }
}

pub(super) fn decode_kind(text: &str) -> Result<EventKind, StorageError> {
    match text {
        "started" => Ok(EventKind::Started),
        "paused" => Ok(EventKind::Paused),
        "resumed" => Ok(EventKind::Resumed),
        "stopped" => Ok(EventKind::Stopped),
        _ => Err(malformed_value("event_type", text)),
    }
}

pub(super) fn encode_timestamp(at: UnixSeconds) -> String {
    format_iso_utc(at)
}

pub(super) fn decode_timestamp(
    column: &'static str,
    text: &str,
) -> Result<UnixSeconds, StorageError> {
    parse_iso_utc(text).map_err(|_| malformed_value(column, text))
}

pub(super) fn decode_optional_timestamp(
    column: &'static str,
    text: Option<&str>,
) -> Result<Option<UnixSeconds>, StorageError> {
    text.map(|value| decode_timestamp(column, value))
        .transpose()
}

fn malformed_value(column: &'static str, text: &str) -> StorageError {
    StorageError::MalformedStoredValue {
        column,
        value: text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_state_text_is_malformed() {
        let error = decode_state("bogus");
        assert!(matches!(
            error,
            Err(StorageError::MalformedStoredValue {
                column: "state",
                ..
            })
        ));
    }

    #[test]
    fn timestamp_round_trips_through_text() {
        let timestamp = UnixSeconds::new(951_782_400);
        let encoded = encode_timestamp(timestamp);
        assert_eq!(decode_timestamp("created_at", &encoded).unwrap(), timestamp);
    }
}
