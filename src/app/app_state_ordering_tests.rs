//! `AppState` merged-list ordering tests (separate file: `app_state_tests.rs`
//! is at its 200-line limit; compiled via `#[path]`).

use rusqlite::Connection;

use super::*;
use crate::domain::TimerAction;
use crate::persistence::TimerTransition;

fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

fn sources(repository: TimerRepository) -> AppStateSources {
    AppStateSources {
        repository,
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}

fn active_ids(state: &AppState) -> Vec<i64> {
    state
        .active_timers_newest_first()
        .iter()
        .map(|stored_timer| stored_timer.id())
        .collect()
}

fn three_timer_state() -> (AppState, i64, i64, i64) {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(UnixSeconds::new(1_700_000_000)).unwrap();
    state.create_timer(UnixSeconds::new(1_700_000_010)).unwrap();
    state.create_timer(UnixSeconds::new(1_700_000_020)).unwrap();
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
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(UnixSeconds::new(1_700_000_000)).unwrap();
    state.create_timer(UnixSeconds::new(1_700_000_010)).unwrap();
    let a_id = state.running_timers()[0].id();
    let b_id = state.running_timers()[1].id();
    state.create_timer(UnixSeconds::new(1_700_000_020)).unwrap();
    let c_id = state.running_timers()[2].id();
    assert_eq!(active_ids(&state), vec![c_id, b_id, a_id]);
}

#[test]
fn active_list_is_empty_without_active_timers() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    assert!(state.active_timers_newest_first().is_empty());
    state.create_timer(UnixSeconds::new(1_700_000_000)).unwrap();
    let timer_id = state.running_timers()[0].id();
    stop(&mut state, timer_id, UnixSeconds::new(1_700_000_100));
    assert!(state.active_timers_newest_first().is_empty());
    assert_eq!(state.stopped_timers().len(), 1);
}
