//! Local in-memory fixtures for the Pause-all drain tests (compiled via `#[path]`
//! from `action_drain.rs`). Shared `AppStateSources` wiring lives in
//! `app_state_test_helpers`; this module adds the action-drain-local helpers.

use super::*;
use crate::app::app_state::test_helpers;
use crate::domain::{EventKind, OffsetSegments, UnixSeconds};
use crate::persistence::{StoredTimer, TimerTransition};

pub(super) fn local_state() -> AppState {
    AppState::new(test_helpers::sources(test_helpers::in_memory_repository())).unwrap()
}

pub(super) fn create_running(state: &mut AppState, at: UnixSeconds) -> i64 {
    let segments = OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    };
    state.create_timer(at, segments).unwrap();
    state.active_timers_newest_first()[0].id()
}

pub(super) fn pause_in_place(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at,
        })
        .unwrap();
}

pub(super) fn stop_in_place(state: &mut AppState, timer_id: i64, at: UnixSeconds) {
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at,
        })
        .unwrap();
}

pub(super) fn running_ids(state: &AppState) -> Vec<i64> {
    state.running_timers().iter().map(StoredTimer::id).collect()
}

pub(super) fn active_ids(state: &AppState) -> Vec<i64> {
    state
        .active_timers_newest_first()
        .iter()
        .map(StoredTimer::id)
        .collect()
}

pub(super) fn event_kinds(state: &AppState, timer_id: i64) -> Vec<EventKind> {
    state
        .stored_timer_by_id(timer_id)
        .unwrap()
        .timer()
        .events()
        .iter()
        .map(|event| event.kind())
        .collect()
}

pub(super) fn paused_event_count(state: &AppState, timer_id: i64) -> usize {
    event_kinds(state, timer_id)
        .iter()
        .filter(|kind| **kind == EventKind::Paused)
        .count()
}

pub(super) fn create_stopped(state: &mut AppState, at: UnixSeconds) -> i64 {
    let timer_id = create_running(state, at);
    stop_in_place(state, timer_id, at);
    timer_id
}

pub(super) fn visible_stopped_ids(state: &AppState) -> Vec<i64> {
    state.stopped_timers().iter().map(StoredTimer::id).collect()
}

pub(super) fn stopped_event_count(state: &AppState, timer_id: i64) -> usize {
    event_kinds(state, timer_id)
        .iter()
        .filter(|kind| **kind == EventKind::Stopped)
        .count()
}
