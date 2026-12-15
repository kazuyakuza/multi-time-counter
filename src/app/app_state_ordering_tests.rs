//! `AppState` ordering tests for the active merged list and the History
//! newest-first list (compiled via `#[path]` from `app_state.rs`).

use super::test_helpers::{in_memory_repository, sources, zero_segments};
use super::*;
use crate::domain::TimerAction;
use crate::persistence::{TimerDetailsUpdate, TimerTransition};

fn active_ids(state: &AppState) -> Vec<i64> {
    state
        .active_timers_newest_first()
        .iter()
        .map(|stored_timer| stored_timer.id())
        .collect()
}

fn stopped_ids(state: &AppState) -> Vec<i64> {
    state
        .stopped_timers()
        .iter()
        .map(|stored_timer| stored_timer.id())
        .collect()
}

fn three_timer_state() -> (AppState, i64, i64, i64) {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_010), zero_segments())
        .unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_020), zero_segments())
        .unwrap();
    let ids = (
        state.running_timers()[0].id(),
        state.running_timers()[1].id(),
        state.running_timers()[2].id(),
    );
    (state, ids.0, ids.1, ids.2)
}

fn pause(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at,
        })
        .unwrap();
}

fn resume(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Resume,
            at,
        })
        .unwrap();
}

fn stop(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at,
        })
        .unwrap();
}

#[test]
fn active_list_is_newest_first_with_paused_timer_in_place() {
    let (mut state, a_id, b_id, c_id) = three_timer_state();
    pause(&mut state, b_id, UnixSeconds::new(1_700_000_100));
    assert_eq!(active_ids(&state), vec![c_id, b_id, a_id]);
}

#[test]
fn active_list_order_is_unchanged_after_resume() {
    let (mut state, a_id, b_id, c_id) = three_timer_state();
    pause(&mut state, b_id, UnixSeconds::new(1_700_000_100));
    resume(&mut state, b_id, UnixSeconds::new(1_700_000_200));
    assert_eq!(active_ids(&state), vec![c_id, b_id, a_id]);
}

#[test]
fn active_list_drops_a_stopped_timer() {
    let (mut state, a_id, b_id, c_id) = three_timer_state();
    pause(&mut state, b_id, UnixSeconds::new(1_700_000_100));
    resume(&mut state, b_id, UnixSeconds::new(1_700_000_200));
    stop(&mut state, b_id, UnixSeconds::new(1_700_000_300));
    assert_eq!(active_ids(&state), vec![c_id, a_id]);
    assert!(state.paused_timers().is_empty());
    assert_eq!(state.stopped_timers().len(), 1);
}

#[test]
fn newly_created_timer_appears_first() {
    let (state, a_id, b_id, c_id) = three_timer_state();
    assert_eq!(active_ids(&state), vec![c_id, b_id, a_id]);
}

#[test]
fn active_list_is_empty_without_active_timers() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    assert!(state.active_timers_newest_first().is_empty());
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    let timer_id = state.running_timers()[0].id();
    stop(&mut state, timer_id, UnixSeconds::new(1_700_000_100));
    assert!(state.active_timers_newest_first().is_empty());
    assert_eq!(state.stopped_timers().len(), 1);
}

#[test]
fn history_list_sorts_out_of_order_stops_by_stop_timestamp() {
    let (mut state, a_id, b_id, c_id) = three_timer_state();
    stop(&mut state, b_id, UnixSeconds::new(1_700_000_200));
    assert_eq!(stopped_ids(&state), vec![b_id]);
    stop(&mut state, a_id, UnixSeconds::new(1_700_000_300));
    assert_eq!(stopped_ids(&state), vec![a_id, b_id]);
    stop(&mut state, c_id, UnixSeconds::new(1_700_000_100));
    assert_eq!(stopped_ids(&state), vec![a_id, b_id, c_id]);
}

#[test]
fn history_list_breaks_equal_stop_timestamps_by_id_descending() {
    let (mut state, a_id, b_id, c_id) = three_timer_state();
    stop(&mut state, a_id, UnixSeconds::new(1_700_000_100));
    stop(&mut state, b_id, UnixSeconds::new(1_700_000_100));
    stop(&mut state, c_id, UnixSeconds::new(1_700_000_100));
    assert_eq!(stopped_ids(&state), vec![c_id, b_id, a_id]);
}

#[test]
fn history_list_order_survives_pause_resume_and_details_reloads() {
    let (mut state, a_id, b_id, c_id) = three_timer_state();
    stop(&mut state, b_id, UnixSeconds::new(1_700_000_100));
    stop(&mut state, a_id, UnixSeconds::new(1_700_000_200));
    assert_eq!(stopped_ids(&state), vec![a_id, b_id]);
    pause(&mut state, c_id, UnixSeconds::new(1_700_000_300));
    resume(&mut state, c_id, UnixSeconds::new(1_700_000_400));
    assert_eq!(stopped_ids(&state), vec![a_id, b_id]);
    state
        .update_details(TimerDetailsUpdate {
            timer_id: a_id,
            name: "Renamed A".into(),
            comment: "Updated comment".into(),
        })
        .unwrap();
    assert_eq!(stopped_ids(&state), vec![a_id, b_id]);
}

#[test]
fn history_restore_reinstates_stop_timestamp_order() {
    let (mut state, a_id, b_id, c_id) = three_timer_state();
    stop(&mut state, c_id, UnixSeconds::new(1_700_000_100));
    stop(&mut state, a_id, UnixSeconds::new(1_700_000_300));
    stop(&mut state, b_id, UnixSeconds::new(1_700_000_300));
    assert_eq!(stopped_ids(&state), vec![b_id, a_id, c_id]);

    assert!(state.remove_history_timer(a_id));
    assert!(state.remove_history_timer(c_id));
    assert_eq!(stopped_ids(&state), vec![b_id]);

    state.restore_removed_history_timers().unwrap();
    assert_eq!(stopped_ids(&state), vec![b_id, a_id, c_id]);
    assert_eq!(state.removed_history_timer_count(), 0);
}
