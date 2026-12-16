//! Thin real `egui::Modal` renderer for the exit-confirmation dialog
//! (Task 3, R6–R9): exact two Body labels, Close→Cancel wrapping row,
//! one-shot Cancel focus, independent 300 ms gates and backdrop/Escape
//! dismissal. Returns whether Close was granted; it sends no viewport
//! command and mutates no timer or repository.

use eframe::egui;

use super::debounce::DebounceClock;
use super::exit_confirm_dialog_state::ExitConfirmDialogState;
use super::style;

pub struct ExitConfirmDialogView<'a> {
    pub state: &'a mut ExitConfirmDialogState,
    pub debounce: &'a mut DebounceClock,
}

impl ExitConfirmDialogView<'_> {
    /// True ONLY when an enabled Close click produced a true one-shot
    /// `confirm_close()` grant (§3.4). Dismissal precedence (R8): Close
    /// first, otherwise Cancel, otherwise `should_close()`.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        let mut close_confirmed = false;
        let modal_response =
            egui::Modal::new(egui::Id::new("exit_confirm_close")).show(ctx, |modal_ui| {
                close_confirmed = self.render_content(modal_ui);
            });
        let dismissed_by_backdrop = modal_response.should_close();
        if close_confirmed {
            return true;
        }
        if dismissed_by_backdrop {
            self.state.dismiss();
        }
        close_confirmed
    }

    /// Fixed content order (R6): two Body labels, the style-token gap, ONE
    /// `horizontal_wrapped` row — full-word `Close` first, then `Cancel`.
    fn render_content(&mut self, modal_ui: &mut egui::Ui) -> bool {
        modal_ui.label("Timers are still running.");
        modal_ui.label("Close TempusDeck?");
        modal_ui.add_space(style::EXIT_CONFIRM_DIALOG_SPACING);
        let mut close_confirmed = false;
        modal_ui.horizontal_wrapped(|row| {
            self.render_close_button(row, &mut close_confirmed);
            self.render_cancel_button(row);
        });
        close_confirmed
    }

    fn render_close_button(&mut self, row: &mut egui::Ui, close_confirmed: &mut bool) {
        let enabled = self.debounce.allow_exit_close();
        let response = row.add_enabled(enabled, egui::Button::new("Close"));
        if response.clicked() {
            self.debounce.mark_exit_close_used();
            if self.state.confirm_close() {
                *close_confirmed = true;
            }
        }
    }

    fn render_cancel_button(&mut self, row: &mut egui::Ui) {
        let enabled = self.debounce.allow_exit_cancel();
        let response = row.add_enabled(enabled, egui::Button::new("Cancel"));
        if self.state.take_cancel_focus_request() {
            response.request_focus();
        }
        if response.clicked() {
            self.debounce.mark_exit_cancel_used();
            self.state.dismiss();
        }
    }
}
