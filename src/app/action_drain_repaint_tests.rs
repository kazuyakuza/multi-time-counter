//! Egui-free accepted-change repaint classification tests (compiled via `#[path]`
//! from `action_drain.rs`): real in-memory SQLite, no egui context.

#[path = "action_drain_repaint_test_helpers.rs"]
mod repaint_test_helpers;

use self::repaint_test_helpers::*;
use super::*;
use crate::domain::{EventKind, TimerState, UnixSeconds};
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
    };
    assert!(drain.drain(vec![TabAction::CreateTimer {
        initial_segments: segments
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
    };
    let invalid_segments = OffsetSegments {
        hours: 0,
        minutes: 60,
        seconds: 0,
    };
    assert!(!drain.drain(vec![TabAction::CreateTimer {
        initial_segments: invalid_segments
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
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
#[test]
fn open_info_never_requires_repaint() {
    let mut state = local_state();
    let timer_id = create_running(&mut state, UnixSeconds::new(1_700_000_000));
    let mut draft = InitialTimeDraft::default();
    let mut windows = InfoWindows::default();
    let mut dialog = HistoryRestoreDialogState::default();
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
    };
    assert!(drain.drain(vec![TabAction::RemoveHistoryTimer { timer_id }]));
    assert!(!drain.drain(vec![TabAction::OpenHistoryRestoreDialog]));
    assert!(drain.history_restore_dialog.is_open());
    assert!(visible_stopped_ids(drain.app_state).is_empty());
    let mut fresh_state = local_state();
    let mut fresh_draft = InitialTimeDraft::default();
    let mut fresh_windows = InfoWindows::default();
    let mut fresh_dialog = HistoryRestoreDialogState::default();
    let mut fresh_drain = ActionDrain {
        app_state: &mut fresh_state,
        initial_time_draft: &mut fresh_draft,
        info_windows: &mut fresh_windows,
        history_restore_dialog: &mut fresh_dialog,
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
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
