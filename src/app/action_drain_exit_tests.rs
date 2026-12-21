//! Egui-free exit drain integration tests (compiled via `#[path]` from
//! `action_drain.rs`, spec R20 items 9–10): real in-memory SQLite, no egui
//! context, reusing the existing Pause-all local fixtures.

use super::pause_all_test_helpers::*;
use super::*;
use crate::domain::{EventKind, TimerState, UnixSeconds};
use crate::persistence::StoredTimer;

#[test]
fn stop_all_batch_stops_only_running_and_persists_each_stop() {
    let mut state = local_state();
    let first_id = create_running(&mut state, UnixSeconds::new(1_700_000_000));
    let middle_id = create_running(&mut state, UnixSeconds::new(1_700_000_100));
    let last_id = create_running(&mut state, UnixSeconds::new(1_700_000_200));
    pause_in_place(&mut state, middle_id, UnixSeconds::new(1_700_000_300));
    let stopped_id = create_running(&mut state, UnixSeconds::new(1_700_000_400));
    stop_in_place(&mut state, stopped_id, UnixSeconds::new(1_700_000_500));
    let paused_before = event_kinds(&state, middle_id);
    let stopped_before = event_kinds(&state, stopped_id);
    let formerly_running = running_ids(&state);
    let actions: Vec<TabAction> = formerly_running
        .iter()
        .map(|&timer_id| TabAction::Apply {
            timer_id,
            action: TimerAction::Stop,
        })
        .collect();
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
    assert!(drain.drain(actions));
    assert!(running_ids(&state).is_empty());
    assert!(!state.has_running_timers());
    for timer_id in formerly_running {
        assert_eq!(stopped_event_count(&state, timer_id), 1);
        assert_eq!(
            event_kinds(&state, timer_id).last(),
            Some(&EventKind::Stopped)
        );
    }
    assert_eq!(event_kinds(&state, middle_id), paused_before);
    assert_eq!(event_kinds(&state, stopped_id), stopped_before);
    let history: Vec<i64> = state.stopped_timers().iter().map(StoredTimer::id).collect();
    assert!(history.contains(&first_id));
    assert!(history.contains(&last_id));
    assert_eq!(
        state.stored_timer_by_id(first_id).unwrap().timer().state(),
        TimerState::Stopped
    );
}

#[test]
fn stale_stop_batch_rolls_back_and_continues() {
    let mut state = local_state();
    let first_id = create_running(&mut state, UnixSeconds::new(1_700_000_000));
    let second_id = create_running(&mut state, UnixSeconds::new(1_700_000_100));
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
    let actions = vec![
        TabAction::Apply {
            timer_id: first_id,
            action: TimerAction::Stop,
        },
        TabAction::Apply {
            timer_id: first_id,
            action: TimerAction::Stop,
        },
        TabAction::Apply {
            timer_id: second_id,
            action: TimerAction::Stop,
        },
    ];
    assert!(drain.drain(actions));
    assert_eq!(
        state.stored_timer_by_id(first_id).unwrap().timer().state(),
        TimerState::Stopped
    );
    assert_eq!(
        state.stored_timer_by_id(second_id).unwrap().timer().state(),
        TimerState::Stopped
    );
    assert_eq!(stopped_event_count(&state, first_id), 1);
    assert_eq!(stopped_event_count(&state, second_id), 1);
    assert_eq!(paused_event_count(&state, first_id), 0);
    assert_eq!(paused_event_count(&state, second_id), 0);
}
