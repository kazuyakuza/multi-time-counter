//! Orientation-switch reporting tests (Task 2 R9): the drain reports the accepted
//! `LayoutOrientation` switch exactly once, only on success, and never touches
//! timers or other fields. Third `#[path]` child of `action_drain/settings.rs`
//! (cap-forced split).

use crate::domain::UnixSeconds;
use crate::settings::{ExitBehavior, LayoutOrientation, SettingsUpdate};

use super::super::pause_all_test_helpers::{create_running, event_kinds, local_state, running_ids};
use super::super::*;
use super::settings_test_helpers::failing_settings_state;
use super::*;

#[test]
fn accepted_orientation_update_reports_switch_and_requires_repaint() {
    let mut state = local_state();
    let timer_id = create_running(&mut state, UnixSeconds::new(1_000));
    let ids_before = running_ids(&state);
    let events_before = event_kinds(&state, timer_id);
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::LayoutOrientation(LayoutOrientation::Horizontal),
    }]));
    assert_eq!(
        drain.orientation_switch,
        Some(LayoutOrientation::Horizontal)
    );
    assert_eq!(
        drain.app_state.settings().layout_orientation(),
        LayoutOrientation::Horizontal
    );
    assert_eq!(running_ids(drain.app_state), ids_before);
    assert_eq!(event_kinds(drain.app_state, timer_id), events_before);
    assert!(!drain.drain(Vec::new()));
}

#[test]
fn failed_orientation_update_preserves_value_and_reports_no_switch() {
    let mut state = failing_settings_state();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::LayoutOrientation(LayoutOrientation::Horizontal),
    }]));
    assert_eq!(drain.orientation_switch, None);
    assert_eq!(
        drain.app_state.settings().layout_orientation(),
        LayoutOrientation::Vertical
    );
    assert!(drain.settings_session.error().is_some());
}

#[test]
fn non_orientation_update_reports_no_switch() {
    let mut state = local_state();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::HourlyRateMode(true),
    }]));
    assert_eq!(drain.orientation_switch, None);
}

#[test]
fn queued_orientation_and_exit_updates_drain_in_order() {
    let mut state = local_state();
    let mut session = SettingsSession::new(state.settings().hourly_rate_defaults());
    session.record_error("stale".to_string());
    let mut exit_copy = state.exit_behavior();
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut rate_draft = CreationRateDraft::new(0.0);
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        creation_rate_draft: &mut rate_draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
        settings_session: &mut session,
        exit_behavior: &mut exit_copy,
        orientation_switch: None,
    };
    assert!(drain.drain(vec![
        TabAction::UpdateSettings {
            update: SettingsUpdate::LayoutOrientation(LayoutOrientation::Horizontal),
        },
        TabAction::UpdateSettings {
            update: SettingsUpdate::ExitBehavior(ExitBehavior::StopAll),
        },
    ]));
    assert_eq!(
        drain.orientation_switch,
        Some(LayoutOrientation::Horizontal)
    );
    assert_eq!(*drain.exit_behavior, ExitBehavior::StopAll);
    assert!(drain.settings_session.error().is_none());
    assert!(drain.drain(vec![TabAction::UpdateSettings {
        update: SettingsUpdate::LayoutOrientation(LayoutOrientation::Vertical),
    }]));
    assert_eq!(drain.orientation_switch, Some(LayoutOrientation::Vertical));
}
