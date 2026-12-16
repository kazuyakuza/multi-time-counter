//! Egui-free one-shot startup state for the crash-recovery notice: boot-open/
//! closed, a one-shot Pause-all focus request and the Restore/Pause-all/
//! dismiss transitions. No repository, timer, egui, clock or reopen
//! operation — the prompt cannot reappear in the same process (R8).

#[derive(Default)]
pub struct CrashRecoveryDialogState {
    open: bool,
    pending_pause_all_focus: bool,
}

impl CrashRecoveryDialogState {
    /// Opens (and arms the one-shot Pause-all focus) only when the cached boot
    /// staleness is true; otherwise closed with no focus request (R8/R12).
    pub fn new(stale_checkpoint_exists: bool) -> Self {
        let mut state = Self::default();
        if stale_checkpoint_exists {
            state.open = true;
            state.pending_pause_all_focus = true;
        }
        state
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// True exactly once for the boot opening, then false forever (no rearm
    /// while open — there is deliberately NO `open`/`reopen`/`evaluate` API).
    pub fn take_pause_all_focus_request(&mut self) -> bool {
        let requested = self.pending_pause_all_focus;
        self.pending_pause_all_focus = false;
        requested
    }

    /// If open: close, clear focus, grant permission once; if closed: false.
    pub fn confirm_restore(&mut self) -> bool {
        self.close_granting_permission()
    }

    /// Same close/permission semantics for the Pause-all choice (R11).
    pub fn confirm_pause_all(&mut self) -> bool {
        self.close_granting_permission()
    }

    /// Escape/backdrop dismissal: closes without granting either choice (R12).
    pub fn dismiss(&mut self) {
        self.open = false;
        self.pending_pause_all_focus = false;
    }

    fn close_granting_permission(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.dismiss();
        true
    }
}

#[cfg(test)]
#[path = "crash_recovery_dialog_state_tests.rs"]
mod tests;
