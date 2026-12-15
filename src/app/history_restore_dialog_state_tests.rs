//! Egui-free state tests for the History Restore confirmation dialog.

use super::*;

#[test]
fn empty_temp_cannot_open_dialog() {
    let mut state = HistoryRestoreDialogState::default();
    assert!(!state.open(0));
    assert!(!state.is_open());
}

#[test]
fn confirm_closes_and_returns_restore_permission_once() {
    let mut state = HistoryRestoreDialogState::default();
    assert!(state.open(2));
    assert!(state.confirm());
    assert!(!state.is_open());
    assert!(!state.confirm());
    assert!(!state.is_open());
}

#[test]
fn dismiss_closes_without_restore_and_clears_focus() {
    let mut state = HistoryRestoreDialogState::default();
    assert!(state.open(1));
    state.dismiss();
    assert!(!state.is_open());
    assert!(!state.take_no_focus_request());
}

#[test]
fn no_focus_is_requested_once_per_open() {
    let mut state = HistoryRestoreDialogState::default();
    assert!(state.open(2));
    assert!(state.take_no_focus_request());
    assert!(!state.take_no_focus_request());
    assert!(!state.open(2));
    assert!(!state.take_no_focus_request());
    state.dismiss();
    assert!(state.open(2));
    assert!(state.take_no_focus_request());
    assert!(!state.take_no_focus_request());
}
