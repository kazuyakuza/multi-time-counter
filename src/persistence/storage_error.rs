//! Typed storage errors.

use std::error::Error;
use std::fmt::{Display, Formatter};

const DEFAULT_CONSTRAINT_MESSAGE: &str = "constraint violated";

#[derive(Debug)]
pub enum StorageError {
    Sqlite(rusqlite::Error),
    ConstraintViolation { message: String },
    MissingRow { entity: &'static str },
    MalformedStoredValue { column: &'static str, value: String },
    UnsupportedSchemaVersion { found: i64, expected: i64 },
}

impl StorageError {
    pub fn from_rusqlite(error: rusqlite::Error) -> StorageError {
        match extract_constraint_message(&error) {
            Some(message) => StorageError::ConstraintViolation { message },
            None => StorageError::Sqlite(error),
        }
    }
}

fn extract_constraint_message(error: &rusqlite::Error) -> Option<String> {
    if is_constraint_violation(error) {
        Some(message_or_default(error))
    } else {
        None
    }
}

fn is_constraint_violation(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(ffi_error, _)
            if ffi_error.code == rusqlite::ErrorCode::ConstraintViolation
    )
}

fn message_or_default(error: &rusqlite::Error) -> String {
    match error {
        rusqlite::Error::SqliteFailure(_, message) => message
            .clone()
            .unwrap_or_else(|| DEFAULT_CONSTRAINT_MESSAGE.to_string()),
        _ => DEFAULT_CONSTRAINT_MESSAGE.to_string(),
    }
}

impl Display for StorageError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::Sqlite(error) => write!(formatter, "sqlite error: {error}"),
            StorageError::ConstraintViolation { message } => {
                write!(formatter, "constraint violation: {message}")
            }
            StorageError::MissingRow { entity } => write!(formatter, "missing {entity} row"),
            StorageError::MalformedStoredValue { column, value } => {
                write!(
                    formatter,
                    "malformed stored value in column {column}: {value}"
                )
            }
            StorageError::UnsupportedSchemaVersion { found, expected } => {
                write!(
                    formatter,
                    "unsupported schema version {found}; expected {expected}"
                )
            }
        }
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            StorageError::Sqlite(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_value_message_names_column_and_value() {
        let error = StorageError::MalformedStoredValue {
            column: "state",
            value: "bogus".to_string(),
        };
        let message = error.to_string();
        assert!(message.contains("state"));
        assert!(message.contains("bogus"));
    }

    #[test]
    fn missing_row_message_names_entity() {
        let error = StorageError::MissingRow { entity: "timer" };
        assert!(error.to_string().contains("timer"));
    }

    #[test]
    fn unsupported_version_message_names_both_versions() {
        let error = StorageError::UnsupportedSchemaVersion {
            found: 7,
            expected: 1,
        };
        let message = error.to_string();
        assert!(message.contains("7"));
        assert!(message.contains("1"));
    }

    #[test]
    fn constraint_failure_maps_to_constraint_violation() {
        let error = rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error {
                code: rusqlite::ErrorCode::ConstraintViolation,
                extended_code: 19,
            },
            Some("UNIQUE constraint failed".to_string()),
        );
        assert!(matches!(
            StorageError::from_rusqlite(error),
            StorageError::ConstraintViolation { message } if message == "UNIQUE constraint failed"
        ));
    }

    #[test]
    fn constraint_failure_without_message_uses_default() {
        let error = rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error {
                code: rusqlite::ErrorCode::ConstraintViolation,
                extended_code: 19,
            },
            None,
        );
        assert!(matches!(
            StorageError::from_rusqlite(error),
            StorageError::ConstraintViolation { message } if message == DEFAULT_CONSTRAINT_MESSAGE
        ));
    }

    #[test]
    fn no_rows_error_maps_to_sqlite_variant() {
        let error = StorageError::from_rusqlite(rusqlite::Error::QueryReturnedNoRows);
        assert!(matches!(error, StorageError::Sqlite(_)));
    }

    #[test]
    fn sqlite_variant_exposes_source() {
        let error = StorageError::Sqlite(rusqlite::Error::QueryReturnedNoRows);
        assert!(std::error::Error::source(&error).is_some());
    }

    #[test]
    fn malformed_variant_has_no_source() {
        let error = StorageError::MalformedStoredValue {
            column: "state",
            value: "bogus".to_string(),
        };
        assert!(std::error::Error::source(&error).is_none());
    }
}
