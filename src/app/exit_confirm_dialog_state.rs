//! Egui-free shell-session state for the exit-confirmation dialog (spec §3.4).
//! It holds no timer, repository, egui, native-frame or behavior-storage
//! dependency. The state is reusable per opening (not once-per-process): only
//! the Cancel focus and Close confirmation grants are one-shot per
//! closed-to-open transition.

#[derive(Default)]
pub struct ExitConfirmDialogState {
    open: bool,
    pending_cancel_focus: bool,
}

impl ExitConfirmDialogState {
    /// Idempotent open (R5/R8): a repeated request while open returns false
    /// WITHOUT rearming focus; a closed-to-open transition opens and arms
    /// exactly one Cancel-focus request.
    pub fn open(&mut self) -> bool {
        if self.open {
            return false;
        }
        self.open = true;
        self.pending_cancel_focus = true;
        true
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// True once per closed-to-open transition, then false until the next
    /// open (R8: focus exactly once, never per frame).
    pub fn take_cancel_focus_request(&mut self) -> bool {
        let requested = self.pending_cancel_focus;
        self.pending_cancel_focus = false;
        requested
    }

    /// One-shot Close grant (R7): closes, clears pending focus, grants once;
    /// a closed dialog grants nothing.
    pub fn confirm_close(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.dismiss();
        true
    }

    /// Closes and clears pending focus WITHOUT granting Close (R8).
    pub fn dismiss(&mut self) {
        self.open = false;
        self.pending_cancel_focus = false;
    }
}

#[cfg(test)]
#[path = "exit_confirm_dialog_state_tests.rs"]
mod tests;
