//! Egui-free exit-confirm dialog state tests (compiled via `#[path]` from
//! `exit_confirm_dialog_state.rs`, spec R20 items 1–5): no egui context.

use super::*;

#[test]
fn default_state_is_closed_without_grants_or_focus() {
    let mut state = ExitConfirmDialogState::default();
    assert!(!state.is_open());
    assert!(!state.confirm_close());
    assert!(!state.take_cancel_focus_request());
}

#[test]
fn first_open_arms_one_cancel_focus_and_repeated_open_is_idempotent() {
    let mut state = ExitConfirmDialogState::default();
    assert!(state.open());
    assert!(state.take_cancel_focus_request());
    assert!(!state.take_cancel_focus_request());
    assert!(!state.open());
    assert!(!state.take_cancel_focus_request());
}

#[test]
fn confirm_close_grants_exactly_once_and_closes() {
    let mut state = ExitConfirmDialogState::default();
    assert!(state.open());
    assert!(state.confirm_close());
    assert!(!state.is_open());
    assert!(!state.take_cancel_focus_request());
    assert!(!state.confirm_close());
}

#[test]
fn dismiss_closes_without_close_grant_and_clears_focus() {
    let mut state = ExitConfirmDialogState::default();
    assert!(state.open());
    state.dismiss();
    assert!(!state.is_open());
    assert!(!state.take_cancel_focus_request());
    assert!(!state.confirm_close());
}

#[test]
fn reopen_after_dismissal_arms_a_fresh_cancel_focus() {
    let mut state = ExitConfirmDialogState::default();
    assert!(state.open());
    state.dismiss();
    assert!(state.open());
    assert!(state.take_cancel_focus_request());
    assert!(!state.take_cancel_focus_request());
}
