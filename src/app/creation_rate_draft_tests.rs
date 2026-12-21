//! Egui-free tests for the per-timer creation rate draft (Task 3 R16.1).

use super::CreationRateDraft;

#[test]
fn new_seeds_checked_with_the_default_amount() {
    let draft = CreationRateDraft::new(25.0);
    assert!(draft.use_rate());
    assert_eq!(draft.rate_value(), 25.0);
}

#[test]
fn resolved_rate_is_none_when_unchecked() {
    let mut draft = CreationRateDraft::new(25.0);
    draft.set_use_rate(false);
    assert_eq!(draft.resolved_rate(), None);
}

#[test]
fn resolved_rate_is_some_when_checked_and_valid() {
    let draft = CreationRateDraft::new(25.0);
    assert_eq!(draft.resolved_rate(), Some(25.0));
}

#[test]
fn resolved_rate_is_none_when_checked_but_invalid() {
    let mut draft = CreationRateDraft::new(25.0);
    *draft.rate_value_mut() = -1.0;
    assert_eq!(draft.resolved_rate(), None);
}

#[test]
fn set_use_rate_changes_only_the_flag() {
    let mut draft = CreationRateDraft::new(25.0);
    draft.set_use_rate(false);
    assert!(!draft.use_rate());
    assert_eq!(draft.rate_value(), 25.0);
}

#[test]
fn reconcile_rate_changes_only_the_amount() {
    let mut draft = CreationRateDraft::new(25.0);
    draft.set_use_rate(false);
    *draft.rate_value_mut() = 11.0;
    draft.reconcile_rate(7.5);
    assert!(!draft.use_rate());
    assert_eq!(draft.rate_value(), 7.5);
}

#[test]
fn reset_restores_checked_and_default_after_dirty_edits() {
    let mut draft = CreationRateDraft::new(25.0);
    draft.set_use_rate(false);
    *draft.rate_value_mut() = 99.0;
    draft.reset(25.0);
    assert!(draft.use_rate());
    assert_eq!(draft.rate_value(), 25.0);
}

#[test]
fn resolved_rate_is_none_when_mode_is_disabled() {
    let draft = CreationRateDraft::new(25.0);
    assert_eq!(draft.resolved_rate_for_mode(false), None);
    assert_eq!(draft.resolved_rate_for_mode(true), Some(25.0));
}
