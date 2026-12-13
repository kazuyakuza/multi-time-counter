//! Thin renderer for the Running tab's initial-time input row:
//! `Initial time:` label, monospace HH/MM/SS labels and colon separators, and
//! one DragValue editor per segment. Rendering only — no action draining, no
//! domain construction, no repository access, no button creation.

use std::ops::RangeInclusive;

use eframe::egui;

use super::initial_time_draft::{format_segment, parse_segment, InitialTimeDraft};
use crate::domain::OffsetSegments;

/// MM/SS clamp: committed values above 59 become 59; no rollover to the next segment.
const MAX_MINUTE_OR_SECOND: u32 = 59;
/// One unit per dragged logical pixel (spec R3).
const SEGMENT_DRAG_SPEED: f64 = 1.0;
/// Integer-only display: exactly zero decimals (spec R3).
const SEGMENT_DECIMAL_COUNT: usize = 0;

/// Param-object exception to the max-args rule: the mutable draft plus the
/// creation-enabled boolean shared with the `New timer` button.
pub struct InitialTimeInput<'a> {
    pub draft: &'a mut InitialTimeDraft,
    pub creation_enabled: bool,
}

/// One labelled segment editor: everything `render_segment` needs.
struct SegmentEdit<'a> {
    label: &'static str,
    value: &'a mut u32,
    range: RangeInclusive<u32>,
    creation_enabled: bool,
}

impl InitialTimeInput<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let OffsetSegments {
            hours,
            minutes,
            seconds,
        } = self.draft.segments_mut();
        let creation_enabled = self.creation_enabled;
        ui.horizontal_wrapped(|row| {
            row.label("Initial time:");
            render_segment(
                row,
                SegmentEdit {
                    label: "HH",
                    value: hours,
                    range: 0..=u32::MAX,
                    creation_enabled,
                },
            );
            row.label(egui::RichText::new(":").monospace());
            render_segment(
                row,
                SegmentEdit {
                    label: "MM",
                    value: minutes,
                    range: 0..=MAX_MINUTE_OR_SECOND,
                    creation_enabled,
                },
            );
            row.label(egui::RichText::new(":").monospace());
            render_segment(
                row,
                SegmentEdit {
                    label: "SS",
                    value: seconds,
                    range: 0..=MAX_MINUTE_OR_SECOND,
                    creation_enabled,
                },
            );
        });
    }
}

fn render_segment(ui: &mut egui::Ui, edit: SegmentEdit<'_>) {
    let label = ui.label(egui::RichText::new(edit.label).monospace());
    let drag_value = egui::DragValue::new(edit.value)
        .speed(SEGMENT_DRAG_SPEED)
        .fixed_decimals(SEGMENT_DECIMAL_COUNT)
        .update_while_editing(false)
        .range(edit.range.clone())
        .custom_formatter(|value, _| format_segment(value as u32))
        .custom_parser(|text| parse_segment(text).map(f64::from));
    ui.add_enabled(edit.creation_enabled, drag_value)
        .labelled_by(label.id);
}
