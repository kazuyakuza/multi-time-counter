//! In-memory tests for settings persistence.

use rusqlite::Connection;

use crate::persistence::{SettingsRepository, StorageError};

fn open_settings() -> SettingsRepository {
    SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

#[test]
fn missing_setting_returns_none() {
    assert!(open_settings().get("theme").unwrap().is_none());
}

#[test]
fn set_then_get_returns_value() {
    let mut repository = open_settings();
    repository.set("theme", "dark").unwrap();
    assert_eq!(repository.get("theme").unwrap(), Some("dark".to_string()));
}

#[test]
fn set_overwrites_existing_value() {
    let mut repository = open_settings();
    repository.set("theme", "dark").unwrap();
    repository.set("theme", "light").unwrap();
    assert_eq!(repository.get("theme").unwrap(), Some("light".to_string()));
}

#[test]
fn empty_key_is_rejected_as_constraint_violation() {
    let mut repository = open_settings();
    let result = repository.set("", "x");
    assert!(matches!(
        result,
        Err(StorageError::ConstraintViolation { .. })
    ));
}
