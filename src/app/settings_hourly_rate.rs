//! Thin hourly-mode checkbox, conditional symbol/rate editors and the explicit
//! Save button. Editing never persists; only Save queues copied defaults.

use eframe::egui;

use super::debounce::DebounceClock;
use super::settings_session::SettingsSession;
use super::tabs::TabAction;
use crate::domain::HourlyRate;
use crate::settings::{AppSettings, HourlyRateDefaults, SettingsUpdate};

const HOURLY_RATE_DECIMALS: usize = 2;
const HOURLY_RATE_DRAG_SPEED: f64 = 0.25;

pub struct SettingsHourlyRateView<'a> {
    pub settings: &'a AppSettings,
    pub session: &'a mut SettingsSession,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl SettingsHourlyRateView<'_> {
    pub fn render(&mut self, ui: &mut egui::Ui) {
        let enabled = self.settings.hourly_rate_mode_enabled();
        let mut mode = enabled;
        let response = ui.add_enabled(
            self.debounce.allow_hourly_rate_mode(),
            egui::Checkbox::new(&mut mode, "Enable hourly rate mode"),
        );
        let changes_mode = response.clicked() && mode != enabled;
        if changes_mode {
            self.mark_mode_change(mode);
        }
        if mode {
            self.render_defaults_editors(ui);
        }
    }

    fn mark_mode_change(&mut self, enabled: bool) {
        self.debounce.mark_hourly_rate_mode_used();
        self.session.clear_error();
        self.actions.push(TabAction::UpdateSettings {
            update: SettingsUpdate::HourlyRateMode(enabled),
        });
    }

    fn render_defaults_editors(&mut self, ui: &mut egui::Ui) {
        self.render_symbol_editor(ui);
        self.render_rate_editor(ui);
        let cached = self.settings.hourly_rate_defaults();
        let enabled = self.save_defaults_enabled(cached);
        let response = ui.add_enabled(enabled, egui::Button::new("Save hourly rate defaults"));
        if response.clicked() && enabled {
            self.mark_defaults_change();
        }
    }

    fn render_symbol_editor(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Default money symbol");
        let mut draft = self.session.symbol_draft().to_string();
        let editor = egui::TextEdit::singleline(&mut draft).desired_width(ui.available_width());
        ui.add(editor).labelled_by(label.id);
        self.session.set_symbol_draft(draft);
    }

    fn render_rate_editor(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Default hourly rate");
        let mut rate = self.session.rate_draft();
        let editor = egui::DragValue::new(&mut rate)
            .fixed_decimals(HOURLY_RATE_DECIMALS)
            .speed(HOURLY_RATE_DRAG_SPEED)
            .range(0.0..=f64::MAX)
            .update_while_editing(false)
            .custom_parser(parse_rate_text);
        ui.add(editor).labelled_by(label.id);
        self.session.set_rate_draft(rate);
    }

    fn save_defaults_enabled(&self, cached: &HourlyRateDefaults) -> bool {
        self.debounce.allow_hourly_rate_defaults()
            && self.session.defaults_are_valid()
            && self
                .session
                .defaults_candidate()
                .is_some_and(|candidate| candidate != *cached)
    }

    fn mark_defaults_change(&mut self) {
        if let Some(candidate) = self.session.defaults_candidate() {
            self.debounce.mark_hourly_rate_defaults_used();
            self.session.clear_error();
            self.actions.push(TabAction::UpdateSettings {
                update: SettingsUpdate::HourlyRateDefaults(candidate),
            });
        }
    }
}

fn parse_rate_text(text: &str) -> Option<f64> {
    text.parse::<f64>()
        .ok()
        .filter(|value| HourlyRate::new(*value).is_ok())
}
