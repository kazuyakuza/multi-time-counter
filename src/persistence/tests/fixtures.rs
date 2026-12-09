//! Shared test fixtures for persistence round-trip tests.

use rusqlite::Connection;

use crate::domain::{InitialOffset, OffsetSegments, TimerStartRequest, UnixSeconds};
use crate::persistence::TimerRepository;

pub(super) fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}

pub(super) fn request(
    name: Option<&str>,
    rate: Option<f64>,
    offset_minutes: u32,
) -> TimerStartRequest {
    TimerStartRequest {
        name: name.map(|value| value.to_string()),
        comment: None,
        timezone: "Europe/Lisbon".to_string(),
        hourly_rate: rate,
        initial_offset: InitialOffset::from_segments(OffsetSegments {
            hours: 0,
            minutes: offset_minutes,
            seconds: 0,
        })
        .unwrap(),
    }
}

pub(super) fn open_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}
