//! Thin real `egui::Modal` renderer for the one-shot crash-recovery notice
//! (Task 2, R9–R13): exact text, Restore→Pause-all row, deferred per-id Pause
//! actions, one-shot Pause-all focus, independent debounce gates and
//! backdrop/Escape dismissal. No repository, AppState or domain mutation.

use eframe::egui;

use super::crash_recovery_dialog_state::CrashRecoveryDialogState;
use super::debounce::DebounceClock;
use super::style;
use super::tabs::TabAction;
use crate::domain::TimerAction;
use crate::persistence::StoredTimer;

/// Param-object exception to the max-args rule: everything one modal frame
/// needs. `running_timers` is the LIVE RUNNING-only slice; ids are captured
/// ONLY on an accepted Pause-all click (no per-frame allocation, R15).
pub struct CrashRecoveryDialogView<'a> {
    pub state: &'a mut CrashRecoveryDialogState,
    pub running_timers: &'a [StoredTimer],
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl CrashRecoveryDialogView<'_> {
    pub fn show(&mut self, ctx: &egui::Context) {
        let modal_response = egui::Modal::new(egui::Id::new("crash_recovery_restore"))
            .show(ctx, |modal_ui| self.render_content(modal_ui));
        if modal_response.should_close() {
            self.state.dismiss();
        }
    }

    /// Fixed content order (R9): two Body labels, one style-token gap, ONE
    /// horizontal_wrapped row — full-word `Restore` first, then `Pause all`.
    fn render_content(&mut self, modal_ui: &mut egui::Ui) {
        modal_ui.label("TempusDeck did not close cleanly.");
        modal_ui.label("Restore running timers from their saved timestamps?");
        modal_ui.add_space(style::CRASH_RECOVERY_DIALOG_SPACING);
        modal_ui.horizontal_wrapped(|row| {
            self.render_restore_button(row);
            self.render_pause_all_button(row);
        });
    }

    /// Restore = acknowledge only (R10): mark gate → confirm → no action.
    fn render_restore_button(&mut self, row: &mut egui::Ui) {
        let enabled = self.debounce.allow_crash_restore();
        let response = row.add_enabled(enabled, egui::Button::new("Restore"));
        if response.clicked() {
            self.debounce.mark_crash_restore_used();
            self.state.confirm_restore();
        }
    }

    /// Pause all is the sole state-changing fallback (R11); the one-shot
    /// initial focus goes here (R12).
    fn render_pause_all_button(&mut self, row: &mut egui::Ui) {
        let enabled = self.debounce.allow_crash_pause_all();
        let response = row.add_enabled(enabled, egui::Button::new("Pause all"));
        if self.state.take_pause_all_focus_request() {
            response.request_focus();
        }
        if response.clicked() {
            self.debounce.mark_crash_pause_all_used();
            if self.state.confirm_pause_all() {
                self.queue_pause_all();
            }
        }
    }

    /// One existing `Apply(Pause)` per click-time RUNNING id in slice order
    /// (ascending persisted creation id); no new TabAction, no debounce
    /// marking per timer (R11).
    fn queue_pause_all(&mut self) {
        let running_ids: Vec<i64> = self.running_timers.iter().map(StoredTimer::id).collect();
        for timer_id in running_ids {
            self.actions.push(TabAction::Apply {
                timer_id,
                action: TimerAction::Pause,
            });
        }
    }
}
