//! Info-window helpers extracted from `action_drain.rs` for the 200-line cap:
//! the defensive reload-on-error path and the one post-outcome snapshot
//! synchronization. No clock read and no persistence write.

use super::ActionDrain;
use crate::persistence::{StoredTimer, TimerUpdateError};

impl ActionDrain<'_> {
    /// Common error path: one defensive reload attempt, outcome ignored
    /// (no logging dependency — established Wave 2 policy, R15).
    pub(super) fn reload_on_error(&mut self, outcome: &Result<(), TimerUpdateError>) {
        if outcome.is_err() {
            let _ = self.app_state.reload_from_db();
        }
    }

    /// Snapshot synchronization (R13/R18): replaces only open sessions'
    /// presentation snapshots from the reloaded in-memory lists (active ∪
    /// stopped) and closes sessions whose id is genuinely absent. Unaffected
    /// timers are never cloned. Dirty drafts and save errors survive; only a
    /// successful save reconciles drafts (R15).
    pub(super) fn synchronize_info_windows(&mut self) {
        let active = self.app_state.active_timers_newest_first();
        let stopped = self.app_state.stopped_timers();
        let stored_timers: Vec<&StoredTimer> = active.iter().chain(stopped.iter()).collect();
        let present_ids: Vec<i64> = stored_timers
            .iter()
            .map(|stored_timer| stored_timer.id())
            .collect();
        for stored_timer in stored_timers {
            if self.info_windows.is_open(stored_timer.id()) {
                self.info_windows
                    .refresh_snapshot(stored_timer.id(), stored_timer.timer().clone());
            }
        }
        self.info_windows.close_absent(&present_ids);
    }
}
