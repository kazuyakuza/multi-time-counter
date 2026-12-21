//! Crate-private card rate/total row (Task 3 R5): one read-only Body label
//! at the timestamp tier, rendered only when the timer has a rate. The live
//! total reuses `counted_cost` verbatim — Running recomputes per frame,
//! Paused freezes (counted time excludes the current pause), Stopped is
//! final; `Ok(None)`/`Err` render `unavailable`. No cost math here.

use eframe::egui;

use super::info_window_state::counted_cost;
use super::style;
use crate::domain::{DomainError, Timer, UnixSeconds};

/// Same precision as the info-window rows (D2 may unify later; R5).
const MONEY_DECIMAL_PLACES: usize = 2;

/// Pure text builder (R5, pinned format). The `cost_result` is passed in so
/// every outcome — including `Err` — is testable egui-free.
pub fn rate_row_text(
    money_symbol: &str,
    rate_amount: f64,
    cost_result: Result<Option<f64>, DomainError>,
) -> String {
    let rate_part = format!(
        "{symbol} {rate:.prec$}/h",
        symbol = money_symbol,
        rate = rate_amount,
        prec = MONEY_DECIMAL_PLACES
    );
    let total_part = match cost_result {
        Ok(Some(cost)) => format!(
            "{symbol} {cost:.prec$}",
            symbol = money_symbol,
            cost = cost,
            prec = MONEY_DECIMAL_PLACES
        ),
        Ok(None) | Err(_) => "unavailable".to_string(),
    };
    format!("Rate: {} — Total: {}", rate_part, total_part)
}

/// Pure early-return decision (R4/R16.6): `None` without a rate — no row
/// content exists anywhere for unrated timers, even while the mode is on.
fn rate_row_of(timer: &Timer, now: UnixSeconds, money_symbol: &str) -> Option<String> {
    let rate = timer.hourly_rate()?;
    Some(rate_row_text(
        money_symbol,
        rate.amount(),
        counted_cost(timer, now),
    ))
}

/// Thin renderer: one ordinary Body label at the From/To text tier (R5/R13);
/// display-only, no interaction, no debounce key, queues nothing.
pub fn show_rate_row(ui: &mut egui::Ui, timer: &Timer, now: UnixSeconds, money_symbol: &str) {
    if let Some(text) = rate_row_of(timer, now, money_symbol) {
        ui.label(egui::RichText::new(text).size(style::TIMER_TIMESTAMP_TEXT_SIZE));
    }
}

#[cfg(test)]
#[path = "card_rate_row_tests.rs"]
mod tests;
