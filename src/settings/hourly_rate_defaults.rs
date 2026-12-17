//! Validated hourly-rate defaults: a canonical single-line money symbol and
//! the existing `HourlyRate` value. No persistence or UI.

use crate::domain::HourlyRate;

const DEFAULT_MONEY_SYMBOL: &str = "¤";
const DEFAULT_RATE_AMOUNT: f64 = 0.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HourlyRateDefaults {
    symbol: String,
    rate: HourlyRate,
}

impl HourlyRateDefaults {
    /// Trims surrounding whitespace; rejects empty text and any Unicode
    /// control character; validates the rate through `HourlyRate::new`.
    #[allow(clippy::result_unit_err)]
    pub(crate) fn new(symbol_text: &str, amount: f64) -> Result<Self, ()> {
        let symbol = symbol_text.trim();
        if !is_valid_symbol_text(symbol) {
            return Err(());
        }
        let rate = HourlyRate::new(amount).map_err(|_| ())?;
        Ok(Self {
            symbol: symbol.to_string(),
            rate,
        })
    }

    pub(crate) fn symbol(&self) -> &str {
        &self.symbol
    }

    pub(crate) fn rate(&self) -> HourlyRate {
        self.rate
    }
}

impl Default for HourlyRateDefaults {
    fn default() -> Self {
        Self {
            symbol: DEFAULT_MONEY_SYMBOL.to_string(),
            rate: HourlyRate::new(DEFAULT_RATE_AMOUNT).expect("zero rate is valid"),
        }
    }
}

pub(crate) fn is_valid_symbol_text(text: &str) -> bool {
    let symbol = text.trim();
    !symbol.is_empty() && !symbol.chars().any(char::is_control)
}

#[cfg(test)]
#[path = "hourly_rate_defaults_tests.rs"]
mod tests;
