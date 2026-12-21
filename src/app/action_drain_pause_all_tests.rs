//! Egui-free Pause-all drain integration tests (compiled via `#[path]` from
//! `action_drain.rs`): real in-memory SQLite, no egui context.

use super::pause_all_test_helpers::*;
use super::*;
use crate::domain::{EventKind, TimerState, UnixSeconds};
use crate::persistence::StoredTimer;

#[test]
fn pause_all_batch_pauses_only_running_and_persists_each_pause() {
    let mut state = local_state();
    let first_id = create_running(&mut state, UnixSeconds::new(1_700_000_000));
    let middle_id = create_running(&mut state, UnixSeconds::new(1_700_000_100));
    let last_id = create_running(&mut state, UnixSeconds::new(1_700_000_200));
    pause_in_place(&mut state, middle_id, UnixSeconds::new(1_700_000_300));
    let middle_events_before = event_kinds(&state, middle_id);
    let actions: Vec<TabAction> = running_ids(&state)
        .iter()
        .map(|&timer_id| TabAction::Apply {
            timer_id,
            action: TimerAction::Pause,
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
    let repaint_required = drain.drain(actions);
    assert!(repaint_required);
    assert!(running_ids(&state).is_empty());
    assert!(!state.has_running_timers());
    assert_eq!(active_ids(&state), vec![last_id, middle_id, first_id]);
    assert_eq!(event_kinds(&state, middle_id), middle_events_before);
    assert_eq!(paused_event_count(&state, first_id), 1);
    assert_eq!(paused_event_count(&state, last_id), 1);
    assert_eq!(
        event_kinds(&state, first_id).last(),
        Some(&EventKind::Paused)
    );
    assert_eq!(
        event_kinds(&state, last_id).last(),
        Some(&EventKind::Paused)
    );
}

#[test]
fn empty_pause_all_batch_is_noop() {
    let mut state = local_state();
    let paused_id = create_running(&mut state, UnixSeconds::new(1_700_000_000));
    pause_in_place(&mut state, paused_id, UnixSeconds::new(1_700_000_100));
    let stopped_id = create_running(&mut state, UnixSeconds::new(1_700_000_200));
    stop_in_place(&mut state, stopped_id, UnixSeconds::new(1_700_000_300));
    let active_before = active_ids(&state);
    let stopped_before: Vec<i64> = state.stopped_timers().iter().map(StoredTimer::id).collect();
    let paused_events_before = event_kinds(&state, paused_id);
    let stopped_events_before = event_kinds(&state, stopped_id);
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
    let repaint_required = drain.drain(Vec::new());
    assert!(!repaint_required);
    assert_eq!(active_ids(&state), active_before);
    let stopped_after: Vec<i64> = state.stopped_timers().iter().map(StoredTimer::id).collect();
    assert_eq!(stopped_after, stopped_before);
    assert_eq!(event_kinds(&state, paused_id), paused_events_before);
    assert_eq!(event_kinds(&state, stopped_id), stopped_events_before);
    assert!(!state.has_running_timers());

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
    assert!(!fresh_drain.drain(Vec::new()));
    assert!(active_ids(&fresh_state).is_empty());
}

#[test]
fn stale_pause_after_stop_reloads_and_batch_continues() {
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
    let repaint_required = drain.drain(vec![
        TabAction::Apply {
            timer_id: first_id,
            action: TimerAction::Stop,
        },
        TabAction::Apply {
            timer_id: first_id,
            action: TimerAction::Pause,
        },
        TabAction::Apply {
            timer_id: second_id,
            action: TimerAction::Pause,
        },
        TabAction::Apply {
            timer_id: second_id,
            action: TimerAction::Pause,
        },
    ]);
    assert!(repaint_required);
    assert_eq!(
        state.stored_timer_by_id(first_id).unwrap().timer().state(),
        TimerState::Stopped
    );
    assert_eq!(paused_event_count(&state, first_id), 0);
    assert_eq!(
        state.stored_timer_by_id(second_id).unwrap().timer().state(),
        TimerState::Paused
    );
    assert_eq!(paused_event_count(&state, second_id), 1);
}
