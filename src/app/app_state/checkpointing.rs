//! Private `AppState` child for crash-checkpoint operations (spec 3.3): the
//! cached boot staleness, the post-drain due-save and the clean-exit clear.
//! Delegates all persistence to the owned `CheckpointStore`; no repository
//! read, no timer-list reload.

use crate::domain::UnixSeconds;
use crate::persistence::StorageError;

use super::AppState;

impl AppState {
    /// Cached boot decision only; never recomputed (R3/R8).
    pub(crate) fn stale_crash_checkpoint_exists(&self) -> bool {
        self.checkpoint_store.startup_crash_checkpoint().is_some()
    }

    /// Captures `has_running_timers()` from the in-memory RUNNING slice, then
    /// delegates; no timer-list reload and no repository read (R5).
    pub(crate) fn save_checkpoint_if_due(
        &mut self,
        now: UnixSeconds,
    ) -> Result<bool, StorageError> {
        let has_running_timers = self.has_running_timers();
        self.checkpoint_store.save_if_due(has_running_timers, now)
    }

    /// The sole clean-exit clear delegate (R7).
    pub(crate) fn clear_checkpoint(&mut self) -> Result<(), StorageError> {
        self.checkpoint_store.clear()
    }
}
