//! Five settings-gate tests via a `#[path]` child of `debounce/settings.rs`:
//! injected fake `Instant`, no wall clock, no sentinel timer id.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::domain::TimerAction;

use super::super::DebounceAction;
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

fn setting_marks() -> [&'static dyn Fn(&mut DebounceClock); 5] {
    [
        &|clock| clock.mark_segment_visibility_used(),
        &|clock| clock.mark_layout_orientation_used(),
        &|clock| clock.mark_exit_behavior_setting_used(),
        &|clock| clock.mark_hourly_rate_mode_used(),
        &|clock| clock.mark_hourly_rate_defaults_used(),
    ]
}

fn setting_allows() -> [&'static dyn Fn(&DebounceClock) -> bool; 5] {
    [
        &|clock| clock.allow_segment_visibility(),
        &|clock| clock.allow_layout_orientation(),
        &|clock| clock.allow_exit_behavior_setting(),
        &|clock| clock.allow_hourly_rate_mode(),
        &|clock| clock.allow_hourly_rate_defaults(),
    ]
}

fn existing_marks() -> [&'static dyn Fn(&mut DebounceClock); 12] {
    [
        &|clock| clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause)),
        &|clock| clock.mark_used(1, DebounceAction::OpenInfo),
        &|clock| clock.mark_used(1, DebounceAction::SaveDetails),
        &|clock| clock.mark_used(1, DebounceAction::RemoveHistoryTimer),
        &|clock| clock.mark_creation_used(),
        &|clock| clock.mark_history_restore_prompt_used(),
        &|clock| clock.mark_history_restore_used(),
        &|clock| clock.mark_pause_all_used(),
        &|clock| clock.mark_crash_restore_used(),
        &|clock| clock.mark_crash_pause_all_used(),
        &|clock| clock.mark_exit_close_used(),
        &|clock| clock.mark_exit_cancel_used(),
    ]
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
    assert!(clock.allow_crash_restore());
    assert!(clock.allow_crash_pause_all());
    assert!(clock.allow_exit_close());
    assert!(clock.allow_exit_cancel());
}

#[test]
fn five_settings_gates_share_the_300ms_window() {
    let marks = setting_marks();
    let allows = setting_allows();
    for index in 0..5 {
        let (mut clock, clock_time) = fake_clock();
        assert!(allows[index](&clock));
        marks[index](&mut clock);
        advance(&clock_time, 299);
        assert!(!allows[index](&clock));
        advance(&clock_time, 1);
        assert!(allows[index](&clock));
    }
}

#[test]
fn five_settings_gates_are_mutually_independent() {
    let marks = setting_marks();
    let allows = setting_allows();
    for (marked, mark) in marks.iter().enumerate() {
        let (mut clock, _) = fake_clock();
        mark(&mut clock);
        for (other, allow) in allows.iter().enumerate() {
            if other != marked {
                assert!(allow(&clock));
            }
        }
    }
}

#[test]
fn settings_gates_are_independent_of_all_preexisting_gates() {
    let marks = setting_marks();
    let allows = setting_allows();
    for mark in existing_marks() {
        let (mut clock, _) = fake_clock();
        mark(&mut clock);
        for allow in allows {
            assert!(allow(&clock));
        }
    }
    for mark in marks {
        let (mut clock, _) = fake_clock();
        mark(&mut clock);
        assert_existing_gates_open(&clock);
    }
}

#[test]
fn settings_marks_never_close_per_timer_transition_gates() {
    let (mut clock, clock_time) = fake_clock();
    for mark in setting_marks() {
        mark(&mut clock);
    }
    assert!(clock.allow(42, DebounceAction::Transition(TimerAction::Pause)));
    advance(&clock_time, 300);
    clock.mark_used(42, DebounceAction::Transition(TimerAction::Pause));
    for allow in setting_allows() {
        assert!(allow(&clock));
    }
}
