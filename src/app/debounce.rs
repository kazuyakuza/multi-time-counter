//! Per-action debounce gate: an accepted click disables its button for
//! `BUTTON_DEBOUNCE_MS` wall-clock milliseconds. Button gates are keyed per
//! `(timer id, action)`; the creation button has its own independent gate.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::domain::TimerAction;

/// App-level debounce gate keys (R18): lifecycle buttons keep their domain
/// `TimerAction` identity wrapped in `Transition`; opening an info window
/// and saving its details are app concerns and never join the domain
/// transition table or persistence transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DebounceAction {
    Transition(TimerAction),
    OpenInfo,
    SaveDetails,
}

/// A few hundred ms so a double-click cannot fire two transitions (D7).
pub const BUTTON_DEBOUNCE_MS: u64 = 300;

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(BUTTON_DEBOUNCE_MS);
type NowFn = Box<dyn Fn() -> Instant>;

pub struct DebounceClock {
    last_used_by_key: HashMap<(i64, DebounceAction), Instant>,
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
    pub fn allow(&self, timer_id: i64, action: DebounceAction) -> bool {
        self.last_used_by_key
            .get(&(timer_id, action))
            .is_none_or(|last_used| self.gate_open(*last_used))
    }

    pub fn mark_used(&mut self, timer_id: i64, action: DebounceAction) {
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
#[path = "debounce_tests.rs"]
mod tests;
