//! Thin renderer for the Running-tab creation rate row (Task 3 R7): checkbox
//! `Hourly rate`, read-only symbol label, one DragValue. Mutates ONLY the
//! shell-owned draft; queues nothing — the payload resolves at the `New timer`
//! click (R10). Disabled states reuse the single creation gate (R8).

use eframe::egui;

use crate::domain::HourlyRate;

use super::creation_rate_draft::CreationRateDraft;

/// Behavior constants (not style tokens), mirroring the Task 1 pattern (R7/R13).
const CREATION_RATE_DECIMALS: usize = 2;
const CREATION_RATE_DRAG_SPEED: f64 = 0.25;
const CREATION_RATE_LABEL: &str = "Hourly rate";

/// Param-object exception to the max-args rule.
pub struct CreationRateInput<'a> {
    pub draft: &'a mut CreationRateDraft,
    pub money_symbol: &'a str,
    pub creation_enabled: bool,
}

impl CreationRateInput<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let draft = &mut *self.draft;
        let money_symbol = self.money_symbol;
        let creation_enabled = self.creation_enabled;
        ui.horizontal_wrapped(|row| {
            let mut checked = draft.use_rate();
            let checkbox = row.add_enabled(
                creation_row_enabled(creation_enabled),
                egui::Checkbox::new(&mut checked, CREATION_RATE_LABEL),
            );
            draft.set_use_rate(checked);
            let use_rate = draft.use_rate();
            row.label(egui::RichText::new(money_symbol));
            let editor = egui::DragValue::new(draft.rate_value_mut())
                .fixed_decimals(CREATION_RATE_DECIMALS)
                .speed(CREATION_RATE_DRAG_SPEED)
                .range(0.0..=f64::MAX)
                .update_while_editing(false)
                .custom_parser(try_parse_rate);
            let response = row.add_enabled(rate_editor_enabled(creation_enabled, use_rate), editor);
            response.labelled_by(checkbox.id);
        });
    }
}

/// Named helper (single-section boolean rule): the checkbox is gated ONLY by
/// the reused creation gate, independent of `use_rate` (R8).
fn creation_row_enabled(creation_enabled: bool) -> bool {
    creation_enabled
}

/// Named helper: the editor is additionally closed while unchecked; unchecked
/// leaves it visible but greyed (layout-stable, R7).
fn rate_editor_enabled(creation_enabled: bool, use_rate: bool) -> bool {
    use_rate && creation_enabled
}

/// Accepts only text that parses to `f64` AND passes `HourlyRate::new`, so
/// negative/NaN/infinite/malformed commits are impossible (R7).
fn try_parse_rate(text: &str) -> Option<f64> {
    let amount = text.parse::<f64>().ok()?;
    HourlyRate::new(amount).ok().map(|rate| rate.amount())
}
