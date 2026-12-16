//! Private shell child for Task 3 exit-behavior orchestration: native close
//! interception, RUNNING-id Apply queueing, exit-modal presentation and the
//! post-drain authorized Close. Child-module access keeps every shell field
//! private and the parent below the file cap (spec R18).

use eframe::egui;

use super::super::exit_behavior::ExitDirective;
use super::super::exit_confirm_dialog::ExitConfirmDialogView;
use super::super::tabs::TabAction;
use super::TempusDeckApp;
use crate::domain::TimerAction;
use crate::persistence::StoredTimer;

impl TempusDeckApp {
    /// R13 step 2: native close interception BEFORE the display `now` read.
    /// `allowed_to_close` is the official confirm-exit guard (R5): once true,
    /// a resulting native close request is not cancelled.
    pub(super) fn handle_close_request(
        &mut self,
        ctx: &egui::Context,
        actions: &mut Vec<TabAction>,
    ) {
        if self.allowed_to_close {
            return;
        }
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if !close_requested {
            return;
        }
        self.apply_close_directive(ctx, actions);
    }

    /// The R4 matrix applied with the request-time in-memory RUNNING slice.
    fn apply_close_directive(&mut self, ctx: &egui::Context, actions: &mut Vec<TabAction>) {
        let directive = self
            .exit_behavior
            .close_directive(self.app_state.has_running_timers());
        match directive {
            ExitDirective::CloseDirectly => {}
            ExitDirective::ShowConfirmation => self.confirm_or_reopen(ctx),
            ExitDirective::PauseRunningAndClose => {
                self.cancel_and_prepare_automatic_close(ctx);
                self.queue_running_batch(actions, TimerAction::Pause);
            }
            ExitDirective::StopRunningAndClose => {
                self.cancel_and_prepare_automatic_close(ctx);
                self.queue_running_batch(actions, TimerAction::Stop);
            }
        }
    }

    /// Notify path: cancel THIS native close once; `open()` is idempotent, so
    /// a repeated close while the dialog is open cannot stack a Modal or
    /// rearm focus (R5).
    fn confirm_or_reopen(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        self.exit_confirm_dialog.open();
    }

    /// Automatic options (R10 step 1 / R11): one CancelClose, then the
    /// deferred-close flag; the batch itself is queued right after.
    fn cancel_and_prepare_automatic_close(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        self.close_after_drain = true;
    }

    /// Copies the REQUEST-TIME `running_timers()` ids in ascending persisted
    /// creation (slice) order and appends exactly one EXISTING Apply per id
    /// (R10 steps 2–3 / R11). No new TabAction, no bulk path, no per-timer
    /// debounce marking. An empty batch is never queued (zero RUNNING timers
    /// yields `CloseDirectly` and never reaches this method).
    fn queue_running_batch(&mut self, actions: &mut Vec<TabAction>, action: TimerAction) {
        let running_ids: Vec<i64> = self
            .app_state
            .running_timers()
            .iter()
            .map(StoredTimer::id)
            .collect();
        for timer_id in running_ids {
            actions.push(TabAction::Apply { timer_id, action });
        }
    }

    /// R13 step 5: the exit modal renders LAST, after the crash modal, so it
    /// is topmost for the close decision (R16).
    pub(super) fn show_exit_confirm_dialog(&mut self, ctx: &egui::Context) {
        if !self.exit_confirm_dialog.is_open() {
            return;
        }
        let mut view = ExitConfirmDialogView {
            state: &mut self.exit_confirm_dialog,
            debounce: &mut self.debounce,
        };
        if view.show(ctx) {
            self.close_after_drain = true;
        }
    }

    /// R13 step 10 / R5: authorize the programmatic close FIRST so the same
    /// interception logic cannot cancel it, clear the deferred flag, then
    /// send exactly ONE `ViewportCommand::Close`. The actual shutdown later
    /// runs the unchanged `on_exit` (checkpoint clear → geometry, R14).
    pub(super) fn close_after_drain_if_authorized(&mut self, ctx: &egui::Context) {
        if !self.close_after_drain {
            return;
        }
        self.allowed_to_close = true;
        self.close_after_drain = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}
