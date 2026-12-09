//! Single-row checkpoint persistence.

use rusqlite::{params, Connection, OptionalExtension, Row};

use super::checkpoint_snapshot::CheckpointSnapshot;
use super::schema::prepare_connection;
use super::statements::{DELETE_CHECKPOINT_SQL, SELECT_CHECKPOINT_SQL, UPSERT_CHECKPOINT_SQL};
use super::storage_codes::{decode_state, decode_timestamp, encode_state, encode_timestamp};
use super::storage_error::StorageError;

const CHECKPOINT_ROW_ID: i64 = 1;

pub struct CheckpointRepository {
    connection: Connection,
}

impl CheckpointRepository {
    pub fn new(mut connection: Connection) -> Result<Self, StorageError> {
        prepare_connection(&mut connection)?;
        Ok(Self { connection })
    }

    pub fn save(&mut self, snapshot: CheckpointSnapshot) -> Result<(), StorageError> {
        self.connection
            .execute(
                UPSERT_CHECKPOINT_SQL,
                params![
                    CHECKPOINT_ROW_ID,
                    snapshot.active_timer_id,
                    encode_state(snapshot.snapshot_state),
                    encode_timestamp(snapshot.saved_at),
                ],
            )
            .map(|_| ())
            .map_err(StorageError::from_rusqlite)
    }

    pub fn load(&self) -> Result<Option<CheckpointSnapshot>, StorageError> {
        let raw = self
            .connection
            .query_row(
                SELECT_CHECKPOINT_SQL,
                params![CHECKPOINT_ROW_ID],
                read_checkpoint_columns,
            )
            .optional()
            .map_err(StorageError::from_rusqlite)?;
        raw.map(decode_checkpoint).transpose()
    }

    pub fn clear(&mut self) -> Result<(), StorageError> {
        self.connection
            .execute(DELETE_CHECKPOINT_SQL, params![CHECKPOINT_ROW_ID])
            .map(|_| ())
            .map_err(StorageError::from_rusqlite)
    }
}

fn read_checkpoint_columns(row: &Row<'_>) -> rusqlite::Result<(Option<i64>, String, String)> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
}

fn decode_checkpoint(
    columns: (Option<i64>, String, String),
) -> Result<CheckpointSnapshot, StorageError> {
    Ok(CheckpointSnapshot {
        active_timer_id: columns.0,
        snapshot_state: decode_state(&columns.1)?,
        saved_at: decode_timestamp("saved_at", &columns.2)?,
    })
}
