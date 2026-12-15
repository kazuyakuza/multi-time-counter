//! Session-only History removal tests (compiled via `#[path]` from
//! `app_state.rs`): real in-memory SQLite, no egui.

use super::test_helpers::{in_memory_repository, sources, zero_segments};
use super::*;
use crate::domain::TimerAction;

fn create_timer_at(state: &mut AppState, at: UnixSeconds) -> i64 {
    state.create_timer(at, zero_segments()).unwrap();
    state.active_timers_newest_first()[0].id()
}

fn stop_timer(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at,
        })
        .unwrap();
}

fn pause_timer(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at,
        })
        .unwrap();
}

fn resume_timer(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Resume,
            at,
        })
        .unwrap();
}

fn update_name_comment(state: &mut AppState, timer_id: i64) {
    state
        .update_details(TimerDetailsUpdate {
            timer_id,
            name: "Renamed".into(),
            comment: "Edited".into(),
        })
        .unwrap();
}

fn visible_stopped_ids(state: &AppState) -> Vec<i64> {
    state.stopped_timers().iter().map(StoredTimer::id).collect()
}

fn db_stopped_ids(state: &AppState) -> Vec<i64> {
    state
        .repository
        .list_by_state(TimerState::Stopped)
        .unwrap()
        .iter()
        .map(StoredTimer::id)
        .collect()
}

#[test]
fn remove_hides_timer_without_deleting_db_row() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    let first_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_000));
    stop_timer(&mut state, first_id, UnixSeconds::new(1_700_000_100));
    let second_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_200));
    stop_timer(&mut state, second_id, UnixSeconds::new(1_700_000_300));
    assert_eq!(visible_stopped_ids(&state), vec![second_id, first_id]);

    assert!(state.remove_history_timer(first_id));
    assert_eq!(visible_stopped_ids(&state), vec![second_id]);
    assert_eq!(state.removed_history_timer_count(), 1);
    let db_ids = db_stopped_ids(&state);
    assert!(db_ids.contains(&first_id));
    assert!(db_ids.contains(&second_id));

    assert!(!state.remove_history_timer(first_id));
    assert_eq!(visible_stopped_ids(&state), vec![second_id]);
    assert_eq!(state.removed_history_timer_count(), 1);
}

#[test]
fn reload_keeps_removed_timer_hidden_and_temp_counted() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    let first_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_000));
    stop_timer(&mut state, first_id, UnixSeconds::new(1_700_000_100));
    let second_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_200));
    stop_timer(&mut state, second_id, UnixSeconds::new(1_700_000_300));
    let active_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_400));

    assert!(state.remove_history_timer(first_id));
    state.reload_from_db().unwrap();
    assert_eq!(visible_stopped_ids(&state), vec![second_id]);
    assert_eq!(state.removed_history_timer_count(), 1);

    pause_timer(&mut state, active_id, UnixSeconds::new(1_700_000_500));
    assert_eq!(visible_stopped_ids(&state), vec![second_id]);
    assert_eq!(state.removed_history_timer_count(), 1);

    resume_timer(&mut state, active_id, UnixSeconds::new(1_700_000_600));
    assert_eq!(visible_stopped_ids(&state), vec![second_id]);
    assert_eq!(state.removed_history_timer_count(), 1);

    update_name_comment(&mut state, second_id);
    assert_eq!(visible_stopped_ids(&state), vec![second_id]);
    assert_eq!(state.removed_history_timer_count(), 1);
}

#[test]
fn restore_reloads_all_rows_and_empty_restore_is_noop() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    let first_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_000));
    stop_timer(&mut state, first_id, UnixSeconds::new(1_700_000_100));
    let second_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_200));
    stop_timer(&mut state, second_id, UnixSeconds::new(1_700_000_300));
    assert!(state.remove_history_timer(first_id));

    state.restore_removed_history_timers().unwrap();
    let restored = visible_stopped_ids(&state);
    assert_eq!(restored.iter().filter(|id| **id == first_id).count(), 1);
    assert_eq!(restored.iter().filter(|id| **id == second_id).count(), 1);
    assert_eq!(state.removed_history_timer_count(), 0);

    assert!(state.restore_removed_history_timers().is_ok());
    assert_eq!(visible_stopped_ids(&state), restored);
    assert_eq!(state.removed_history_timer_count(), 0);
}

#[test]
fn restart_starts_with_empty_temp_and_reloads_removed_rows() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    let first_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_000));
    stop_timer(&mut state, first_id, UnixSeconds::new(1_700_000_100));
    let second_id = create_timer_at(&mut state, UnixSeconds::new(1_700_000_200));
    stop_timer(&mut state, second_id, UnixSeconds::new(1_700_000_300));
    assert!(state.remove_history_timer(first_id));
    assert_eq!(visible_stopped_ids(&state), vec![second_id]);

    let AppState { repository, .. } = state;
    let restarted = AppState::new(sources(repository)).unwrap();
    assert_eq!(restarted.removed_history_timer_count(), 0);
    let visible = visible_stopped_ids(&restarted);
    assert!(visible.contains(&first_id));
    assert!(visible.contains(&second_id));
    assert_eq!(visible.len(), 2);
}
