use crate::domain::SegmentVisibility;
use crate::settings::{ExitBehavior, HourlyRateDefaults, LayoutOrientation};

use super::*;

#[test]
fn default_settings_are_exact() {
    let settings = AppSettings::default();
    assert_eq!(
        settings.segment_visibility(),
        SegmentVisibility::all_visible()
    );
    assert_eq!(settings.layout_orientation(), LayoutOrientation::Vertical);
    assert_eq!(settings.exit_behavior(), ExitBehavior::Notify);
    assert!(!settings.hourly_rate_mode_enabled());
    assert_eq!(
        settings.hourly_rate_defaults(),
        &HourlyRateDefaults::default()
    );
    assert_eq!(settings.hourly_rate_defaults().symbol(), "¤");
    assert_eq!(settings.hourly_rate_defaults().rate().amount(), 0.0);
}

fn field_differs(before: &AppSettings, after: &AppSettings, index: usize) -> bool {
    match index {
        0 => before.segment_visibility() != after.segment_visibility(),
        1 => before.layout_orientation() != after.layout_orientation(),
        2 => before.exit_behavior() != after.exit_behavior(),
        3 => before.hourly_rate_mode_enabled() != after.hourly_rate_mode_enabled(),
        4 => before.hourly_rate_defaults() != after.hourly_rate_defaults(),
        _ => unreachable!("only five fields exist"),
    }
}

#[test]
fn settings_update_application_is_granular() {
    let baseline = AppSettings::default();
    let cases = [
        (
            0,
            SettingsUpdate::SegmentVisibility(SegmentVisibility::new(true, false).unwrap()),
        ),
        (
            1,
            SettingsUpdate::LayoutOrientation(LayoutOrientation::Horizontal),
        ),
        (2, SettingsUpdate::ExitBehavior(ExitBehavior::StopAll)),
        (3, SettingsUpdate::HourlyRateMode(true)),
        (
            4,
            SettingsUpdate::HourlyRateDefaults(HourlyRateDefaults::new("€", 5.0).unwrap()),
        ),
    ];
    for (expected_index, update) in cases {
        let mut candidate = baseline.clone();
        candidate.apply_update(&update);
        let changed: Vec<usize> = (0..5)
            .filter(|index| field_differs(&baseline, &candidate, *index))
            .collect();
        assert_eq!(changed, vec![expected_index]);
    }
}

#[test]
fn cloned_snapshot_is_independent() {
    let original = AppSettings::default();
    let mut clone = original.clone();
    clone.apply_update(&SettingsUpdate::HourlyRateMode(true));
    assert!(!original.hourly_rate_mode_enabled());
    assert!(clone.hourly_rate_mode_enabled());
}
