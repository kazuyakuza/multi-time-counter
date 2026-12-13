//! AppState by-id lookup and name/comment-only details update tests (V80),
//! compiled via `#[path]` from `app_state.rs` with the shared in-memory fixtures.

use super::test_helpers::{in_memory_repository, sources, zero_segments};
use super::*;
use crate::domain::{TimerAction, TimerState, UnixSeconds};
use crate::persistence::{TimerDetailsUpdate, TimerUpdateError};

#[test]
fn stored_timer_by_id_finds_active_and_stopped_timers() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    let first_id = state.active_timers_newest_first()[0].id();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    let second_id = state
        .active_timers_newest_first()
        .iter()
        .find(|stored_timer| stored_timer.id() != first_id)
        .unwrap()
        .id();

    state
        .apply(TimerTransition {
            timer_id: first_id,
            action: TimerAction::Stop,
            at: UnixSeconds::new(1_700_000_100),
        })
        .unwrap();

    let first = state.stored_timer_by_id(first_id).unwrap();
    let second = state.stored_timer_by_id(second_id).unwrap();
    assert_eq!(first.timer().state(), TimerState::Stopped);
    assert_eq!(second.timer().state(), TimerState::Running);
    assert!(state
        .stopped_timers()
        .iter()
        .any(|item| item.id() == first_id));
    assert!(state
        .active_timers_newest_first()
        .iter()
        .any(|item| item.id() == second_id));
}

#[test]
fn stored_timer_by_id_returns_none_for_unknown_id() {
    let state = AppState::new(sources(in_memory_repository())).unwrap();
    assert!(state.stored_timer_by_id(999).is_none());
}

#[test]
fn update_details_persists_and_reloads_saved_values() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    let timer_id = state.active_timers_newest_first()[0].id();

    state
        .update_details(TimerDetailsUpdate {
            timer_id,
            name: "Client A".into(),
            comment: "note".into(),
        })
        .unwrap();

    let stored = &state.active_timers_newest_first()[0];
    assert_eq!(stored.timer().name(), Some("Client A"));
    assert_eq!(stored.timer().comment(), Some("note"));
}

#[test]
fn update_details_unknown_id_fails_without_reload() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state
        .create_timer(UnixSeconds::new(1_700_000_000), zero_segments())
        .unwrap();
    let active_before = state.active_timers_newest_first().len();
    let stopped_before = state.stopped_timers().len();

    let result = state.update_details(TimerDetailsUpdate {
        timer_id: 999,
        name: "x".into(),
        comment: "y".into(),
    });

    assert!(matches!(result, Err(TimerUpdateError::Storage(_))));
    assert_eq!(state.active_timers_newest_first().len(), active_before);
    assert_eq!(state.stopped_timers().len(), stopped_before);
}
