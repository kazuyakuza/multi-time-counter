//! View helpers extracted from `tempus_deck_app.rs` for the file cap
//! (Task 3 §6.1 contingency). Behavior unchanged: both construct a thin
//! renderer from live shell state and show it; no mutation beyond the view's
//! own queueing, no clock, repository or file access.

use eframe::egui;

use super::super::history_restore_dialog::HistoryRestoreDialogView;
use super::super::info_window::InfoWindowView;
use super::super::tabs::TabAction;
use super::TempusDeckApp;
use crate::domain::UnixSeconds;

impl TempusDeckApp {
    pub(super) fn show_info_windows(
        &mut self,
        ctx: &egui::Context,
        now: UnixSeconds,
        actions: &mut Vec<TabAction>,
    ) {
        let mut view = InfoWindowView {
            windows: &mut self.info_windows,
            now,
            debounce: &mut self.debounce,
            actions,
        };
        view.show(ctx);
    }

    pub(super) fn show_history_restore_dialog(
        &mut self,
        ctx: &egui::Context,
        actions: &mut Vec<TabAction>,
    ) {
        if !self.history_restore_dialog.is_open() {
            return;
        }
        let mut view = HistoryRestoreDialogView {
            state: &mut self.history_restore_dialog,
            removed_count: self.app_state.removed_history_timer_count(),
            debounce: &mut self.debounce,
            actions,
        };
        view.show(ctx);
    }
}
