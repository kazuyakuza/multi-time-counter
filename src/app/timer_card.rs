//! One timer card: display name, live HH:MM:SS elapsed readout, start ISO
//! date/time (plus, for stopped timers, the stop ISO date/time beneath it),
//! and the state-valid action buttons with debounce. Every card state also
//! shows a tertiary `Info` button that queues `TabAction::OpenInfo`; the
//! button is a details/editing entry point, not a lifecycle transition, and
//! is allowed in History (V57/V62).
//! Rendering only: actions are deferred through `TabAction` and applied by
//! `TempusDeckApp`; no repository or connection access lives here. Name and
//! comment editing lives only in the per-timer info window (`info_window`),
//! never inline on the card row; History rows stay readonly otherwise.
//! Hierarchy per card:
//! dominant monospaced elapsed readout (primary); name heading + separator
//! and Body-size ISO timestamps (secondary); tertiary debounced buttons.
//! Sizes and spacing come from the `style` module.

use eframe::egui;

use super::debounce::{DebounceAction, DebounceClock};
use super::style;
use super::tabs::TabAction;
use crate::domain::{elapsed_seconds, TimerAction, TimerState, UnixSeconds};
use crate::persistence::StoredTimer;
use crate::time::{format_hhmmss, format_iso_utc, SegmentVisibility};

const ELAPSED_ERROR_TEXT: &str = "--:--:--";

/// Param-object exception to the max-args rule: everything one card needs per frame.
pub struct TimerCard<'a> {
    pub stored_timer: &'a StoredTimer,
    pub now: UnixSeconds,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl TimerCard<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style()).show(ui, |card_ui| {
            self.render_name(card_ui);
            self.render_elapsed(card_ui);
            card_ui.add_space(style::CARD_SECTION_SPACING);
            self.render_timestamp(card_ui);
            card_ui.add_space(style::CARD_SECTION_SPACING);
            self.render_buttons(card_ui);
        });
        ui.add_space(style::CARD_SPACING);
    }

    fn render_name(&self, ui: &mut egui::Ui) {
        let name = self.stored_timer.timer().display_name();
        ui.add(egui::Label::new(
            egui::RichText::new(name).heading().strong(),
        ));
        ui.separator();
    }

    fn render_elapsed(&self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new(self.elapsed_text())
                .monospace()
                .size(style::ELAPSED_TEXT_SIZE),
        );
    }

    fn elapsed_text(&self) -> String {
        match elapsed_seconds(self.stored_timer.timer(), self.now) {
            Ok(seconds) => format_hhmmss(seconds, SegmentVisibility::all_visible()),
            Err(_) => ELAPSED_ERROR_TEXT.to_string(),
        }
    }

    fn render_timestamp(&self, ui: &mut egui::Ui) {
        let timer = self.stored_timer.timer();
        ui.label(format!("Started: {}", format_iso_utc(timer.started_at())));
        if let TimerState::Stopped = timer.state() {
            let stop_text = timer
                .stopped_at()
                .map(format_iso_utc)
                .unwrap_or_else(|| "-".to_string());
            ui.label(format!("Stopped: {stop_text}"));
        }
    }

    fn render_buttons(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|row| match self.stored_timer.timer().state() {
            TimerState::Running => {
                self.render_action_button(row, TimerAction::Pause);
                self.render_action_button(row, TimerAction::Stop);
                self.render_info_button(row);
            }
            TimerState::Paused => {
                self.render_action_button(row, TimerAction::Resume);
                self.render_action_button(row, TimerAction::Stop);
                self.render_info_button(row);
            }
            TimerState::Stopped => self.render_info_button(row),
        });
    }

    fn render_action_button(&mut self, ui: &mut egui::Ui, action: TimerAction) {
        let timer_id = self.stored_timer.id();
        let enabled = self
            .debounce
            .allow(timer_id, DebounceAction::Transition(action));
        let response = ui.add_enabled(enabled, egui::Button::new(button_label(action)));
        if response.clicked() {
            self.debounce
                .mark_used(timer_id, DebounceAction::Transition(action));
            self.actions.push(TabAction::Apply { timer_id, action });
        }
    }

    fn render_info_button(&mut self, ui: &mut egui::Ui) {
        let timer_id = self.stored_timer.id();
        let enabled = self.debounce.allow(timer_id, DebounceAction::OpenInfo);
        let response = ui.add_enabled(enabled, egui::Button::new("Info"));
        if response.clicked() {
            self.debounce.mark_used(timer_id, DebounceAction::OpenInfo);
            self.actions.push(TabAction::OpenInfo { timer_id });
        }
    }
}

fn button_label(action: TimerAction) -> &'static str {
    match action {
        TimerAction::Pause => "Pause",
        TimerAction::Resume => "Resume",
        TimerAction::Stop => "Stop",
    }
}
