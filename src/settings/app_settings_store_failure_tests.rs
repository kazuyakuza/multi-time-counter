use rusqlite::Connection;

use crate::persistence::SettingsRepository;
use crate::settings::portable_settings::read_portable_fields;
use crate::settings::settings_codec::EXIT_BEHAVIOR_KEY;
use crate::settings::{ExitBehavior, SettingsError, SettingsUpdate};

use super::tests::{in_memory_settings, portable_path, ALL_KEYS};
use super::*;
use crate::settings::test_helpers::{field_value, unique_settings_directory};

fn read_only_settings() -> SettingsRepository {
    let mut connection = Connection::open_in_memory().unwrap();
    crate::persistence::apply_schema(&mut connection).unwrap();
    connection.execute_batch("PRAGMA query_only = ON;").unwrap();
    SettingsRepository::new(connection).unwrap()
}

fn settings_without_table() -> SettingsRepository {
    let mut connection = Connection::open_in_memory().unwrap();
    crate::persistence::apply_schema(&mut connection).unwrap();
    connection.execute_batch("DROP TABLE settings;").unwrap();
    SettingsRepository::new(connection).unwrap()
}

#[test]
fn db_read_failure_at_boot_is_fatal() {
    let directory = unique_settings_directory("store");
    let result = AppSettingsStore::boot(settings_without_table(), portable_path(&directory));
    assert!(matches!(result, Err(SettingsError::DatabaseRead(_))));
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn portable_write_failure_preserves_cache() {
    let directory = unique_settings_directory("store");
    let blocked = directory.join("blocked");
    std::fs::create_dir_all(&blocked).unwrap();
    let mut store = AppSettingsStore::boot(in_memory_settings(), blocked).unwrap();
    let before = store.settings().clone();
    let result = store.update(SettingsUpdate::HourlyRateMode(true));
    assert!(matches!(result, Err(SettingsError::PortableWrite(_))));
    assert_eq!(store.settings(), &before);
    let AppSettingsStore { repository, .. } = store;
    for key in ALL_KEYS {
        assert_eq!(repository.get(key).unwrap(), None);
    }
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn db_write_failure_preserves_cache_but_file_is_newer() {
    let directory = unique_settings_directory("store");
    let path = portable_path(&directory);
    let mut store = AppSettingsStore::boot(read_only_settings(), path.clone()).unwrap();
    let before = store.settings().clone();
    let result = store.update(SettingsUpdate::ExitBehavior(ExitBehavior::StopAll));
    assert!(matches!(result, Err(SettingsError::DatabaseWrite(_))));
    assert_eq!(store.settings(), &before);
    let fields = read_portable_fields(&path);
    assert_eq!(field_value(&fields, EXIT_BEHAVIOR_KEY), Some("stop_all"));
    let fresh = AppSettingsStore::boot(in_memory_settings(), path).unwrap();
    assert_eq!(fresh.settings().exit_behavior(), ExitBehavior::StopAll);
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn second_success_after_failure_rewrites_both_backends() {
    let directory = unique_settings_directory("store");
    let path = portable_path(&directory);
    let mut failed = AppSettingsStore::boot(read_only_settings(), path.clone()).unwrap();
    assert!(failed
        .update(SettingsUpdate::ExitBehavior(ExitBehavior::StopAll))
        .is_err());
    let mut recovered = AppSettingsStore::boot(in_memory_settings(), path).unwrap();
    assert_eq!(recovered.settings().exit_behavior(), ExitBehavior::StopAll);
    recovered
        .update(SettingsUpdate::ExitBehavior(ExitBehavior::Close))
        .unwrap();
    let AppSettingsStore { repository, .. } = recovered;
    assert_eq!(
        repository.get(EXIT_BEHAVIOR_KEY).unwrap(),
        Some("close".to_string())
    );
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn duplicate_keys_and_unknown_keys_survive_boot() {
    let directory = unique_settings_directory("store");
    let path = portable_path(&directory);
    std::fs::write(
        &path,
        "version=1\nlayout.orientation=vertical\nlayout.orientation=horizontal\nunknown.key=x\n",
    )
    .unwrap();
    let store = AppSettingsStore::boot(in_memory_settings(), path).unwrap();
    assert_eq!(
        store.settings().layout_orientation(),
        crate::settings::LayoutOrientation::Horizontal
    );
    std::fs::remove_dir_all(&directory).unwrap();
}
