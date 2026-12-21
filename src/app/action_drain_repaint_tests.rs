//! Egui-free accepted-change repaint classification tests (compiled via `#[path]`
//! from `action_drain.rs`): real in-memory SQLite, no egui context.

#[path = "action_drain_repaint_test_helpers.rs"]
mod repaint_test_helpers;

#[path = "action_drain_repaint_extra_tests.rs"]
mod extra_tests;

use self::repaint_test_helpers::*;
use super::*;
use crate::domain::{EventKind, OffsetSegments, TimerState, UnixSeconds};
#[test]
fn accepted_create_and_apply_require_repaint() {
    let mut state = local_state();
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let segments = OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    };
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
    assert!(drain.drain(vec![TabAction::CreateTimer {
        initial_segments: segments,
        hourly_rate: None,
    }]));
    let timer_id = running_ids(drain.app_state)[0];
    assert!(drain.drain(vec![TabAction::Apply {
        timer_id,
        action: TimerAction::Pause,
    }]));
    assert!(running_ids(drain.app_state).is_empty());
}
#[test]
fn rejected_create_and_stale_apply_do_not_require_repaint() {
    let mut state = local_state();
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
    let invalid_segments = OffsetSegments {
        hours: 0,
        minutes: 60,
        seconds: 0,
    };
    assert!(!drain.drain(vec![TabAction::CreateTimer {
        initial_segments: invalid_segments,
        hourly_rate: None,
    }]));
    assert!(active_ids(drain.app_state).is_empty());
    let timer_id = create_running(drain.app_state, UnixSeconds::new(1_700_000_000));
    pause_in_place(drain.app_state, timer_id, UnixSeconds::new(1_700_000_100));
    assert!(!drain.drain(vec![TabAction::Apply {
        timer_id,
        action: TimerAction::Pause,
    }]));
    assert_eq!(paused_event_count(drain.app_state, timer_id), 1);
}
#[test]
fn remove_and_restore_report_actual_acceptance() {
    let mut state = local_state();
    let first_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_000));
    create_stopped(&mut state, UnixSeconds::new(1_700_000_100));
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
    assert!(drain.drain(vec![TabAction::RemoveHistoryTimer { timer_id: first_id }]));
    assert!(!drain.drain(vec![TabAction::RemoveHistoryTimer { timer_id: first_id }]));
    assert!(drain.drain(vec![TabAction::RestoreRemovedHistoryTimers]));
    assert!(visible_stopped_ids(drain.app_state).contains(&first_id));
    assert!(!drain.drain(vec![TabAction::RestoreRemovedHistoryTimers]));
    assert_eq!(drain.app_state.removed_history_timer_count(), 0);
    assert_eq!(
        state.stored_timer_by_id(first_id).unwrap().timer().state(),
        TimerState::Stopped
    );
}
