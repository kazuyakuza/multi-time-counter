//! Crash-recovery debounce gate tests via a second `#[path]` child of
//! `debounce.rs`, so the frozen `debounce_tests.rs` stays unchanged.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::*;

fn fake_clock() -> (DebounceClock, Rc<Cell<Instant>>) {
    let now_cell = Rc::new(Cell::new(Instant::now()));
    let cell_clone = Rc::clone(&now_cell);
    let clock = DebounceClock::with_now_fn(Box::new(move || cell_clone.get()));
    (clock, now_cell)
}

fn advance(clock_time: &Rc<Cell<Instant>>, millis: u64) {
    clock_time.set(clock_time.get() + Duration::from_millis(millis));
}

fn assert_existing_gates_open(clock: &DebounceClock) {
    assert!(clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));
    assert!(clock.allow(1, DebounceAction::OpenInfo));
    assert!(clock.allow(1, DebounceAction::SaveDetails));
    assert!(clock.allow(1, DebounceAction::RemoveHistoryTimer));
    assert!(clock.allow_creation());
    assert!(clock.allow_history_restore_prompt());
    assert!(clock.allow_history_restore());
    assert!(clock.allow_pause_all());
}

#[test]
fn crash_restore_gate_has_the_same_300ms_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_crash_restore_used();
    advance(&clock_time, 299);
    assert!(!clock.allow_crash_restore());
    advance(&clock_time, 1);
    assert!(clock.allow_crash_restore());
}

#[test]
fn crash_pause_all_gate_has_the_same_300ms_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_crash_pause_all_used();
    advance(&clock_time, 299);
    assert!(!clock.allow_crash_pause_all());
    advance(&clock_time, 1);
    assert!(clock.allow_crash_pause_all());
}

#[test]
fn crash_gates_are_independent_of_each_other_and_existing_gates() {
    let markers: [&dyn Fn(&mut DebounceClock); 8] = [
        &|clock| clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause)),
        &|clock| clock.mark_used(1, DebounceAction::OpenInfo),
        &|clock| clock.mark_used(1, DebounceAction::SaveDetails),
        &|clock| clock.mark_used(1, DebounceAction::RemoveHistoryTimer),
        &|clock| clock.mark_creation_used(),
        &|clock| clock.mark_history_restore_prompt_used(),
        &|clock| clock.mark_history_restore_used(),
        &|clock| clock.mark_pause_all_used(),
    ];
    for mark in markers {
        let (mut clock, _) = fake_clock();
        mark(&mut clock);
        assert!(clock.allow_crash_restore());
        assert!(clock.allow_crash_pause_all());
    }
    let (mut restore_clock, _) = fake_clock();
    restore_clock.mark_crash_restore_used();
    assert!(restore_clock.allow_crash_pause_all());
    assert_existing_gates_open(&restore_clock);
    let (mut pause_clock, _) = fake_clock();
    pause_clock.mark_crash_pause_all_used();
    assert!(pause_clock.allow_crash_restore());
    assert_existing_gates_open(&pause_clock);
}
