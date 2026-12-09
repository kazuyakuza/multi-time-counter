//! Settings key/value persistence.

use rusqlite::{params, Connection, OptionalExtension};

use super::schema::prepare_connection;
use super::statements::{SELECT_SETTING_VALUE_SQL, UPSERT_SETTING_SQL};
use super::storage_error::StorageError;

pub struct SettingsRepository {
    connection: Connection,
}

impl SettingsRepository {
    pub fn new(mut connection: Connection) -> Result<Self, StorageError> {
        prepare_connection(&mut connection)?;
        Ok(Self { connection })
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.connection
            .query_row(SELECT_SETTING_VALUE_SQL, params![key], |row| {
                row.get::<_, String>(0)
            })
            .optional()
            .map_err(StorageError::from_rusqlite)
    }

    pub fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.connection
            .execute(UPSERT_SETTING_SQL, params![key, value])
            .map(|_| ())
            .map_err(StorageError::from_rusqlite)
    }
}
