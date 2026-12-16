//! Egui-free post-render drain tests for History Remove/Restore (compiled via
//! `#[path]` from `action_drain.rs`): real in-memory SQLite, no egui context.

use std::path::PathBuf;

use rusqlite::Connection;

use super::*;
use crate::app::app_state_sources::AppStateSources;
use crate::app::window_geometry::WindowGeometryStore;
use crate::app::CheckpointStore;
use crate::app::ExitBehaviorStore;
use crate::domain::UnixSeconds;
use crate::persistence::{SettingsRepository, TimerRepository};

fn local_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

fn local_sources(repository: TimerRepository) -> AppStateSources {
    let settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    let exit_settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    AppStateSources {
        repository,
        window_geometry_store: WindowGeometryStore::new(settings).unwrap(),
        exit_behavior_store: ExitBehaviorStore::new(exit_settings).unwrap(),
        checkpoint_store: CheckpointStore::in_memory(UnixSeconds::new(0)).unwrap(),
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}

fn local_state() -> AppState {
    AppState::new(local_sources(local_repository())).unwrap()
}

fn create_stopped(state: &mut AppState, at: UnixSeconds) -> i64 {
    let segments = OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    };
    state.create_timer(at, segments).unwrap();
    let timer_id = state.active_timers_newest_first()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at,
        })
        .unwrap();
    timer_id
}

fn visible_stopped_ids(state: &AppState) -> Vec<i64> {
    state.stopped_timers().iter().map(StoredTimer::id).collect()
}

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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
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
    let mut drain = ActionDrain {
        app_state: &mut state,
        initial_time_draft: &mut draft,
        info_windows: &mut windows,
        history_restore_dialog: &mut dialog,
    };
    drain.drain(vec![TabAction::OpenHistoryRestoreDialog]);
    assert!(!drain.history_restore_dialog.is_open());
    drain.drain(vec![TabAction::RestoreRemovedHistoryTimers]);
    assert_eq!(visible_stopped_ids(&state), before);
    assert_eq!(state.removed_history_timer_count(), 0);
}
