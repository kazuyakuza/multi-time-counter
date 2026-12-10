//! Tab dispatch: top-level selector row (Running | History | Settings) and the
//! three tab contents — Running lists running+paused timers, History is a
//! read-only list of stopped timers, Settings is a Wave 5 placeholder. Row
//! rendering is provisional — Task 3 replaces it with timer cards
//! (`timer_card.rs`); layout switching reuses this content in Wave 5.

use eframe::egui;

use super::app_state::AppState;
use crate::domain::{Timer, TimerState};
use crate::time::format_iso_utc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Running,
    History,
    Settings,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Running => "Running",
            Tab::History => "History",
            Tab::Settings => "Settings",
        }
    }
}

/// Param-object exception to the max-args rule: carries state + selection together.
pub struct TabView<'a> {
    pub app_state: &'a AppState,
    pub selected: &'a mut Tab,
}

impl TabView<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.show_selector_row(ui);
        ui.separator();
        match *self.selected {
            Tab::Running => self.render_running_tab(ui),
            Tab::History => self.render_history_tab(ui),
            Tab::Settings => self.render_settings_tab(ui),
        }
    }

    fn show_selector_row(&mut self, ui: &mut egui::Ui) {
        let mut selection = *self.selected;
        ui.horizontal(|selector| {
            for tab in [Tab::Running, Tab::History, Tab::Settings] {
                selector.selectable_value(&mut selection, tab, tab.label());
            }
        });
        *self.selected = selection;
    }

    fn render_running_tab(&self, ui: &mut egui::Ui) {
        ui.heading(Tab::Running.label());
        let has_active_timers = !self.app_state.running_timers().is_empty()
            || !self.app_state.paused_timers().is_empty();
        if has_active_timers {
            for stored_timer in self.app_state.running_timers() {
                provisional_running_row(ui, stored_timer.timer());
            }
            for stored_timer in self.app_state.paused_timers() {
                provisional_running_row(ui, stored_timer.timer());
            }
        } else {
            ui.label("No active timers.");
        }
    }

    fn render_history_tab(&self, ui: &mut egui::Ui) {
        ui.heading(Tab::History.label());
        if self.app_state.stopped_timers().is_empty() {
            ui.label("No stopped timers.");
            return;
        }
        for stored_timer in self.app_state.stopped_timers() {
            provisional_stopped_row(ui, stored_timer.timer());
        }
    }

    fn render_settings_tab(&self, ui: &mut egui::Ui) {
        ui.heading(Tab::Settings.label());
        ui.label("Settings (implemented in Wave 5).");
    }
}

fn provisional_running_row(ui: &mut egui::Ui, timer: &Timer) {
    let state_text = match timer.state() {
        TimerState::Running => "Running",
        TimerState::Paused => "Paused",
        TimerState::Stopped => "Stopped",
    };
    ui.label(format!("{} — {}", timer.display_name(), state_text));
}

fn provisional_stopped_row(ui: &mut egui::Ui, timer: &Timer) {
    let stop_text = timer
        .stopped_at()
        .map(format_iso_utc)
        .unwrap_or_else(|| "-".to_string());
    ui.label(format!("{} — {}", timer.display_name(), stop_text));
}
