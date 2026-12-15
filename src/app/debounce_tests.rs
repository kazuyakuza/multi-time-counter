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

#[test]
fn allow_is_true_before_first_use() {
    let (clock, _) = fake_clock();
    assert!(clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));
}

#[test]
fn mark_used_disables_within_the_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause));
    advance(&clock_time, 299);
    assert!(!clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));
    advance(&clock_time, 1);
    assert!(clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));
}

#[test]
fn different_keys_do_not_block_each_other() {
    let (mut clock, _) = fake_clock();
    clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause));
    assert!(!clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));
    assert!(clock.allow(1, DebounceAction::Transition(TimerAction::Resume)));
    assert!(clock.allow(2, DebounceAction::Transition(TimerAction::Pause)));
}

#[test]
fn creation_gate_is_independent_of_timer_keys() {
    let (mut creation_clock, _) = fake_clock();
    creation_clock.mark_creation_used();
    assert!(!creation_clock.allow_creation());
    assert!(creation_clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));

    let (mut timer_clock, _) = fake_clock();
    timer_clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause));
    assert!(!timer_clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));
    assert!(timer_clock.allow_creation());
}

#[test]
fn mark_creation_used_disables_within_the_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_creation_used();
    advance(&clock_time, 299);
    assert!(!clock.allow_creation());
    advance(&clock_time, 1);
    assert!(clock.allow_creation());
}

#[test]
fn open_info_gate_has_the_same_300ms_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_used(1, DebounceAction::OpenInfo);
    advance(&clock_time, 299);
    assert!(!clock.allow(1, DebounceAction::OpenInfo));
    advance(&clock_time, 1);
    assert!(clock.allow(1, DebounceAction::OpenInfo));
}

#[test]
fn save_details_gate_has_the_same_300ms_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_used(1, DebounceAction::SaveDetails);
    advance(&clock_time, 299);
    assert!(!clock.allow(1, DebounceAction::SaveDetails));
    advance(&clock_time, 1);
    assert!(clock.allow(1, DebounceAction::SaveDetails));
}

#[test]
fn transition_open_and_save_gates_are_independent_for_one_timer() {
    let (mut clock, _) = fake_clock();
    clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause));
    assert!(clock.allow(1, DebounceAction::OpenInfo));
    assert!(clock.allow(1, DebounceAction::SaveDetails));
}

#[test]
fn open_and_save_gates_do_not_block_each_other() {
    let (mut clock, _) = fake_clock();
    clock.mark_used(1, DebounceAction::SaveDetails);
    assert!(clock.allow(1, DebounceAction::OpenInfo));
}

#[test]
fn remove_history_gate_has_the_same_300ms_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_used(1, DebounceAction::RemoveHistoryTimer);
    advance(&clock_time, 299);
    assert!(!clock.allow(1, DebounceAction::RemoveHistoryTimer));
    advance(&clock_time, 1);
    assert!(clock.allow(1, DebounceAction::RemoveHistoryTimer));
}

#[test]
fn restore_prompt_and_confirm_gates_have_the_same_300ms_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_history_restore_prompt_used();
    advance(&clock_time, 299);
    assert!(!clock.allow_history_restore_prompt());
    advance(&clock_time, 1);
    assert!(clock.allow_history_restore_prompt());
    clock.mark_history_restore_used();
    advance(&clock_time, 299);
    assert!(!clock.allow_history_restore());
    advance(&clock_time, 1);
    assert!(clock.allow_history_restore());
}

#[test]
fn restore_prompt_confirm_creation_and_timer_keys_are_independent() {
    let (mut clock, _) = fake_clock();
    clock.mark_history_restore_prompt_used();
    assert!(clock.allow_creation());
    assert!(clock.allow_history_restore());
    assert!(clock.allow(1, DebounceAction::RemoveHistoryTimer));
    let (mut clock, _) = fake_clock();
    clock.mark_history_restore_used();
    assert!(clock.allow_history_restore_prompt());
    assert!(clock.allow_creation());
    assert!(clock.allow(1, DebounceAction::RemoveHistoryTimer));
    let (mut clock, _) = fake_clock();
    clock.mark_creation_used();
    assert!(clock.allow(1, DebounceAction::RemoveHistoryTimer));
    assert!(clock.allow_history_restore_prompt());
    assert!(clock.allow_history_restore());
    let (mut clock, _) = fake_clock();
    clock.mark_used(1, DebounceAction::RemoveHistoryTimer);
    assert!(clock.allow_creation());
    assert!(clock.allow_history_restore_prompt());
    assert!(clock.allow_history_restore());
}

#[test]
fn pause_all_gate_has_the_same_300ms_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_pause_all_used();
    advance(&clock_time, 299);
    assert!(!clock.allow_pause_all());
    advance(&clock_time, 1);
    assert!(clock.allow_pause_all());
}

#[test]
fn pause_all_gate_is_independent_of_other_gates() {
    let (mut clock, _) = fake_clock();
    clock.mark_pause_all_used();
    assert!(clock.allow_creation());
    assert!(clock.allow_history_restore_prompt());
    assert!(clock.allow_history_restore());
    assert!(clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));
    assert!(clock.allow(1, DebounceAction::OpenInfo));
    assert!(clock.allow(1, DebounceAction::SaveDetails));
    assert!(clock.allow(1, DebounceAction::RemoveHistoryTimer));
    let markers: [&dyn Fn(&mut DebounceClock); 7] = [
        &|clock| clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause)),
        &|clock| clock.mark_used(1, DebounceAction::OpenInfo),
        &|clock| clock.mark_used(1, DebounceAction::SaveDetails),
        &|clock| clock.mark_used(1, DebounceAction::RemoveHistoryTimer),
        &|clock| clock.mark_creation_used(),
        &|clock| clock.mark_history_restore_prompt_used(),
        &|clock| clock.mark_history_restore_used(),
    ];
    for mark in markers {
        let (mut other_clock, _) = fake_clock();
        mark(&mut other_clock);
        assert!(other_clock.allow_pause_all());
    }
}
