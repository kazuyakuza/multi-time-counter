//! Private `AppState` child for the exit-behavior store (spec 3.3): exposes
//! only the cached boot behavior. No repository access beyond the store.

use crate::app::exit_behavior::ExitBehavior;

use super::AppState;

impl AppState {
    /// Cached boot read; never queries SQLite after construction (R2/R3).
    pub(crate) fn exit_behavior(&self) -> ExitBehavior {
        self.exit_behavior_store.behavior()
    }
}
