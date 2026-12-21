//! Egui-free post-render dispatcher: drains queued `TabAction`s against the
//! app state, the info-window sessions, the creation draft and the History
//! restore dialog state. Extracted from the shell (`tempus_deck_app`) so the
//! shell stays below the file limit. Clock reads: exactly one `now_unix()`
//! per drained CreateTimer or Apply; OpenInfo, SaveTimerDetails and the three
//! History Remove/Restore actions read no clock (R18/V77). `drain` returns
//! `repaint_required` per the Task 5 R18 matrix and never short-circuits.

use super::app_state::AppState;
use super::clock::now_unix;
use super::creation_rate_draft::CreationRateDraft;
use super::exit_behavior::ExitBehavior;
use super::history_restore_dialog_state::HistoryRestoreDialogState;
use super::info_window_state::InfoWindows;
use super::initial_time_draft::InitialTimeDraft;
use super::settings_session::SettingsSession;
use super::tabs::TabAction;
use super::timer_creation::TimerCreation;
use super::window_sizing::WindowOrientation;
use crate::domain::TimerAction;

#[cfg(test)]
use crate::domain::OffsetSegments;
use crate::persistence::{TimerDetailsUpdate, TimerTransition};

mod info_sync;
mod settings;

/// Param-object exception to the max-args rule: everything one drain owns.
pub struct ActionDrain<'a> {
    pub app_state: &'a mut AppState,
    pub initial_time_draft: &'a mut InitialTimeDraft,
    pub creation_rate_draft: &'a mut CreationRateDraft,
    pub info_windows: &'a mut InfoWindows,
    pub history_restore_dialog: &'a mut HistoryRestoreDialogState,
    pub settings_session: &'a mut SettingsSession,
    pub exit_behavior: &'a mut ExitBehavior,
    /// Accepted `SettingsUpdate::LayoutOrientation` reported to the shell;
    /// `Some(new)` only after the complete dual save succeeds, else `None`.
    pub orientation_switch: Option<WindowOrientation>,
}

impl ActionDrain<'_> {
    /// Processes actions in queue order. After EVERY Create/Apply/Save
    /// outcome — success or defensive error recovery — open snapshots are
    /// synchronized (R18).
    pub fn drain(&mut self, actions: Vec<TabAction>) -> bool {
        let mut repaint_required = false;
        for tab_action in actions {
            repaint_required |= match tab_action {
                TabAction::CreateTimer {
                    initial_segments,
                    hourly_rate,
                } => self.drain_create(TimerCreation {
                    initial_segments,
                    hourly_rate,
                }),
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

    /// Rated create path (R11): one drain-time `now` read; BOTH creation
    /// drafts reset to their seeded values ONLY after the full
    /// create/save/reload success (V44/V45); errors keep both drafts and
    /// reload defensively.
    fn drain_create(&mut self, creation: TimerCreation) -> bool {
        let outcome = self.app_state.create_rated_timer(now_unix(), creation);
        let accepted = outcome.is_ok();
        if accepted {
            self.reset_creation_drafts_after_success();
        }
        self.reload_on_error(&outcome);
        self.synchronize_info_windows();
        accepted
    }

    /// V44/V45 reset for BOTH creation drafts: initial time to 00:00:00 and
    /// the rate decision to checked + the current default amount (R9/R11).
    fn reset_creation_drafts_after_success(&mut self) {
        let default_rate_amount = self
            .app_state
            .settings()
            .hourly_rate_defaults()
            .rate()
            .amount();
        self.initial_time_draft.reset();
        self.creation_rate_draft.reset(default_rate_amount);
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

#[cfg(test)]
#[path = "action_drain_creation_tests.rs"]
mod creation_tests;
