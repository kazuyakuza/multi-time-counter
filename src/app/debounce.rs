//! Per-action debounce gate: an accepted click disables its button for
//! `BUTTON_DEBOUNCE_MS` wall-clock milliseconds. Button gates are keyed per
//! `(timer id, action)`; the creation button, the two independent Restore
//! gates (prompt and confirmation) and the Pause-all button each have their own
//! global gate (Task 5), the two independent crash-recovery modal gates
//! (crash Restore and crash Pause all, Task 2), and the two independent
//! exit-confirmation modal gates (exit Close and exit Cancel, Task 3).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::domain::TimerAction;

mod settings;

use self::settings::SettingsGates;

/// App-level debounce gate keys (R18): lifecycle buttons keep their domain
/// `TimerAction` identity wrapped in `Transition`; opening an info window,
/// saving its details and removing a History card are app concerns and never
/// join the domain transition table or persistence transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DebounceAction {
    Transition(TimerAction),
    OpenInfo,
    SaveDetails,
    RemoveHistoryTimer,
}

/// A few hundred ms so a double-click cannot fire two transitions (D7).
const BUTTON_DEBOUNCE_MS: u64 = 300;

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(BUTTON_DEBOUNCE_MS);
type NowFn = Box<dyn Fn() -> Instant>;

pub struct DebounceClock {
    last_used_by_key: HashMap<(i64, DebounceAction), Instant>,
    creation_last_used: Option<Instant>,
    history_restore_prompt_last_used: Option<Instant>,
    history_restore_last_used: Option<Instant>,
    pause_all_last_used: Option<Instant>,
    crash_restore_last_used: Option<Instant>,
    crash_pause_all_last_used: Option<Instant>,
    exit_close_last_used: Option<Instant>,
    exit_cancel_last_used: Option<Instant>,
    settings_gates: SettingsGates,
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
            history_restore_prompt_last_used: None,
            history_restore_last_used: None,
            pause_all_last_used: None,
            crash_restore_last_used: None,
            crash_pause_all_last_used: None,
            exit_close_last_used: None,
            exit_cancel_last_used: None,
            settings_gates: SettingsGates::new(),
            now_fn: Box::new(Instant::now),
        }
    }

    #[cfg(test)]
    fn with_now_fn(now_fn: NowFn) -> Self {
        Self {
            last_used_by_key: HashMap::new(),
            creation_last_used: None,
            history_restore_prompt_last_used: None,
            history_restore_last_used: None,
            pause_all_last_used: None,
            crash_restore_last_used: None,
            crash_pause_all_last_used: None,
            exit_close_last_used: None,
            exit_cancel_last_used: None,
            settings_gates: SettingsGates::new(),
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

    pub fn allow_history_restore_prompt(&self) -> bool {
        self.history_restore_prompt_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_history_restore_prompt_used(&mut self) {
        self.history_restore_prompt_last_used = Some((self.now_fn)());
    }

    pub fn allow_history_restore(&self) -> bool {
        self.history_restore_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_history_restore_used(&mut self) {
        self.history_restore_last_used = Some((self.now_fn)());
    }

    /// `true` while the Pause-all button may be pressed again (independent global
    /// gate; Task 5 spec R7 — never a sentinel timer id, never a DebounceAction key).
    pub fn allow_pause_all(&self) -> bool {
        self.pause_all_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_pause_all_used(&mut self) {
        self.pause_all_last_used = Some((self.now_fn)());
    }

    /// `true` while the crash-modal `Restore` button may be clicked again
    /// (independent global 300 ms gate; Task 2 spec R13).
    pub fn allow_crash_restore(&self) -> bool {
        self.crash_restore_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_crash_restore_used(&mut self) {
        self.crash_restore_last_used = Some((self.now_fn)());
    }

    /// `true` while the crash-modal `Pause all` button may be clicked again
    /// (independent of `allow_pause_all`; Task 2 spec R13).
    pub fn allow_crash_pause_all(&self) -> bool {
        self.crash_pause_all_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_crash_pause_all_used(&mut self) {
        self.crash_pause_all_last_used = Some((self.now_fn)());
    }

    /// `true` while the exit modal's `Close` button may be clicked again
    /// (independent global 300 ms gate; Task 3 spec R9).
    pub fn allow_exit_close(&self) -> bool {
        self.exit_close_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_exit_close_used(&mut self) {
        self.exit_close_last_used = Some((self.now_fn)());
    }

    /// `true` while the exit modal's `Cancel` button may be clicked again
    /// (independent of `allow_exit_close`; Task 3 spec R9).
    pub fn allow_exit_cancel(&self) -> bool {
        self.exit_cancel_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_exit_cancel_used(&mut self) {
        self.exit_cancel_last_used = Some((self.now_fn)());
    }

    fn gate_open(&self, last_used: Instant) -> bool {
        (self.now_fn)().saturating_duration_since(last_used) >= DEBOUNCE_WINDOW
    }
}

#[cfg(test)]
#[path = "debounce_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "debounce_crash_recovery_tests.rs"]
mod crash_recovery_tests;

#[cfg(test)]
#[path = "debounce_exit_tests.rs"]
mod exit_tests;
