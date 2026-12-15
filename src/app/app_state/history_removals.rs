//! Session-only History removals: a private in-memory temp vector of stopped
//! timers hidden from the visible History list, with no persistence and no
//! database writes. A private child of `app_state` so it can move rows out of
//! `stopped_timers` without widening that field's visibility.

use std::collections::HashSet;

use crate::domain::UnixSeconds;
use crate::persistence::{StorageError, StoredTimer};

use super::AppState;

#[derive(Default)]
pub(super) struct HistoryRemovals {
    removed: Vec<StoredTimer>,
}

impl HistoryRemovals {
    pub(super) fn partition_stopped_rows(&mut self, loaded: Vec<StoredTimer>) -> Vec<StoredTimer> {
        if self.removed.is_empty() {
            return loaded;
        }
        let removed_ids: HashSet<i64> = self.removed.iter().map(StoredTimer::id).collect();
        let mut visible = Vec::new();
        let mut replacement = Vec::new();
        for stored_timer in loaded {
            if removed_ids.contains(&stored_timer.id()) {
                replacement.push(stored_timer);
            } else {
                visible.push(stored_timer);
            }
        }
        self.removed = replacement;
        visible
    }
}

impl AppState {
    pub(crate) fn removed_history_timer_count(&self) -> usize {
        self.history_removals.removed.len()
    }

    pub(crate) fn remove_history_timer(&mut self, timer_id: i64) -> bool {
        let Some(position) = visible_position(self, timer_id) else {
            return false;
        };
        if already_removed(self, timer_id) {
            return false;
        }
        let stored_timer = self.stopped_timers.remove(position);
        self.history_removals.removed.push(stored_timer);
        true
    }

    pub(crate) fn restore_removed_history_timers(&mut self) -> Result<(), StorageError> {
        if self.history_removals.removed.is_empty() {
            return Ok(());
        }
        let removed = std::mem::take(&mut self.history_removals.removed);
        self.append_not_already_visible(removed);
        self.sort_visible_history_newest_first();
        self.reload_from_db()
    }

    fn append_not_already_visible(&mut self, removed: Vec<StoredTimer>) {
        for stored_timer in removed {
            if !self.is_id_visible(stored_timer.id()) {
                self.stopped_timers.push(stored_timer);
            }
        }
    }

    fn is_id_visible(&self, timer_id: i64) -> bool {
        visible_position(self, timer_id).is_some()
    }

    fn sort_visible_history_newest_first(&mut self) {
        self.stopped_timers.sort_unstable_by(|left, right| {
            history_position_key(right).cmp(&history_position_key(left))
        });
    }
}

fn visible_position(state: &AppState, timer_id: i64) -> Option<usize> {
    state
        .stopped_timers
        .iter()
        .position(|stored_timer| stored_timer.id() == timer_id)
}

fn already_removed(state: &AppState, timer_id: i64) -> bool {
    state
        .history_removals
        .removed
        .iter()
        .any(|stored_timer| stored_timer.id() == timer_id)
}

fn history_position_key(stored_timer: &StoredTimer) -> (Option<UnixSeconds>, i64) {
    (stored_timer.timer().stopped_at(), stored_timer.id())
}
