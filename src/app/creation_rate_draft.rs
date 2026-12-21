//! Shell-owned session draft for the per-timer rate decision (Task 3 R9):
//! seeded at boot from the cached default rate, reconciled on a successful
//! defaults save, reset (checked + current default amount) only after a full
//! create/save/reload success — mirroring `InitialTimeDraft` and
//! `SettingsSession::reconcile_defaults`. Egui-free; never persisted.

use crate::domain::HourlyRate;

pub struct CreationRateDraft {
    use_rate: bool,
    rate_value: f64,
}

impl CreationRateDraft {
    /// Boot/seed state: the decision starts CHECKED with the given amount (R2).
    pub fn new(default_rate: f64) -> Self {
        Self {
            use_rate: true,
            rate_value: default_rate,
        }
    }

    pub fn use_rate(&self) -> bool {
        self.use_rate
    }

    pub fn set_use_rate(&mut self, use_rate: bool) {
        self.use_rate = use_rate;
    }

    pub fn rate_value(&self) -> f64 {
        self.rate_value
    }

    /// Mutable access for the input renderer only.
    pub fn rate_value_mut(&mut self) -> &mut f64 {
        &mut self.rate_value
    }

    /// The per-timer decision copied at click time (R2/R10): `None` when
    /// unchecked or when `HourlyRate::new` rejects (defensive — the custom
    /// parser makes an invalid checked commit unreachable through the UI).
    pub fn resolved_rate(&self) -> Option<f64> {
        if !self.use_rate {
            return None;
        }
        HourlyRate::new(self.rate_value())
            .ok()
            .map(|rate| rate.amount())
    }

    /// Mode-gated decision (R1/R4/R10): while the mode is disabled no rate is
    /// captured, even though the retained draft still holds its decision.
    pub fn resolved_rate_for_mode(&self, mode_enabled: bool) -> Option<f64> {
        if !mode_enabled {
            return None;
        }
        self.resolved_rate()
    }

    /// Successful `HourlyRateDefaults` save: the amount follows the new
    /// default; the checked flag is untouched (R9).
    pub fn reconcile_rate(&mut self, default_rate: f64) {
        self.rate_value = default_rate;
    }

    /// Full create/save/reload success: back to checked + default amount (R9).
    pub fn reset(&mut self, default_rate: f64) {
        *self = Self::new(default_rate);
    }
}

#[cfg(test)]
#[path = "creation_rate_draft_tests.rs"]
mod tests;
