//! Additional accepted-change repaint classification tests (nested `#[path]`
//! child of `repaint_tests`), split for the 200-line file cap.

use super::*;

#[test]
fn open_info_never_requires_repaint() {
    let mut state = local_state();
    let timer_id = create_running(&mut state, UnixSeconds::new(1_700_000_000));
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
    assert!(!drain.drain(vec![TabAction::OpenInfo { timer_id }]));
    assert!(drain.info_windows.is_open(timer_id));
    assert!(!drain.drain(vec![TabAction::OpenInfo { timer_id }]));
    let unknown_id = timer_id + 1_000;
    assert!(!drain.drain(vec![TabAction::OpenInfo {
        timer_id: unknown_id
    }]));
}

#[test]
fn save_details_never_requires_repaint() {
    let mut state = local_state();
    let timer_id = create_running(&mut state, UnixSeconds::new(1_700_000_000));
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
    assert!(!drain.drain(vec![TabAction::SaveTimerDetails {
        update: local_details_update(timer_id, "Renamed")
    }]));
    let saved = drain.app_state.stored_timer_by_id(timer_id).unwrap();
    assert_eq!(saved.timer().name(), Some("Renamed"));
    assert!(event_kinds(drain.app_state, timer_id).contains(&EventKind::Started));
    let unknown_id = timer_id + 1_000;
    assert!(!drain.drain(vec![TabAction::SaveTimerDetails {
        update: local_details_update(unknown_id, "X")
    }]));
    let after_failure = drain.app_state.stored_timer_by_id(timer_id).unwrap();
    assert_eq!(after_failure.timer().name(), Some("Renamed"));
}

#[test]
fn open_restore_dialog_never_requires_repaint() {
    let mut state = local_state();
    let timer_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_000));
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
    assert!(drain.drain(vec![TabAction::RemoveHistoryTimer { timer_id }]));
    assert!(!drain.drain(vec![TabAction::OpenHistoryRestoreDialog]));
    assert!(drain.history_restore_dialog.is_open());
    assert!(visible_stopped_ids(drain.app_state).is_empty());
    let mut fresh_state = local_state();
    let mut fresh_draft = InitialTimeDraft::default();
    let mut fresh_windows = InfoWindows::default();
    let mut fresh_dialog = HistoryRestoreDialogState::default();
    let mut fresh_settings = SettingsSession::new(fresh_state.settings().hourly_rate_defaults());
    let mut fresh_exit_behavior = fresh_state.exit_behavior();
    let mut fresh_rate_draft = CreationRateDraft::new(0.0);
    let mut fresh_drain = ActionDrain {
        app_state: &mut fresh_state,
        initial_time_draft: &mut fresh_draft,
        creation_rate_draft: &mut fresh_rate_draft,
        info_windows: &mut fresh_windows,
        history_restore_dialog: &mut fresh_dialog,
        settings_session: &mut fresh_settings,
        exit_behavior: &mut fresh_exit_behavior,
        orientation_switch: None,
    };
    assert!(!fresh_drain.drain(vec![TabAction::OpenHistoryRestoreDialog]));
    assert!(!fresh_drain.history_restore_dialog.is_open());
}

#[test]
fn empty_and_mixed_drains_combine_acceptance() {
    let mut state = local_state();
    let timer_id = create_running(&mut state, UnixSeconds::new(1_700_000_000));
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
    assert!(!drain.drain(Vec::new()));
    assert!(!drain.drain(vec![
        TabAction::OpenInfo { timer_id },
        TabAction::SaveTimerDetails {
            update: local_details_update(timer_id, "Renamed")
        },
        TabAction::OpenHistoryRestoreDialog,
    ]));
    drain.info_windows.close(timer_id);
    assert!(drain.drain(vec![
        TabAction::Apply {
            timer_id,
            action: TimerAction::Pause,
        },
        TabAction::OpenInfo { timer_id },
    ]));
    assert!(drain.info_windows.is_open(timer_id));
    assert!(!drain.drain(Vec::new()));
}
