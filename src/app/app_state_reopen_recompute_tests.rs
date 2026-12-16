//! Reopen-recompute integration tests (Wave 4 Task 1, decision D1): every
//! start/pause/resume/stop timestamp is persisted at the moment of the state
//! change, and a fresh `AppState` booted over the same database recomputes the
//! elapsed time of every non-stopped timer from the persisted timestamps.

use super::super::test_helpers::{in_memory_repository, restart, sources, zero_segments};
use super::super::AppState;
use crate::domain::{elapsed_seconds, EventKind, TimerAction, TimerEvent, TimerState, UnixSeconds};
use crate::persistence::{StoredTimer, TimerTransition};

const STARTED_AT: i64 = 1_700_000_000;
const CLOSED_GAP: i64 = 3_600;

fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}

#[test]
fn restarted_running_timer_keeps_state_and_advances_elapsed() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();

    let restarted = restart(state);
    assert_eq!(restarted.running_timers().len(), 1);
    assert_eq!(restarted.paused_timers().len(), 0);
    assert_eq!(restarted.stopped_timers().len(), 0);
    let timer = restarted.running_timers()[0].timer();
    assert_eq!(restarted.running_timers()[0].id(), timer_id);
    assert_eq!(timer.state(), TimerState::Running);
    assert_eq!(timer.started_at(), at(STARTED_AT));
    assert_eq!(
        elapsed_seconds(timer, at(STARTED_AT + CLOSED_GAP)),
        Ok(3_600)
    );
    assert_eq!(
        elapsed_seconds(timer, at(STARTED_AT + 2 * CLOSED_GAP)),
        Ok(7_200)
    );
}

#[test]
fn restarted_paused_timer_is_frozen_at_its_pause_timestamp() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at: at(STARTED_AT + 100),
        })
        .unwrap();

    let restarted = restart(state);
    assert_eq!(restarted.paused_timers().len(), 1);
    assert_eq!(restarted.running_timers().len(), 0);
    let timer = restarted.paused_timers()[0].timer();
    assert_eq!(timer.state(), TimerState::Paused);
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + 100)), Ok(100));
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + CLOSED_GAP)), Ok(100));
}

#[test]
fn restarted_running_timer_after_resume_excludes_the_paused_span() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at: at(STARTED_AT + 100),
        })
        .unwrap();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Resume,
            at: at(STARTED_AT + 200),
        })
        .unwrap();

    let restarted = restart(state);
    assert_eq!(restarted.running_timers().len(), 1);
    let timer = restarted.running_timers()[0].timer();
    assert_eq!(timer.state(), TimerState::Running);
    let kinds: Vec<EventKind> = timer.events().iter().map(TimerEvent::kind).collect();
    assert_eq!(
        kinds,
        [EventKind::Started, EventKind::Paused, EventKind::Resumed]
    );
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + 3_700)), Ok(3_600));
}

#[test]
fn restarted_stopped_timer_freezes_at_its_stop_timestamp() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at: at(STARTED_AT + 500),
        })
        .unwrap();

    let restarted = restart(state);
    assert_eq!(restarted.stopped_timers().len(), 1);
    assert_eq!(restarted.running_timers().len(), 0);
    let timer = restarted.stopped_timers()[0].timer();
    assert_eq!(timer.state(), TimerState::Stopped);
    assert_eq!(timer.stopped_at(), Some(at(STARTED_AT + 500)));
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + CLOSED_GAP)), Ok(500));
}

#[test]
fn restarted_timer_records_every_state_change_timestamp_exactly() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at: at(STARTED_AT + 100),
        })
        .unwrap();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Resume,
            at: at(STARTED_AT + 200),
        })
        .unwrap();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at: at(STARTED_AT + 300),
        })
        .unwrap();

    let restarted = restart(state);
    let timer = restarted.stopped_timers()[0].timer();
    let expected = [
        TimerEvent::new(EventKind::Started, at(STARTED_AT)),
        TimerEvent::new(EventKind::Paused, at(STARTED_AT + 100)),
        TimerEvent::new(EventKind::Resumed, at(STARTED_AT + 200)),
        TimerEvent::new(EventKind::Stopped, at(STARTED_AT + 300)),
    ];
    assert_eq!(timer.events(), expected.as_slice());
}

#[test]
fn reboot_recomputes_every_non_stopped_timer_in_the_active_view() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let running_id = state.running_timers()[0].id();
    state
        .create_timer(at(STARTED_AT + 10), zero_segments())
        .unwrap();
    let paused_id = state.active_timers_newest_first()[0].id();
    state
        .apply(TimerTransition {
            timer_id: paused_id,
            action: TimerAction::Pause,
            at: at(STARTED_AT + 20),
        })
        .unwrap();

    let restarted = restart(state);
    let active_ids: Vec<i64> = restarted
        .active_timers_newest_first()
        .iter()
        .map(StoredTimer::id)
        .collect();
    assert_eq!(active_ids, vec![paused_id, running_id]);
    let running_timer = restarted.running_timers()[0].timer();
    assert_eq!(
        elapsed_seconds(running_timer, at(STARTED_AT + CLOSED_GAP)),
        Ok(3_600)
    );
    let paused_timer = restarted.paused_timers()[0].timer();
    assert_eq!(
        elapsed_seconds(paused_timer, at(STARTED_AT + CLOSED_GAP)),
        Ok(10)
    );
}
