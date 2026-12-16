//! Egui-free one-shot dialog-state tests via `#[path]` from the state module.

use super::*;

#[test]
fn no_stale_checkpoint_starts_closed() {
    let mut from_false = CrashRecoveryDialogState::new(false);
    assert!(!from_false.is_open());
    assert!(!from_false.confirm_restore());
    assert!(!from_false.confirm_pause_all());
    assert!(!from_false.take_pause_all_focus_request());

    let mut from_default = CrashRecoveryDialogState::default();
    assert!(!from_default.is_open());
    assert!(!from_default.confirm_restore());
    assert!(!from_default.confirm_pause_all());
    assert!(!from_default.take_pause_all_focus_request());
}

#[test]
fn stale_checkpoint_opens_with_one_pause_focus() {
    let mut state = CrashRecoveryDialogState::new(true);
    assert!(state.is_open());
    assert!(state.take_pause_all_focus_request());
    assert!(!state.take_pause_all_focus_request());
    assert!(!state.take_pause_all_focus_request());
}

#[test]
fn restore_confirmation_closes_exactly_once() {
    let mut state = CrashRecoveryDialogState::new(true);
    assert!(state.confirm_restore());
    assert!(!state.is_open());
    assert!(!state.confirm_restore());
    assert!(!state.confirm_pause_all());
    assert!(!state.take_pause_all_focus_request());
}

#[test]
fn pause_confirmation_closes_exactly_once() {
    let mut state = CrashRecoveryDialogState::new(true);
    assert!(state.confirm_pause_all());
    assert!(!state.is_open());
    assert!(!state.confirm_pause_all());
    assert!(!state.confirm_restore());
    assert!(!state.take_pause_all_focus_request());
}

#[test]
fn dismiss_grants_neither_choice_and_clears_focus() {
    let mut state = CrashRecoveryDialogState::new(true);
    state.dismiss();
    assert!(!state.is_open());
    assert!(!state.confirm_restore());
    assert!(!state.confirm_pause_all());
    assert!(!state.take_pause_all_focus_request());
}
