//! Private `AppState` child for settings: exposes only the cached boot behavior
//! from the unified store. No repository access beyond the store.

use crate::settings::ExitBehavior;

use super::AppState;

impl AppState {
    /// Cached boot read; never queries SQLite after construction (R2/R3).
    pub(crate) fn exit_behavior(&self) -> ExitBehavior {
        self.settings_store.settings().exit_behavior()
    }
}
