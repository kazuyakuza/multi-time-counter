//! Thin egui modal renderer for the History Restore confirmation. Reads the
//! live removed count each frame; every open/confirm/dismiss transition lives
//! in the egui-free `HistoryRestoreDialogState`.

use eframe::egui;

use super::debounce::DebounceClock;
use super::history_restore_dialog_state::HistoryRestoreDialogState;
use super::style;
use super::tabs::TabAction;

/// Param-object exception to the max-args rule: everything one modal frame
/// needs; the count is read live every frame and never captured.
pub struct HistoryRestoreDialogView<'a> {
    pub state: &'a mut HistoryRestoreDialogState,
    pub removed_count: usize,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl HistoryRestoreDialogView<'_> {
    pub fn show(&mut self, ctx: &egui::Context) {
        if self.removed_count == 0 {
            self.state.dismiss();
            return;
        }
        let modal_response = egui::Modal::new(egui::Id::new("history_restore_confirm"))
            .show(ctx, |modal_ui| self.render_confirm_content(modal_ui));
        if modal_response.should_close() {
            self.state.dismiss();
        }
    }

    fn render_confirm_content(&mut self, modal_ui: &mut egui::Ui) {
        modal_ui.label(format!("Restore {} removed timers?", self.removed_count));
        modal_ui.add_space(style::HISTORY_ACTION_SPACING);
        modal_ui.horizontal_wrapped(|row| {
            self.render_yes_button(row);
            self.render_no_button(row);
        });
    }

    fn render_yes_button(&mut self, row: &mut egui::Ui) {
        let enabled = self.debounce.allow_history_restore();
        let response = row.add_enabled(enabled, egui::Button::new("Yes"));
        if response.clicked() {
            self.debounce.mark_history_restore_used();
            if self.state.confirm() {
                self.actions.push(TabAction::RestoreRemovedHistoryTimers);
            }
        }
    }

    fn render_no_button(&mut self, row: &mut egui::Ui) {
        let response = row.button("No");
        if self.state.take_no_focus_request() {
            response.request_focus();
        }
        if response.clicked() {
            self.state.dismiss();
        }
    }
}
