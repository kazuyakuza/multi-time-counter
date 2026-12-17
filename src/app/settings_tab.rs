//! The Settings tab: one vertical ScrollArea with a fixed section order and
//! the read-only About line last. The tab selector stays outside (in `tabs.rs`).

use eframe::egui;

use super::app_state::AppState;
use super::debounce::DebounceClock;
use super::settings_choice_controls::SettingsChoiceControls;
use super::settings_hourly_rate::SettingsHourlyRateView;
use super::settings_session::SettingsSession;
use super::style;
use super::tabs::TabAction;

pub struct SettingsTabView<'a> {
    pub app_state: &'a AppState,
    pub session: &'a mut SettingsSession,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl SettingsTabView<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |scroll| {
            self.render_time_display_section(scroll);
            scroll.add_space(style::SETTINGS_SECTION_SPACING);
            self.render_layout_section(scroll);
            scroll.add_space(style::SETTINGS_SECTION_SPACING);
            self.render_exit_behavior_section(scroll);
            scroll.add_space(style::SETTINGS_SECTION_SPACING);
            self.render_hourly_rate_section(scroll);
            self.render_error_row_if_present(scroll);
            scroll.add_space(style::SETTINGS_SECTION_SPACING);
            self.render_about_section(scroll);
        });
    }

    fn render_time_display_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Time display");
        let mut controls = SettingsChoiceControls {
            settings: self.app_state.settings(),
            session: &mut *self.session,
            debounce: &mut *self.debounce,
            actions: &mut *self.actions,
        };
        controls.render_time_display(ui);
    }

    fn render_layout_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Layout");
        let mut controls = SettingsChoiceControls {
            settings: self.app_state.settings(),
            session: &mut *self.session,
            debounce: &mut *self.debounce,
            actions: &mut *self.actions,
        };
        controls.render_layout(ui);
    }

    fn render_exit_behavior_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Exit behavior");
        let mut controls = SettingsChoiceControls {
            settings: self.app_state.settings(),
            session: &mut *self.session,
            debounce: &mut *self.debounce,
            actions: &mut *self.actions,
        };
        controls.render_exit_behavior(ui);
    }

    fn render_hourly_rate_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Hourly rate");
        let mut view = SettingsHourlyRateView {
            settings: self.app_state.settings(),
            session: &mut *self.session,
            debounce: &mut *self.debounce,
            actions: &mut *self.actions,
        };
        view.render(ui);
    }

    fn render_error_row_if_present(&self, ui: &mut egui::Ui) {
        if let Some(text) = self.session.error() {
            ui.add_space(style::SETTINGS_SECTION_SPACING);
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Settings save error: {text}"),
            );
        }
    }

    fn render_about_section(&self, ui: &mut egui::Ui) {
        section_label(ui, "About");
        let version_text = format!("TempusDeck v{}", env!("CARGO_PKG_VERSION"));
        ui.add(egui::Label::new(version_text).wrap_mode(egui::TextWrapMode::Extend));
    }
}

fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).strong()));
}
