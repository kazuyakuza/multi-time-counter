//! One resolved settings snapshot with private fields and read-only accessors.
//! Granular `SettingsUpdate` application changes exactly one field; no
//! persistence or UI lives here.

use crate::settings::{ExitBehavior, HourlyRateDefaults, LayoutOrientation};
use crate::time::SegmentVisibility;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AppSettings {
    segment_visibility: SegmentVisibility,
    layout_orientation: LayoutOrientation,
    exit_behavior: ExitBehavior,
    hourly_rate_mode_enabled: bool,
    hourly_rate_defaults: HourlyRateDefaults,
}

/// Parameter object for multi-field construction (max-args rule).
pub(crate) struct AppSettingsParts {
    pub segment_visibility: SegmentVisibility,
    pub layout_orientation: LayoutOrientation,
    pub exit_behavior: ExitBehavior,
    pub hourly_rate_mode_enabled: bool,
    pub hourly_rate_defaults: HourlyRateDefaults,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            segment_visibility: SegmentVisibility::all_visible(),
            layout_orientation: LayoutOrientation::Vertical,
            exit_behavior: ExitBehavior::Notify,
            hourly_rate_mode_enabled: false,
            hourly_rate_defaults: HourlyRateDefaults::default(),
        }
    }
}

impl AppSettings {
    pub(crate) fn from_parts(parts: AppSettingsParts) -> Self {
        Self {
            segment_visibility: parts.segment_visibility,
            layout_orientation: parts.layout_orientation,
            exit_behavior: parts.exit_behavior,
            hourly_rate_mode_enabled: parts.hourly_rate_mode_enabled,
            hourly_rate_defaults: parts.hourly_rate_defaults,
        }
    }

    /// Applies one granular change to a cloned candidate in queue order.
    pub(crate) fn apply_update(&mut self, update: &SettingsUpdate) {
        match update {
            SettingsUpdate::SegmentVisibility(value) => self.segment_visibility = *value,
            SettingsUpdate::LayoutOrientation(value) => self.layout_orientation = *value,
            SettingsUpdate::ExitBehavior(value) => self.exit_behavior = *value,
            SettingsUpdate::HourlyRateMode(value) => self.hourly_rate_mode_enabled = *value,
            SettingsUpdate::HourlyRateDefaults(value) => {
                self.hourly_rate_defaults = value.clone();
            }
        }
    }

    pub(crate) fn segment_visibility(&self) -> SegmentVisibility {
        self.segment_visibility
    }

    pub(crate) fn layout_orientation(&self) -> LayoutOrientation {
        self.layout_orientation
    }

    pub(crate) fn exit_behavior(&self) -> ExitBehavior {
        self.exit_behavior
    }

    pub(crate) fn hourly_rate_mode_enabled(&self) -> bool {
        self.hourly_rate_mode_enabled
    }

    pub(crate) fn hourly_rate_defaults(&self) -> &HourlyRateDefaults {
        &self.hourly_rate_defaults
    }
}

/// The complete payload set; values are copies captured at click time.
#[derive(Clone, Debug)]
pub(crate) enum SettingsUpdate {
    SegmentVisibility(SegmentVisibility),
    LayoutOrientation(LayoutOrientation),
    ExitBehavior(ExitBehavior),
    HourlyRateMode(bool),
    HourlyRateDefaults(HourlyRateDefaults),
}

#[cfg(test)]
#[path = "app_settings_tests.rs"]
mod tests;
