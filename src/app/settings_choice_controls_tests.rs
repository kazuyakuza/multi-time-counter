//! Egui-free HH/SS toggle-enabled matrix tests (R18.5). No egui context is
//! created; the named enabled helpers are exercised directly.

use crate::settings::HourlyRateDefaults;

use super::*;

#[test]
fn segment_toggle_enabled_matrix_never_allows_both_hidden() {
    let settings = AppSettings::default();
    let mut session = SettingsSession::new(&HourlyRateDefaults::default());
    let mut debounce = DebounceClock::new();
    let mut actions = Vec::new();
    let controls = SettingsChoiceControls {
        settings: &settings,
        session: &mut session,
        debounce: &mut debounce,
        actions: &mut actions,
    };
    let both_visible = SegmentVisibility::all_visible();
    let hours_only = SegmentVisibility::new(true, false).unwrap();
    let seconds_only = SegmentVisibility::new(false, true).unwrap();
    assert!(controls.hours_toggle_enabled(both_visible));
    assert!(controls.seconds_toggle_enabled(both_visible));
    assert!(!controls.hours_toggle_enabled(hours_only));
    assert!(controls.seconds_toggle_enabled(hours_only));
    assert!(controls.hours_toggle_enabled(seconds_only));
    assert!(!controls.seconds_toggle_enabled(seconds_only));
    assert!(controls.seconds_toggle_enabled(hours_only));
    assert!(SegmentVisibility::new(hours_only.shows_hours(), true).is_ok());
    assert!(controls.hours_toggle_enabled(seconds_only));
    assert!(SegmentVisibility::new(true, seconds_only.shows_seconds()).is_ok());
}
