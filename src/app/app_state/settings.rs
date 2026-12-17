//! Private `AppState` child for the unified settings store (R12): cached frame
//! reads and the single granular save delegation. No timer reload, no file or
//! database access from a frame accessor.

use crate::settings::{AppSettings, SettingsError, SettingsUpdate};

use super::AppState;

impl AppState {
    /// Cached boot read; never queries SQLite or the portable file after boot.
    pub(crate) fn settings(&self) -> &AppSettings {
        self.settings_store.settings()
    }

    /// Delegates the dual save to the privately owned store; no timer reload.
    pub(crate) fn update_settings(&mut self, update: SettingsUpdate) -> Result<(), SettingsError> {
        self.settings_store.update(update)
    }
}
