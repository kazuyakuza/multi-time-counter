//! Egui-free post-render drain tests for History Remove/Restore (compiled via
//! `#[path]` from `action_drain.rs`): real in-memory SQLite, no egui context.

use super::pause_all_test_helpers::{create_stopped, local_state, visible_stopped_ids};
use super::*;
use crate::domain::UnixSeconds;

#[test]
fn remove_action_closes_removed_info_window_only() {
    let mut state = local_state();
    let removed_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_000));
    let kept_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_100));
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    windows.open(state.stored_timer_by_id(removed_id).unwrap());
    windows.open(state.stored_timer_by_id(kept_id).unwrap());
    assert!(windows.is_open(removed_id));
    assert!(windows.is_open(kept_id));
    let mut settings_session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_behavior_copy = state.exit_behavior();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut settings_session,
        exit_behavior: &mut exit_behavior_copy,
        orientation_switch: None,
    };
    drain.drain(vec![TabAction::RemoveHistoryTimer {
        timer_id: removed_id,
    }]);
    drain.drain(vec![TabAction::OpenInfo {
        timer_id: removed_id,
    }]);
    assert!(!windows.is_open(removed_id));
    assert!(windows.is_open(kept_id));
    assert_eq!(visible_stopped_ids(&state), vec![kept_id]);
    assert_eq!(state.removed_history_timer_count(), 1);
    state.restore_removed_history_timers().unwrap();
    let restored = visible_stopped_ids(&state);
    assert_eq!(restored.iter().filter(|id| **id == removed_id).count(), 1);
}

#[test]
fn dialog_confirm_restores_and_closes() {
    let mut state = local_state();
    let removed_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_000));
    let kept_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_100));
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut settings_session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_behavior_copy = state.exit_behavior();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut settings_session,
        exit_behavior: &mut exit_behavior_copy,
        orientation_switch: None,
    };
    drain.drain(vec![
        TabAction::RemoveHistoryTimer {
            timer_id: removed_id,
        },
        TabAction::OpenHistoryRestoreDialog,
    ]);
    assert_eq!(drain.app_state.removed_history_timer_count(), 1);
    assert!(drain.history_restore_dialog.is_open());
    assert!(drain.history_restore_dialog.confirm());
    drain.drain(vec![TabAction::RestoreRemovedHistoryTimers]);
    assert!(!dialog.is_open());
    let restored = visible_stopped_ids(&state);
    assert!(restored.contains(&removed_id));
    assert!(restored.contains(&kept_id));
    assert_eq!(state.removed_history_timer_count(), 0);
}

#[test]
fn dialog_cancel_keeps_temp_and_reopen_count() {
    let mut state = local_state();
    let removed_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_000));
    let kept_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_100));
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut settings_session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_behavior_copy = state.exit_behavior();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut settings_session,
        exit_behavior: &mut exit_behavior_copy,
        orientation_switch: None,
    };
    drain.drain(vec![
        TabAction::RemoveHistoryTimer {
            timer_id: removed_id,
        },
        TabAction::OpenHistoryRestoreDialog,
    ]);
    assert!(drain.history_restore_dialog.is_open());
    drain.history_restore_dialog.dismiss();
    assert!(!drain.history_restore_dialog.is_open());
    assert_eq!(visible_stopped_ids(drain.app_state), vec![kept_id]);
    assert_eq!(drain.app_state.removed_history_timer_count(), 1);
    drain.drain(vec![TabAction::OpenHistoryRestoreDialog]);
    assert!(dialog.is_open());
    assert_eq!(state.removed_history_timer_count(), 1);
}

#[test]
fn open_dialog_with_empty_temp_is_noop() {
    let mut state = local_state();
    create_stopped(&mut state, UnixSeconds::new(1_700_000_000));
    create_stopped(&mut state, UnixSeconds::new(1_700_000_100));
    let before = visible_stopped_ids(&state);
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut settings_session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_behavior_copy = state.exit_behavior();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut settings_session,
        exit_behavior: &mut exit_behavior_copy,
        orientation_switch: None,
    };
    drain.drain(vec![TabAction::OpenHistoryRestoreDialog]);
    assert!(!drain.history_restore_dialog.is_open());
    drain.drain(vec![TabAction::RestoreRemovedHistoryTimers]);
    assert_eq!(visible_stopped_ids(&state), before);
    assert_eq!(state.removed_history_timer_count(), 0);
}
