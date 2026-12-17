use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::domain::SegmentVisibility;
use crate::settings::settings_codec::{
    encode_snapshot, HOURLY_RATE_DEFAULT_SYMBOL_KEY, LAYOUT_ORIENTATION_KEY,
};
use crate::settings::{
    AppSettings, AppSettingsParts, ExitBehavior, HourlyRateDefaults, LayoutOrientation,
};

use super::*;

fn unique_settings_directory() -> PathBuf {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let directory = PathBuf::from("target/settings-tests")
        .join(format!("test-{}-{}", std::process::id(), id));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

fn custom_settings() -> AppSettings {
    AppSettings::from_parts(AppSettingsParts {
        segment_visibility: SegmentVisibility::new(true, false).unwrap(),
        layout_orientation: LayoutOrientation::Horizontal,
        exit_behavior: ExitBehavior::StopAll,
        hourly_rate_mode_enabled: true,
        hourly_rate_defaults: HourlyRateDefaults::new("€", 12.5).unwrap(),
    })
}

fn field_value<'a>(fields: &'a [(String, String)], key: &str) -> Option<&'a str> {
    fields
        .iter()
        .rev()
        .find(|(field_key, _)| field_key == key)
        .map(|(_, value)| value.as_str())
}

#[test]
fn resolve_prefers_exe_directory() {
    let resolved = resolve_settings_file(Some(Path::new("C:\\exe")), Some("C:\\appdata"));
    assert_eq!(
        resolved,
        Path::new("C:\\exe").join(PORTABLE_SETTINGS_FILE_NAME)
    );
}

#[test]
fn resolve_falls_back_to_appdata_tempusdeck() {
    let resolved = resolve_settings_file(None, Some("C:\\fake"));
    assert_eq!(
        resolved,
        PathBuf::from("C:\\fake")
            .join(APP_DIR_NAME)
            .join(PORTABLE_SETTINGS_FILE_NAME)
    );
}

#[test]
fn resolve_blank_appdata_falls_back_to_current_directory() {
    let expected = PathBuf::from(".").join(PORTABLE_SETTINGS_FILE_NAME);
    assert_eq!(resolve_settings_file(None, None), expected);
    assert_eq!(resolve_settings_file(None, Some("   ")), expected);
}

#[test]
fn parse_accepts_canonical_file_and_crlf() {
    let lf = "version=1\nlayout.orientation=horizontal\n";
    let crlf = "version=1\r\nlayout.orientation=horizontal\r\n";
    assert_eq!(parse_portable_text(lf), parse_portable_text(crlf));
    assert_eq!(
        field_value(&parse_portable_text(lf).unwrap(), LAYOUT_ORIENTATION_KEY),
        Some("horizontal")
    );
}

#[test]
fn parse_rejects_missing_or_unknown_version_header() {
    assert_eq!(parse_portable_text(""), None);
    assert_eq!(parse_portable_text("layout.orientation=vertical\n"), None);
    assert_eq!(parse_portable_text("version=2\n"), None);
}

#[test]
fn parse_ignores_unknown_keys_and_malformed_lines() {
    let text = "version=1\nno-equals-here\nunknown.key=xyz\nlayout.orientation=horizontal\n\n";
    let fields = parse_portable_text(text).unwrap();
    assert_eq!(fields.len(), 2);
    assert_eq!(
        field_value(&fields, LAYOUT_ORIENTATION_KEY),
        Some("horizontal")
    );
}

#[test]
fn parse_duplicate_keys_last_wins() {
    let text = "version=1\nlayout.orientation=vertical\nlayout.orientation=horizontal\n";
    let fields = parse_portable_text(text).unwrap();
    assert_eq!(
        field_value(&fields, LAYOUT_ORIENTATION_KEY),
        Some("horizontal")
    );
}

#[test]
fn parse_value_may_contain_equals_sign() {
    let text = "version=1\nhourly_rate.default_symbol==\nhourly_rate.default_symbol=a=b\n";
    let fields = parse_portable_text(text).unwrap();
    assert_eq!(
        field_value(&fields, HOURLY_RATE_DEFAULT_SYMBOL_KEY),
        Some("a=b")
    );
}

#[test]
fn write_read_round_trip_full_snapshot() {
    let directory = unique_settings_directory();
    let path = directory.join(PORTABLE_SETTINGS_FILE_NAME);
    let settings = custom_settings();
    write_portable_snapshot(&path, &settings).unwrap();
    let fields = read_portable_fields(&path);
    for (key, value) in encode_snapshot(&settings) {
        assert_eq!(field_value(&fields, &key), Some(value.as_str()));
    }
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn write_replaces_previous_snapshot_completely() {
    let directory = unique_settings_directory();
    let path = directory.join(PORTABLE_SETTINGS_FILE_NAME);
    write_portable_snapshot(&path, &AppSettings::default()).unwrap();
    let settings = custom_settings();
    write_portable_snapshot(&path, &settings).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 7);
    assert!(!text.contains("hh:mm:ss"));
    assert!(!text.contains("vertical"));
    assert!(!text.contains("notify"));
    for (_, value) in encode_snapshot(&settings) {
        assert!(text.contains(&format!("={value}\n")));
    }
    std::fs::remove_dir_all(&directory).unwrap();
}
