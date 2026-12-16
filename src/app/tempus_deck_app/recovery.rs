//! Private shell child for Task 2 crash-recovery orchestration: crash-modal
//! construction, the post-drain due-save/error report and the clean-exit
//! checkpoint clear. Child-module access keeps the shell fields private and
//! the parent below the file cap (spec R17).

use eframe::egui;

use super::super::crash_recovery_dialog::CrashRecoveryDialogView;
use super::super::tabs::TabAction;
use super::TempusDeckApp;
use crate::domain::UnixSeconds;

impl TempusDeckApp {
    /// Crash modal, only while its boot-created state is open (R8/R9).
    pub(super) fn show_crash_recovery_dialog(
        &mut self,
        ctx: &egui::Context,
        actions: &mut Vec<TabAction>,
    ) {
        if !self.crash_recovery_dialog.is_open() {
            return;
        }
        let mut view = CrashRecoveryDialogView {
            state: &mut self.crash_recovery_dialog,
            running_timers: self.app_state.running_timers(),
            debounce: &mut self.debounce,
            actions,
        };
        view.show(ctx);
    }

    /// Post-drain scheduling with the SAME frame `now`; skipped entirely while
    /// the prompt is open so the stale evidence stays untouched (R5). A failed
    /// due save is stderr-only and throttled by the store (R6).
    pub(super) fn save_checkpoint_after_drain(&mut self, now: UnixSeconds) {
        if self.crash_recovery_dialog.is_open() {
            return;
        }
        if let Err(error) = self.app_state.save_checkpoint_if_due(now) {
            eprintln!("Failed to save checkpoint: {error}");
        }
    }

    /// Clean exit is the sole clear site: unconditional, before the geometry
    /// save, stderr on failure, shutdown continues (R7).
    pub(super) fn clear_checkpoint_on_exit(&mut self) {
        if let Err(error) = self.app_state.clear_checkpoint() {
            eprintln!("Failed to clear checkpoint: {error}");
        }
    }
}
