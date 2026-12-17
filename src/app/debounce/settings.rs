//! Five independent global settings gates, all on the shared 300 ms window.
//! Private child of `debounce.rs`; editors are never gated, only Save is.

use std::time::Instant;

use super::DebounceClock;

pub(super) struct SettingsGates {
    segment_visibility_last_used: Option<Instant>,
    layout_orientation_last_used: Option<Instant>,
    exit_behavior_setting_last_used: Option<Instant>,
    hourly_rate_mode_last_used: Option<Instant>,
    hourly_rate_defaults_last_used: Option<Instant>,
}

impl SettingsGates {
    pub(super) fn new() -> Self {
        Self {
            segment_visibility_last_used: None,
            layout_orientation_last_used: None,
            exit_behavior_setting_last_used: None,
            hourly_rate_mode_last_used: None,
            hourly_rate_defaults_last_used: None,
        }
    }
}

impl DebounceClock {
    pub fn allow_segment_visibility(&self) -> bool {
        self.settings_gates
            .segment_visibility_last_used
            .is_none_or(|used| self.gate_open(used))
    }

    pub fn mark_segment_visibility_used(&mut self) {
        self.settings_gates.segment_visibility_last_used = Some((self.now_fn)());
    }

    pub fn allow_layout_orientation(&self) -> bool {
        self.settings_gates
            .layout_orientation_last_used
            .is_none_or(|used| self.gate_open(used))
    }

    pub fn mark_layout_orientation_used(&mut self) {
        self.settings_gates.layout_orientation_last_used = Some((self.now_fn)());
    }

    pub fn allow_exit_behavior_setting(&self) -> bool {
        self.settings_gates
            .exit_behavior_setting_last_used
            .is_none_or(|used| self.gate_open(used))
    }

    pub fn mark_exit_behavior_setting_used(&mut self) {
        self.settings_gates.exit_behavior_setting_last_used = Some((self.now_fn)());
    }

    pub fn allow_hourly_rate_mode(&self) -> bool {
        self.settings_gates
            .hourly_rate_mode_last_used
            .is_none_or(|used| self.gate_open(used))
    }

    pub fn mark_hourly_rate_mode_used(&mut self) {
        self.settings_gates.hourly_rate_mode_last_used = Some((self.now_fn)());
    }

    pub fn allow_hourly_rate_defaults(&self) -> bool {
        self.settings_gates
            .hourly_rate_defaults_last_used
            .is_none_or(|used| self.gate_open(used))
    }

    pub fn mark_hourly_rate_defaults_used(&mut self) {
        self.settings_gates.hourly_rate_defaults_last_used = Some((self.now_fn)());
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod settings_tests;
