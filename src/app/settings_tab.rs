//! The Settings tab: the vertical Task 1 form is byte-identical; the horizontal
//! arrangement is one `horizontal_wrapped` row of self-contained vertical
//! section columns inside `ScrollArea::both` (DT2-1). The fixed section order
//! and read-only About line last hold in both orientations. The tab selector
//! stays outside (in `tabs.rs`).

use eframe::egui;

use super::app_state::AppState;
use super::debounce::DebounceClock;
use super::settings_choice_controls::SettingsChoiceControls;
use super::settings_hourly_rate::SettingsHourlyRateView;
use super::settings_session::SettingsSession;
use super::style;
use super::tabs::TabAction;
use super::window_sizing::WindowOrientation;

pub struct SettingsTabView<'a> {
    pub app_state: &'a AppState,
    pub orientation: WindowOrientation,
    pub session: &'a mut SettingsSession,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl SettingsTabView<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        match self.orientation {
            WindowOrientation::Vertical => self.show_vertical_form(ui),
            WindowOrientation::Horizontal => self.show_horizontal_form(ui),
        }
    }

    /// Task 1 vertical form, byte-identical (DT2-1).
    fn show_vertical_form(&mut self, ui: &mut egui::Ui) {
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

    /// DT2-1 horizontal arrangement: ONE horizontal_wrapped row of
    /// self-contained vertical section columns inside `ScrollArea::both`,
    /// fixed reading order = Task 1 R1 top-to-bottom, About right-most/last.
    /// Every column is at least CARD_WIDTH_TARGET wide (frozen token reuse,
    /// no new token); the row wraps when columns exceed the width.
    fn show_horizontal_form(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::both().show(ui, |scroll| {
            scroll.horizontal_wrapped(|row| {
                self.show_horizontal_columns(row);
            });
        });
    }

    /// The six DT2-1 columns at nesting depth ≤ 2 (max-depth rule).
    fn show_horizontal_columns(&mut self, row: &mut egui::Ui) {
        row.vertical(|column| {
            column.set_min_width(style::CARD_WIDTH_TARGET);
            self.render_time_display_section(column);
        });
        row.vertical(|column| {
            column.set_min_width(style::CARD_WIDTH_TARGET);
            self.render_layout_section(column);
        });
        row.vertical(|column| {
            column.set_min_width(style::CARD_WIDTH_TARGET);
            self.render_exit_behavior_section(column);
        });
        row.vertical(|column| {
            column.set_min_width(style::CARD_WIDTH_TARGET);
            self.render_hourly_rate_section(column);
        });
        self.render_horizontal_error_column(row);
        row.vertical(|column| {
            column.set_min_width(style::CARD_WIDTH_TARGET);
            self.render_about_section(column);
        });
    }

    fn render_horizontal_error_column(&mut self, row: &mut egui::Ui) {
        if self.session.error().is_none() {
            return;
        }
        row.vertical(|column| {
            column.set_min_width(style::CARD_WIDTH_TARGET);
            self.render_error_row_if_present(column);
        });
    }

    fn choice_controls(&mut self) -> SettingsChoiceControls<'_> {
        SettingsChoiceControls {
            settings: self.app_state.settings(),
            session: &mut *self.session,
            debounce: &mut *self.debounce,
            actions: &mut *self.actions,
        }
    }

    fn render_time_display_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Time display");
        self.choice_controls().render_time_display(ui);
    }

    fn render_layout_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Layout");
        self.choice_controls().render_layout(ui);
    }

    fn render_exit_behavior_section(&mut self, ui: &mut egui::Ui) {
        section_label(ui, "Exit behavior");
        self.choice_controls().render_exit_behavior(ui);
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
