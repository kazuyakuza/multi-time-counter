//! Shell-owned hourly-default drafts and the one inline settings error. This
//! is UI-session state: not in `AppState`, not in egui memory, never persisted.

use crate::settings::HourlyRateDefaults;

pub(crate) struct SettingsSession {
    symbol_draft: String,
    rate_draft: f64,
    save_error: Option<String>,
}

impl SettingsSession {
    pub(crate) fn new(defaults: &HourlyRateDefaults) -> Self {
        Self {
            symbol_draft: defaults.symbol().to_string(),
            rate_draft: defaults.rate().amount(),
            save_error: None,
        }
    }

    pub(crate) fn symbol_draft(&self) -> &str {
        &self.symbol_draft
    }

    pub(crate) fn rate_draft(&self) -> f64 {
        self.rate_draft
    }

    pub(crate) fn set_symbol_draft(&mut self, text: String) {
        self.symbol_draft = text;
    }

    pub(crate) fn set_rate_draft(&mut self, value: f64) {
        self.rate_draft = value;
    }

    /// `Ok` only when both raw drafts validate; a copy captured at Save time.
    pub(crate) fn defaults_candidate(&self) -> Option<HourlyRateDefaults> {
        HourlyRateDefaults::new(&self.symbol_draft, self.rate_draft).ok()
    }

    pub(crate) fn defaults_are_valid(&self) -> bool {
        self.defaults_candidate().is_some()
    }

    pub(crate) fn error(&self) -> Option<&str> {
        self.save_error.as_deref()
    }

    pub(crate) fn record_error(&mut self, text: String) {
        self.save_error = Some(text);
    }

    pub(crate) fn clear_error(&mut self) {
        self.save_error = None;
    }

    /// Only a successful defaults save reaches here: both drafts become the
    /// canonical saved values; unrelated updates never call this.
    pub(crate) fn reconcile_defaults(&mut self, canonical: &HourlyRateDefaults) {
        self.symbol_draft = canonical.symbol().to_string();
        self.rate_draft = canonical.rate().amount();
    }
}

#[cfg(test)]
#[path = "settings_session_tests.rs"]
mod tests;
