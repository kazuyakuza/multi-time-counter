//! Tab dispatch stub: the selector row and real tab contents arrive in Wave 2
//! Task 2; layout switching reuses this content in Wave 5.

use eframe::egui;

use super::app_state::AppState;

/// The selector row that constructs `History` and `Settings` arrives in Wave 2 Task 2.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Running,
    History,
    Settings,
}

/// Param-object exception to the max-args rule: carries state + selection together.
pub struct TabView<'a> {
    pub app_state: &'a AppState,
    pub selected: Tab,
}

impl TabView<'_> {
    pub fn render(&self, ui: &mut egui::Ui) {
        match self.selected {
            Tab::Running => self.running(ui),
            Tab::History => self.history(ui),
            Tab::Settings => self.settings(ui),
        }
    }

    fn running(&self, ui: &mut egui::Ui) {
        ui.heading("Running");
        let active_count =
            self.app_state.running_timers().len() + self.app_state.paused_timers().len();
        ui.label(format!("{active_count} active timer(s)"));
    }

    fn history(&self, ui: &mut egui::Ui) {
        ui.heading("History");
        ui.label(format!(
            "{} stopped timer(s)",
            self.app_state.stopped_timers().len()
        ));
    }

    fn settings(&self, ui: &mut egui::Ui) {
        ui.heading("Settings");
    }
}
