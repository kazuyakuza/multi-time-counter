//! Settings drain arm: one granular update, cached-copy refresh on success,
//! inline error on failure. No clock read, timer reload or retry.

use crate::settings::{SettingsError, SettingsUpdate};

use super::super::window_sizing::WindowOrientation;
use super::ActionDrain;

impl ActionDrain<'_> {
    /// Success and failure both require a follow-up frame (R17): success
    /// changes resolved state, failure changes the inline error row.
    pub(super) fn drain_settings_update(&mut self, update: SettingsUpdate) -> bool {
        let updates_defaults = matches!(update, SettingsUpdate::HourlyRateDefaults(_));
        let orientation_update = orientation_update_of(&update);
        let outcome = self.app_state.update_settings(update);
        match outcome {
            Ok(()) => {
                self.handle_settings_success(updates_defaults);
                if orientation_update.is_some() {
                    self.orientation_switch = orientation_update;
                }
            }
            Err(error) => self.handle_settings_failure(error),
        }
        true
    }

    fn handle_settings_success(&mut self, updates_defaults: bool) {
        *self.exit_behavior = self.app_state.exit_behavior();
        self.settings_session.clear_error();
        if updates_defaults {
            let default_rate_amount = self.cached_default_rate_amount();
            self.settings_session
                .reconcile_defaults(self.app_state.settings().hourly_rate_defaults());
            self.creation_rate_draft.reconcile_rate(default_rate_amount);
        }
    }

    fn handle_settings_failure(&mut self, error: SettingsError) {
        self.settings_session.record_error(error.to_string());
    }

    /// The current cached default hourly-rate amount. Shared by the
    /// defaults-save reconcile arm and the post-create draft reset (R9/R11).
    pub(super) fn cached_default_rate_amount(&self) -> f64 {
        self.app_state
            .settings()
            .hourly_rate_defaults()
            .rate()
            .amount()
    }
}

/// The orientation carried by a layout update; reported to the shell only
/// after the full dual save succeeds.
fn orientation_update_of(update: &SettingsUpdate) -> Option<WindowOrientation> {
    match update {
        SettingsUpdate::LayoutOrientation(orientation) => Some(*orientation),
        _ => None,
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod settings_tests;

#[cfg(test)]
#[path = "settings_rate_tests.rs"]
mod rate_tests;

#[cfg(test)]
#[path = "settings_test_helpers.rs"]
mod settings_test_helpers;

#[cfg(test)]
#[path = "orientation_switch_tests.rs"]
mod orientation_switch_tests;
