use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::persistence::SettingsRepository;
use crate::settings::portable_settings::{read_portable_fields, PORTABLE_SETTINGS_FILE_NAME};
use crate::settings::settings_codec::{
    encode_snapshot, EXIT_BEHAVIOR_KEY, HOURLY_RATE_DEFAULT_RATE_KEY,
    HOURLY_RATE_DEFAULT_SYMBOL_KEY, HOURLY_RATE_MODE_KEY, LAYOUT_ORIENTATION_KEY,
    TIME_SEGMENT_VISIBILITY_KEY,
};
use crate::settings::test_helpers::{field_value, unique_settings_directory};
use crate::settings::{
    AppSettings, ExitBehavior, HourlyRateDefaults, LayoutOrientation, SettingsUpdate,
};
use crate::time::SegmentVisibility;

use super::*;

pub(super) const ALL_KEYS: [&str; 6] = [
    TIME_SEGMENT_VISIBILITY_KEY,
    LAYOUT_ORIENTATION_KEY,
    EXIT_BEHAVIOR_KEY,
    HOURLY_RATE_MODE_KEY,
    HOURLY_RATE_DEFAULT_SYMBOL_KEY,
    HOURLY_RATE_DEFAULT_RATE_KEY,
];

pub(super) fn in_memory_settings() -> SettingsRepository {
    SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

pub(super) fn portable_path(directory: &Path) -> PathBuf {
    directory.join(PORTABLE_SETTINGS_FILE_NAME)
}

fn all_updates() -> Vec<SettingsUpdate> {
    vec![
        SettingsUpdate::SegmentVisibility(SegmentVisibility::new(true, false).unwrap()),
        SettingsUpdate::LayoutOrientation(LayoutOrientation::Horizontal),
        SettingsUpdate::ExitBehavior(ExitBehavior::StopAll),
        SettingsUpdate::HourlyRateMode(true),
        SettingsUpdate::HourlyRateDefaults(HourlyRateDefaults::new("€", 5.0).unwrap()),
    ]
}

#[test]
fn empty_sources_boot_yields_exact_defaults_and_writes_nothing() {
    let directory = unique_settings_directory("store");
    let path = portable_path(&directory);
    let store = AppSettingsStore::boot(in_memory_settings(), path.clone()).unwrap();
    assert_eq!(store.settings(), &AppSettings::default());
    let AppSettingsStore { repository, .. } = store;
    for key in ALL_KEYS {
        assert_eq!(repository.get(key).unwrap(), None);
    }
    assert!(!path.exists());
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn every_granular_update_round_trips_and_writes_both_backends() {
    for update in all_updates() {
        let directory = unique_settings_directory("store");
        let path = portable_path(&directory);
        let mut store = AppSettingsStore::boot(in_memory_settings(), path.clone()).unwrap();
        store.update(update.clone()).unwrap();
        let mut expected = AppSettings::default();
        expected.apply_update(&update);
        assert_eq!(store.settings(), &expected);
        let AppSettingsStore { repository, .. } = store;
        let fields = read_portable_fields(&path);
        for (key, value) in encode_snapshot(&expected) {
            assert_eq!(repository.get(&key).unwrap(), Some(value.clone()));
            assert_eq!(field_value(&fields, &key), Some(value.as_str()));
        }
        let reconstructed = AppSettingsStore::boot(repository, path).unwrap();
        assert_eq!(reconstructed.settings(), &expected);
        std::fs::remove_dir_all(&directory).unwrap();
    }
}

#[test]
fn cached_read_is_isolated_after_boot() {
    let directory = unique_settings_directory("store");
    let store = AppSettingsStore::boot(in_memory_settings(), portable_path(&directory)).unwrap();
    let AppSettingsStore {
        repository,
        portable_path,
        settings,
    } = store;
    let mut repository = repository;
    repository
        .set(LAYOUT_ORIENTATION_KEY, "horizontal")
        .unwrap();
    assert_eq!(settings.layout_orientation(), LayoutOrientation::Vertical);
    let reconstructed = AppSettingsStore::boot(repository, portable_path).unwrap();
    assert_eq!(
        reconstructed.settings().layout_orientation(),
        LayoutOrientation::Horizontal
    );
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn portable_file_wins_per_field_over_db() {
    let directory = unique_settings_directory("store");
    let path = portable_path(&directory);
    let mut repository = in_memory_settings();
    repository.set(LAYOUT_ORIENTATION_KEY, "vertical").unwrap();
    std::fs::write(&path, "version=1\nlayout.orientation=horizontal\n").unwrap();
    let store = AppSettingsStore::boot(repository, path).unwrap();
    assert_eq!(
        store.settings().layout_orientation(),
        LayoutOrientation::Horizontal
    );
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn db_supplies_fields_the_file_lacks_and_defaults_fill_the_rest() {
    let directory = unique_settings_directory("store");
    let path = portable_path(&directory);
    let mut repository = in_memory_settings();
    repository
        .set(LAYOUT_ORIENTATION_KEY, "horizontal")
        .unwrap();
    std::fs::write(&path, "version=1\nexit.behavior=stop_all\n").unwrap();
    let store = AppSettingsStore::boot(repository, path).unwrap();
    assert_eq!(store.settings().exit_behavior(), ExitBehavior::StopAll);
    assert_eq!(
        store.settings().layout_orientation(),
        LayoutOrientation::Horizontal
    );
    assert_eq!(
        store.settings().segment_visibility(),
        SegmentVisibility::all_visible()
    );
    let AppSettingsStore { repository, .. } = store;
    assert_eq!(repository.get(EXIT_BEHAVIOR_KEY).unwrap(), None);
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn malformed_file_falls_back_to_db() {
    let directory = unique_settings_directory("store");
    let path = portable_path(&directory);
    let mut repository = in_memory_settings();
    repository
        .set(LAYOUT_ORIENTATION_KEY, "horizontal")
        .unwrap();
    std::fs::write(&path, "version=2\nlayout.orientation=vertical\n").unwrap();
    let store = AppSettingsStore::boot(repository, path).unwrap();
    assert_eq!(
        store.settings().layout_orientation(),
        LayoutOrientation::Horizontal
    );
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn invalid_file_values_fall_back_to_db() {
    let directory = unique_settings_directory("store");
    let path = portable_path(&directory);
    let mut repository = in_memory_settings();
    repository
        .set(LAYOUT_ORIENTATION_KEY, "horizontal")
        .unwrap();
    repository.set(HOURLY_RATE_DEFAULT_SYMBOL_KEY, "€").unwrap();
    let text = "version=1\nlayout.orientation=sideways\nhourly_rate.default_symbol=a\u{7}b\n";
    std::fs::write(&path, text).unwrap();
    let store = AppSettingsStore::boot(repository, path).unwrap();
    assert_eq!(
        store.settings().layout_orientation(),
        LayoutOrientation::Horizontal
    );
    assert_eq!(store.settings().hourly_rate_defaults().symbol(), "€");
    std::fs::remove_dir_all(&directory).unwrap();
}
