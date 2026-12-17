//! Settings drain arm: one granular update, cached-copy refresh on success,
//! inline error on failure. No clock read, timer reload or retry.

use crate::settings::{SettingsError, SettingsUpdate};

use super::ActionDrain;

impl ActionDrain<'_> {
    /// Success and failure both require a follow-up frame (R17): success
    /// changes resolved state, failure changes the inline error row.
    pub(super) fn drain_settings_update(&mut self, update: SettingsUpdate) -> bool {
        let updates_defaults = matches!(update, SettingsUpdate::HourlyRateDefaults(_));
        let outcome = self.app_state.update_settings(update);
        match outcome {
            Ok(()) => self.handle_settings_success(updates_defaults),
            Err(error) => self.handle_settings_failure(error),
        }
        true
    }

    fn handle_settings_success(&mut self, updates_defaults: bool) {
        *self.exit_behavior = self.app_state.exit_behavior();
        self.settings_session.clear_error();
        if updates_defaults {
            self.settings_session
                .reconcile_defaults(self.app_state.settings().hourly_rate_defaults());
        }
    }

    fn handle_settings_failure(&mut self, error: SettingsError) {
        self.settings_session.record_error(error.to_string());
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod settings_tests;

#[cfg(test)]
#[path = "settings_rate_tests.rs"]
mod rate_tests;
