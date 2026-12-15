//! Egui-free shell-session state for the History Restore confirmation. Tracks
//! only open/closed, a one-shot No-focus request and the confirm/dismiss
//! transitions; it stores no timer, count snapshot, repository or egui type.

#[derive(Default)]
pub struct HistoryRestoreDialogState {
    open: bool,
    pending_no_focus: bool,
}

impl HistoryRestoreDialogState {
    pub fn open(&mut self, removed_count: usize) -> bool {
        if removed_count == 0 {
            self.dismiss();
            return false;
        }
        if self.open {
            return false;
        }
        self.open = true;
        self.pending_no_focus = true;
        true
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn take_no_focus_request(&mut self) -> bool {
        let requested = self.pending_no_focus;
        self.pending_no_focus = false;
        requested
    }

    pub fn confirm(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.dismiss();
        true
    }

    pub fn dismiss(&mut self) {
        self.open = false;
        self.pending_no_focus = false;
    }
}

#[cfg(test)]
#[path = "history_restore_dialog_state_tests.rs"]
mod tests;
