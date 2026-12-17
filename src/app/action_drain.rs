//! Egui-free post-render dispatcher: drains queued `TabAction`s against the
//! app state, the info-window sessions, the creation draft and the History
//! restore dialog state. Extracted from the shell (`tempus_deck_app`) so the
//! shell stays below the file limit. Clock reads: exactly one `now_unix()`
//! per drained CreateTimer or Apply; OpenInfo, SaveTimerDetails and the three
//! History Remove/Restore actions read no clock (R18/V77). `drain` returns
//! `repaint_required` per the Task 5 R18 matrix and never short-circuits.

use super::app_state::AppState;
use super::clock::now_unix;
use super::exit_behavior::ExitBehavior;
use super::history_restore_dialog_state::HistoryRestoreDialogState;
use super::info_window_state::InfoWindows;
use super::initial_time_draft::InitialTimeDraft;
use super::settings_session::SettingsSession;
use super::tabs::TabAction;
use crate::domain::{OffsetSegments, TimerAction};
use crate::persistence::{StoredTimer, TimerDetailsUpdate, TimerTransition, TimerUpdateError};

mod settings;

/// Param-object exception to the max-args rule: everything one drain owns.
pub struct ActionDrain<'a> {
    pub app_state: &'a mut AppState,
    pub initial_time_draft: &'a mut InitialTimeDraft,
    pub info_windows: &'a mut InfoWindows,
    pub history_restore_dialog: &'a mut HistoryRestoreDialogState,
    pub settings_session: &'a mut SettingsSession,
    pub exit_behavior: &'a mut ExitBehavior,
}

impl ActionDrain<'_> {
    /// Processes actions in queue order. After EVERY Create/Apply/Save
    /// outcome — success or defensive error recovery — open snapshots are
    /// synchronized (R18).
    pub fn drain(&mut self, actions: Vec<TabAction>) -> bool {
        let mut repaint_required = false;
        for tab_action in actions {
            repaint_required |= match tab_action {
                TabAction::CreateTimer { initial_segments } => self.drain_create(initial_segments),
                TabAction::Apply { timer_id, action } => self.drain_apply(timer_id, action),
                TabAction::OpenInfo { timer_id } => self.drain_open_info(timer_id),
                TabAction::SaveTimerDetails { update } => self.drain_save_details(update),
                TabAction::RemoveHistoryTimer { timer_id } => {
                    self.drain_remove_history_timer(timer_id)
                }
                TabAction::OpenHistoryRestoreDialog => self.drain_open_history_restore_dialog(),
                TabAction::RestoreRemovedHistoryTimers => {
                    self.drain_restore_removed_history_timers()
                }
                TabAction::UpdateSettings { update } => self.drain_settings_update(update),
            };
        }
        repaint_required
    }

    /// Existing create path: one drain-time `now` read; the draft resets to
    /// 00:00:00 ONLY after the full create/save/reload success (V44/V45);
    /// errors keep the draft and reload defensively.
    fn drain_create(&mut self, initial_segments: OffsetSegments) -> bool {
        let outcome = self.app_state.create_timer(now_unix(), initial_segments);
        let accepted = outcome.is_ok();
        if accepted {
            self.initial_time_draft.reset();
        }
        self.reload_on_error(&outcome);
        self.synchronize_info_windows();
        accepted
    }

    /// Existing apply path: one drain-time `now` read; pause/resume/stop
    /// refresh open snapshots without closing or moving windows (R13/V67).
    fn drain_apply(&mut self, timer_id: i64, action: TimerAction) -> bool {
        let outcome = self.app_state.apply(TimerTransition {
            timer_id,
            action,
            at: now_unix(),
        });
        let accepted = outcome.is_ok();
        self.reload_on_error(&outcome);
        self.synchronize_info_windows();
        accepted
    }

    /// Opens the session from in-memory state only; an unknown id is a
    /// silent no-op with NO DB read or error surface (R13/V66). Repeated
    /// opens are idempotent and never reset drafts/error/snapshot.
    fn drain_open_info(&mut self, timer_id: i64) -> bool {
        if let Some(stored_timer) = self.app_state.stored_timer_by_id(timer_id) {
            self.info_windows.open(stored_timer);
        }
        false
    }

    /// Name/comment-only update with NO clock read (R18/V77). Success:
    /// `update_details` already reloaded once — snapshots sync, then the
    /// saved session adopts canonical trimmed drafts and clears its error
    /// (V64). Failure: the full error display string goes to that window's
    /// inline error row, both raw drafts are preserved, the window stays
    /// open, and ONE defensive reload runs (R15/V65).
    fn drain_save_details(&mut self, update: TimerDetailsUpdate) -> bool {
        let timer_id = update.timer_id;
        let outcome = self.app_state.update_details(update);
        if let Err(error) = &outcome {
            self.info_windows
                .record_save_error(timer_id, error.to_string());
        }
        self.reload_on_error(&outcome);
        self.synchronize_info_windows();
        if outcome.is_ok() {
            self.info_windows.reconcile_saved_drafts(timer_id);
        }
        false
    }

    /// Remove: in-memory only; on `true` run the existing info-window
    /// synchronization so the now-invisible id's session closes (unsaved drafts
    /// discarded, no implicit save). On `false`: nothing else. No reload.
    fn drain_remove_history_timer(&mut self, timer_id: i64) -> bool {
        let row_moved = self.app_state.remove_history_timer(timer_id);
        if row_moved {
            self.synchronize_info_windows();
        }
        row_moved
    }

    /// Open dialog with the CURRENT removed count; a zero count stays closed.
    /// No timer sync, no reload, no clock read.
    fn drain_open_history_restore_dialog(&mut self) -> bool {
        let removed_count = self.app_state.removed_history_timer_count();
        self.history_restore_dialog.open(removed_count);
        false
    }

    /// Confirmed Restore: dismiss the dialog defensively, restore (its
    /// `StorageError` is ignored under the no-new-error-surface policy — the
    /// in-memory restore already happened), then synchronize info windows
    /// exactly once. No second reload.
    fn drain_restore_removed_history_timers(&mut self) -> bool {
        let repaint_required = self.app_state.removed_history_timer_count() != 0;
        self.history_restore_dialog.dismiss();
        let _ = self.app_state.restore_removed_history_timers();
        self.synchronize_info_windows();
        repaint_required
    }

    /// Common error path: one defensive reload attempt, outcome ignored
    /// (no logging dependency — established Wave 2 policy, R15).
    fn reload_on_error(&mut self, outcome: &Result<(), TimerUpdateError>) {
        if outcome.is_err() {
            let _ = self.app_state.reload_from_db();
        }
    }

    /// Snapshot synchronization (R13/R18): replaces only open sessions'
    /// presentation snapshots from the reloaded in-memory lists (active ∪
    /// stopped) and closes sessions whose id is genuinely absent. Unaffected
    /// timers are never cloned. Dirty drafts and save errors survive; only a
    /// successful save reconciles drafts (R15).
    fn synchronize_info_windows(&mut self) {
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

#[cfg(test)]
#[path = "action_drain_exit_tests.rs"]
mod exit_tests;

#[cfg(test)]
#[path = "action_drain_history_tests.rs"]
mod history_tests;

#[cfg(test)]
#[path = "action_drain_pause_all_tests.rs"]
mod pause_all_tests;

#[cfg(test)]
#[path = "action_drain_pause_all_test_helpers.rs"]
mod pause_all_test_helpers;

#[cfg(test)]
#[path = "action_drain_repaint_tests.rs"]
mod repaint_tests;
