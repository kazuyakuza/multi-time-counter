//! Reads timer rows and rehydrates them into domain timers.

use rusqlite::{params, Connection, OptionalExtension, Row};

use super::statements::{
    SELECT_EVENTS_BY_TIMER_SQL, SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL, SELECT_TIMER_BY_ID_SQL,
    SELECT_TIMER_IDS_BY_STATE_SQL,
};
use super::storage_codes::{
    decode_kind, decode_optional_timestamp, decode_state, decode_timestamp, encode_state,
};
use super::storage_error::StorageError;
use super::stored_timer::StoredTimer;
use crate::domain::{DomainError, Timer, TimerEvent, TimerRecord, TimerState};

struct TimerRow {
    name: Option<String>,
    comment: Option<String>,
    state: String,
    created_at: String,
    started_at: String,
    stopped_at: Option<String>,
    timezone: String,
    initial_offset_seconds: i64,
    hourly_rate: Option<f64>,
}

struct EventRow {
    event_type: String,
    occurred_at: String,
}

pub(super) fn load_stored_timer(
    connection: &Connection,
    timer_id: i64,
) -> Result<Option<StoredTimer>, StorageError> {
    match read_timer_row(connection, timer_id)? {
        None => Ok(None),
        Some(row) => {
            let timer = build_timer(connection, timer_id, row)?;
            Ok(Some(StoredTimer::new(timer_id, timer)))
        }
    }
}

pub(super) fn load_timer_ids_by_state(
    connection: &Connection,
    state: TimerState,
) -> Result<Vec<i64>, StorageError> {
    let timer_ids_sql = match state {
        TimerState::Stopped => SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL,
        TimerState::Running | TimerState::Paused => SELECT_TIMER_IDS_BY_STATE_SQL,
    };
    let mut statement = connection
        .prepare(timer_ids_sql)
        .map_err(StorageError::from_rusqlite)?;
    let rows = statement
        .query_map(params![encode_state(state)], |row| row.get::<_, i64>(0))
        .map_err(StorageError::from_rusqlite)?;
    rows.collect::<Result<Vec<i64>, rusqlite::Error>>()
        .map_err(StorageError::from_rusqlite)
}

fn read_timer_row(
    connection: &Connection,
    timer_id: i64,
) -> Result<Option<TimerRow>, StorageError> {
    connection
        .query_row(SELECT_TIMER_BY_ID_SQL, params![timer_id], map_timer_row)
        .optional()
        .map_err(StorageError::from_rusqlite)
}

fn map_timer_row(row: &Row<'_>) -> rusqlite::Result<TimerRow> {
    Ok(TimerRow {
        name: row.get(0)?,
        comment: row.get(1)?,
        state: row.get(2)?,
        created_at: row.get(3)?,
        started_at: row.get(4)?,
        stopped_at: row.get(5)?,
        timezone: row.get(6)?,
        initial_offset_seconds: row.get(7)?,
        hourly_rate: row.get(8)?,
    })
}

fn build_timer(
    connection: &Connection,
    timer_id: i64,
    row: TimerRow,
) -> Result<Timer, StorageError> {
    let stored_offset = row.initial_offset_seconds;
    let event_rows = read_event_rows(connection, timer_id)?;
    let events = decode_events(&event_rows)?;
    let record = record_from_row(row, events)?;
    ensure_offset_matches(&record, stored_offset)?;
    Timer::from_record(record).map_err(malformed_timer_record)
}

fn read_event_rows(connection: &Connection, timer_id: i64) -> Result<Vec<EventRow>, StorageError> {
    let mut statement = connection
        .prepare(SELECT_EVENTS_BY_TIMER_SQL)
        .map_err(StorageError::from_rusqlite)?;
    let rows = statement
        .query_map(params![timer_id], |row| {
            Ok(EventRow {
                event_type: row.get(0)?,
                occurred_at: row.get(1)?,
            })
        })
        .map_err(StorageError::from_rusqlite)?;
    rows.collect::<Result<Vec<EventRow>, rusqlite::Error>>()
        .map_err(StorageError::from_rusqlite)
}

fn decode_events(event_rows: &[EventRow]) -> Result<Vec<TimerEvent>, StorageError> {
    event_rows.iter().map(decode_event).collect()
}

fn decode_event(row: &EventRow) -> Result<TimerEvent, StorageError> {
    let kind = decode_kind(&row.event_type)?;
    let at = decode_timestamp("occurred_at", &row.occurred_at)?;
    Ok(TimerEvent::new(kind, at))
}

fn record_from_row(row: TimerRow, events: Vec<TimerEvent>) -> Result<TimerRecord, StorageError> {
    let created_at = decode_timestamp("created_at", &row.created_at)?;
    let started_at = decode_timestamp("started_at", &row.started_at)?;
    let stopped_at = decode_optional_timestamp("stopped_at", row.stopped_at.as_deref())?;
    let state = decode_state(&row.state)?;
    Ok(TimerRecord {
        name: row.name,
        comment: row.comment,
        timezone: row.timezone,
        hourly_rate: row.hourly_rate,
        created_at,
        started_at,
        stopped_at,
        state,
        events,
    })
}

fn ensure_offset_matches(record: &TimerRecord, stored_offset: i64) -> Result<(), StorageError> {
    match record.created_at.seconds_since(record.started_at) == stored_offset {
        true => Ok(()),
        false => Err(StorageError::MalformedStoredValue {
            column: "initial_offset_seconds",
            value: stored_offset.to_string(),
        }),
    }
}

fn malformed_timer_record(error: DomainError) -> StorageError {
    StorageError::MalformedStoredValue {
        column: "timer_record",
        value: error.to_string(),
    }
}
