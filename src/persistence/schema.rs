//! SQLite schema creation and versioning.

use rusqlite::{Connection, Transaction};

use super::storage_error::StorageError;

pub const SCHEMA_VERSION: i64 = 1;

const TIMERS_TABLE_SQL: &str = r"CREATE TABLE IF NOT EXISTS timers (
    id INTEGER PRIMARY KEY,
    name TEXT,
    comment TEXT,
    state TEXT NOT NULL CHECK (state IN ('running', 'paused', 'stopped')),
    created_at TEXT NOT NULL CHECK (length(created_at) = 20),
    started_at TEXT NOT NULL CHECK (length(started_at) = 20),
    stopped_at TEXT CHECK (stopped_at IS NULL OR length(stopped_at) = 20),
    timezone TEXT NOT NULL CHECK (length(trim(timezone)) > 0),
    initial_offset_seconds INTEGER NOT NULL DEFAULT 0 CHECK (initial_offset_seconds >= 0),
    hourly_rate REAL CHECK (hourly_rate IS NULL OR hourly_rate >= 0),
    currency_symbol TEXT,
    CHECK ((state = 'stopped') = (stopped_at IS NOT NULL))
)";

const TIMER_EVENTS_TABLE_SQL: &str = r"CREATE TABLE IF NOT EXISTS timer_events (
    id INTEGER PRIMARY KEY,
    timer_id INTEGER NOT NULL REFERENCES timers (id) ON DELETE CASCADE,
    sequence_number INTEGER NOT NULL CHECK (sequence_number >= 0),
    event_type TEXT NOT NULL CHECK (event_type IN ('started', 'paused', 'resumed', 'stopped')),
    occurred_at TEXT NOT NULL CHECK (length(occurred_at) = 20)
)";

const TIMER_EVENTS_INDEX_SQL: &str = r"CREATE UNIQUE INDEX IF NOT EXISTS idx_timer_events_timer_sequence ON timer_events (timer_id, sequence_number)";

const SETTINGS_TABLE_SQL: &str = r"CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY CHECK (length(trim(key)) > 0),
    value TEXT NOT NULL
)";

const CHECKPOINT_TABLE_SQL: &str = r"CREATE TABLE IF NOT EXISTS checkpoint (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    active_timer_id INTEGER REFERENCES timers (id) ON DELETE SET NULL,
    snapshot_state TEXT NOT NULL CHECK (snapshot_state IN ('running', 'paused', 'stopped')),
    saved_at TEXT NOT NULL CHECK (length(saved_at) = 20)
)";

const SCHEMA_V1_STATEMENTS: [&str; 5] = [
    TIMERS_TABLE_SQL,
    TIMER_EVENTS_TABLE_SQL,
    TIMER_EVENTS_INDEX_SQL,
    SETTINGS_TABLE_SQL,
    CHECKPOINT_TABLE_SQL,
];

/// Turns on foreign-key enforcement. SQLite treats `PRAGMA foreign_keys` as
/// per-connection and ignores it inside a transaction, so every connection
/// must set it before writing — hence `prepare_connection` runs it first.
pub fn enable_foreign_keys(connection: &Connection) -> Result<(), StorageError> {
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(StorageError::from_rusqlite)
}

/// Applies the schema using `PRAGMA user_version` as the version marker: `0`
/// means a fresh database and creates v1, `SCHEMA_VERSION` is a no-op, and any
/// other value is rejected as `UnsupportedSchemaVersion`.
pub fn apply_schema(connection: &mut Connection) -> Result<(), StorageError> {
    let found_version = read_user_version(connection)?;
    match found_version {
        0 => create_schema_v1(connection),
        SCHEMA_VERSION => Ok(()),
        _ => Err(StorageError::UnsupportedSchemaVersion {
            found: found_version,
            expected: SCHEMA_VERSION,
        }),
    }
}

fn read_user_version(connection: &Connection) -> Result<i64, StorageError> {
    connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(StorageError::from_rusqlite)
}

fn create_schema_v1(connection: &mut Connection) -> Result<(), StorageError> {
    let transaction = connection
        .transaction()
        .map_err(StorageError::from_rusqlite)?;
    execute_schema_statements(&transaction)?;
    transaction
        .pragma_update(None, "user_version", SCHEMA_VERSION)
        .map_err(StorageError::from_rusqlite)?;
    transaction.commit().map_err(StorageError::from_rusqlite)
}

fn execute_schema_statements(transaction: &Transaction<'_>) -> Result<(), StorageError> {
    for statement in SCHEMA_V1_STATEMENTS {
        transaction
            .execute_batch(statement)
            .map_err(StorageError::from_rusqlite)?;
    }
    Ok(())
}

pub(super) fn prepare_connection(connection: &mut Connection) -> Result<(), StorageError> {
    enable_foreign_keys(connection)?;
    apply_schema(connection)
}
