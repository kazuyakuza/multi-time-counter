//! Per-action debounce gate: an accepted click disables its button for
//! `BUTTON_DEBOUNCE_MS` wall-clock milliseconds. Button gates are keyed per
//! `(timer id, action)`; the creation button has its own independent gate.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::domain::TimerAction;

/// A few hundred ms so a double-click cannot fire two transitions (D7).
pub const BUTTON_DEBOUNCE_MS: u64 = 300;

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(BUTTON_DEBOUNCE_MS);
type NowFn = Box<dyn Fn() -> Instant>;

pub struct DebounceClock {
    last_used_by_key: HashMap<(i64, TimerAction), Instant>,
    creation_last_used: Option<Instant>,
    now_fn: NowFn,
}

impl Default for DebounceClock {
    fn default() -> Self {
        Self::new()
    }
}

impl DebounceClock {
    pub fn new() -> Self {
        Self {
            last_used_by_key: HashMap::new(),
            creation_last_used: None,
            now_fn: Box::new(Instant::now),
        }
    }

    #[cfg(test)]
    fn with_now_fn(now_fn: NowFn) -> Self {
        Self {
            last_used_by_key: HashMap::new(),
            creation_last_used: None,
            now_fn,
        }
    }

    /// `true` while the (timer, action) button may be pressed again.
    pub fn allow(&self, timer_id: i64, action: TimerAction) -> bool {
        self.last_used_by_key
            .get(&(timer_id, action))
            .is_none_or(|last_used| self.gate_open(*last_used))
    }

    pub fn mark_used(&mut self, timer_id: i64, action: TimerAction) {
        self.last_used_by_key
            .insert((timer_id, action), (self.now_fn)());
    }

    /// `true` while the creation button may be pressed again.
    pub fn allow_creation(&self) -> bool {
        self.creation_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_creation_used(&mut self) {
        self.creation_last_used = Some((self.now_fn)());
    }

    fn gate_open(&self, last_used: Instant) -> bool {
        (self.now_fn)().saturating_duration_since(last_used) >= DEBOUNCE_WINDOW
    }
}

#[cfg(test)]
mod tests {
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
        assert!(clock.allow(1, TimerAction::Pause));
    }

    #[test]
    fn mark_used_disables_within_the_window() {
        let (mut clock, clock_time) = fake_clock();
        clock.mark_used(1, TimerAction::Pause);
        advance(&clock_time, 299);
        assert!(!clock.allow(1, TimerAction::Pause));
        advance(&clock_time, 1);
        assert!(clock.allow(1, TimerAction::Pause));
    }

    #[test]
    fn different_keys_do_not_block_each_other() {
        let (mut clock, _) = fake_clock();
        clock.mark_used(1, TimerAction::Pause);
        assert!(!clock.allow(1, TimerAction::Pause));
        assert!(clock.allow(1, TimerAction::Resume));
        assert!(clock.allow(2, TimerAction::Pause));
    }

    #[test]
    fn creation_gate_is_independent_of_timer_keys() {
        let (mut creation_clock, _) = fake_clock();
        creation_clock.mark_creation_used();
        assert!(!creation_clock.allow_creation());
        assert!(creation_clock.allow(1, TimerAction::Pause));

        let (mut timer_clock, _) = fake_clock();
        timer_clock.mark_used(1, TimerAction::Pause);
        assert!(!timer_clock.allow(1, TimerAction::Pause));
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
}
