//! One timer card: display name, live HH:MM:SS elapsed readout in a counter row
//! with state-valid lifecycle glyph buttons right-aligned and vertically centered,
//! then `From:`/`To:` human-readable UTC timestamps with an optional rate/total
//! row and a tertiary bottom action
//! row — `Info` in every state, plus `Remove` only for Stopped cards (History).
//! Lifecycle buttons carry tooltips and accessibility labels. Rendering only:
//! actions are deferred through `TabAction` and applied by `TempusDeckApp`; no
//! repository/connection or clock access lives here. Name/comment editing lives
//! only in the info window, never inline on the card. Sizes and spacing come from
//! the `style` module.

use eframe::egui;
use eframe::egui::{WidgetInfo, WidgetType};

use super::card_rate_row;
use super::debounce::{DebounceAction, DebounceClock};
use super::style;
use super::tabs::TabAction;
use crate::domain::{elapsed_seconds, Timer, TimerAction, TimerState, UnixSeconds};
use crate::persistence::StoredTimer;
use crate::time::{format_hhmmss, format_human_utc, SegmentVisibility};

const ELAPSED_ERROR_TEXT: &str = "--:--:--";

/// Param-object exception to the max-args rule: everything one card needs per frame.
pub struct TimerCard<'a> {
    pub stored_timer: &'a StoredTimer,
    pub now: UnixSeconds,
    pub segment_visibility: SegmentVisibility,
    pub money_symbol: &'a str,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl TimerCard<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style()).show(ui, |card_ui| {
            self.render_name(card_ui);
            self.render_counter_row(card_ui);
            card_ui.add_space(style::CARD_SECTION_SPACING);
            self.render_timestamps(card_ui);
            card_ui.add_space(style::CARD_SECTION_SPACING);
            self.render_bottom_actions(card_ui);
        });
        ui.add_space(style::CARD_SPACING);
    }

    fn render_name(&self, ui: &mut egui::Ui) {
        let name = self.stored_timer.timer().display_name();
        ui.add(egui::Label::new(
            egui::RichText::new(name)
                .strong()
                .size(style::TIMER_NAME_TEXT_SIZE),
        ));
        ui.separator();
    }

    fn render_counter_row(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|row| {
            self.render_elapsed(row);
            row.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |action_row| {
                    action_row.spacing_mut().item_spacing.x = style::ACTION_ICON_SPACING;
                    self.render_lifecycle_buttons(action_row);
                },
            );
        });
    }

    fn render_lifecycle_buttons(&mut self, ui: &mut egui::Ui) {
        match self.stored_timer.timer().state() {
            TimerState::Running => {
                self.render_action_button(ui, TimerAction::Stop);
                self.render_action_button(ui, TimerAction::Pause);
            }
            TimerState::Paused => {
                self.render_action_button(ui, TimerAction::Stop);
                self.render_action_button(ui, TimerAction::Resume);
            }
            TimerState::Stopped => {}
        }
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
            Ok(seconds) => format_hhmmss(seconds, self.segment_visibility),
            Err(_) => ELAPSED_ERROR_TEXT.to_string(),
        }
    }

    fn render_timestamps(&self, ui: &mut egui::Ui) {
        let timer = self.stored_timer.timer();
        ui.label(timestamp_label(format!(
            "From: {}",
            format_human_utc(timer.started_at())
        )));
        card_rate_row::show_rate_row(ui, timer, self.now, self.money_symbol);
        if let TimerState::Stopped = timer.state() {
            ui.label(timestamp_label(stopped_row_text(timer)));
        }
    }

    fn render_action_button(&mut self, ui: &mut egui::Ui, action: TimerAction) {
        let timer_id = self.stored_timer.id();
        let enabled = self
            .debounce
            .allow(timer_id, DebounceAction::Transition(action));
        let response = ui
            .add_enabled(enabled, lifecycle_button(action))
            .on_hover_text(action_label(action));
        response
            .widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, action_label(action)));
        if response.clicked() {
            self.debounce
                .mark_used(timer_id, DebounceAction::Transition(action));
            self.actions.push(TabAction::Apply { timer_id, action });
        }
    }

    fn render_bottom_actions(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|row| {
            self.render_info_button(row);
            if let TimerState::Stopped = self.stored_timer.timer().state() {
                self.render_remove_button(row);
            }
        });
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

    fn render_remove_button(&mut self, ui: &mut egui::Ui) {
        let timer_id = self.stored_timer.id();
        let enabled = self
            .debounce
            .allow(timer_id, DebounceAction::RemoveHistoryTimer);
        let response = ui.add_enabled(enabled, egui::Button::new("Remove"));
        if response.clicked() {
            self.debounce
                .mark_used(timer_id, DebounceAction::RemoveHistoryTimer);
            self.actions
                .push(TabAction::RemoveHistoryTimer { timer_id });
        }
    }
}

fn lifecycle_button(action: TimerAction) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(action_glyph(action)).size(style::ACTION_ICON_TEXT_SIZE))
        .min_size(egui::Vec2::splat(style::ACTION_ICON_BUTTON_SIZE))
}

fn action_glyph(action: TimerAction) -> &'static str {
    match action {
        TimerAction::Pause => "⏸",
        TimerAction::Resume => "▶",
        TimerAction::Stop => "⏹",
    }
}

fn action_label(action: TimerAction) -> &'static str {
    match action {
        TimerAction::Pause => "Pause",
        TimerAction::Resume => "Resume",
        TimerAction::Stop => "Stop",
    }
}

fn stopped_row_text(timer: &Timer) -> String {
    let stop_text = timer
        .stopped_at()
        .map(format_human_utc)
        .unwrap_or_else(|| "-".to_string());
    format!("To: {stop_text}")
}

fn timestamp_label(text: String) -> egui::RichText {
    egui::RichText::new(text).size(style::TIMER_TIMESTAMP_TEXT_SIZE)
}
