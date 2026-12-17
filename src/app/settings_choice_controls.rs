//! Thin renderers for the time-display, layout and exit-behavior choice rows.
//! Every accepted change is validated and queued as a copied `TabAction`; no
//! renderer touches a repository, file, `AppState` or domain mutation directly.

use eframe::egui;

use super::debounce::DebounceClock;
use super::settings_session::SettingsSession;
use super::tabs::TabAction;
use crate::settings::{AppSettings, ExitBehavior, LayoutOrientation, SettingsUpdate};
use crate::time::SegmentVisibility;

pub struct SettingsChoiceControls<'a> {
    pub settings: &'a AppSettings,
    pub session: &'a mut SettingsSession,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl SettingsChoiceControls<'_> {
    pub fn render_time_display(&mut self, ui: &mut egui::Ui) {
        let visibility = self.settings.segment_visibility();
        ui.horizontal_wrapped(|row| {
            let mut show_hours = visibility.shows_hours();
            let hours = row.add_enabled(
                self.hours_toggle_enabled(visibility),
                egui::Checkbox::new(&mut show_hours, "Show HH (hours)"),
            );
            if hours.clicked() {
                self.queue_hours_change(show_hours, visibility);
            }
            row.label("MM (minutes) is always shown");
            let mut show_seconds = visibility.shows_seconds();
            let seconds = row.add_enabled(
                self.seconds_toggle_enabled(visibility),
                egui::Checkbox::new(&mut show_seconds, "Show SS (seconds)"),
            );
            if seconds.clicked() {
                self.queue_seconds_change(show_seconds, visibility);
            }
        });
    }

    fn hours_toggle_enabled(&self, visibility: SegmentVisibility) -> bool {
        self.debounce.allow_segment_visibility() && visibility.shows_seconds()
    }

    fn seconds_toggle_enabled(&self, visibility: SegmentVisibility) -> bool {
        self.debounce.allow_segment_visibility() && visibility.shows_hours()
    }

    fn queue_hours_change(&mut self, show_hours: bool, visibility: SegmentVisibility) {
        let candidate = SegmentVisibility::new(show_hours, visibility.shows_seconds());
        if let Ok(new_visibility) = candidate {
            self.mark_segment_change(new_visibility);
        }
    }

    fn queue_seconds_change(&mut self, show_seconds: bool, visibility: SegmentVisibility) {
        let candidate = SegmentVisibility::new(visibility.shows_hours(), show_seconds);
        if let Ok(new_visibility) = candidate {
            self.mark_segment_change(new_visibility);
        }
    }

    fn mark_segment_change(&mut self, visibility: SegmentVisibility) {
        self.debounce.mark_segment_visibility_used();
        self.session.clear_error();
        self.actions.push(TabAction::UpdateSettings {
            update: SettingsUpdate::SegmentVisibility(visibility),
        });
    }

    pub fn render_layout(&mut self, ui: &mut egui::Ui) {
        let cached = self.settings.layout_orientation();
        ui.horizontal_wrapped(|row| self.render_orientation_radios(row, cached));
    }

    fn render_orientation_radios(&mut self, ui: &mut egui::Ui, cached: LayoutOrientation) {
        for (candidate, label) in [
            (LayoutOrientation::Vertical, "Vertical list"),
            (LayoutOrientation::Horizontal, "Horizontal list"),
        ] {
            let selected = cached == candidate;
            let response = ui.add_enabled(
                self.debounce.allow_layout_orientation(),
                egui::RadioButton::new(selected, label),
            );
            let changes = response.clicked() && !selected;
            if changes {
                self.mark_orientation_change(candidate);
            }
        }
    }

    fn mark_orientation_change(&mut self, orientation: LayoutOrientation) {
        self.debounce.mark_layout_orientation_used();
        self.session.clear_error();
        self.actions.push(TabAction::UpdateSettings {
            update: SettingsUpdate::LayoutOrientation(orientation),
        });
    }

    pub fn render_exit_behavior(&mut self, ui: &mut egui::Ui) {
        let cached = self.settings.exit_behavior();
        ui.horizontal_wrapped(|row| self.render_exit_radios(row, cached));
    }

    fn render_exit_radios(&mut self, ui: &mut egui::Ui, cached: ExitBehavior) {
        for (candidate, label) in [
            (ExitBehavior::Close, "Close directly"),
            (ExitBehavior::Notify, "Notify before close"),
            (ExitBehavior::PauseAll, "Pause all running timers"),
            (ExitBehavior::StopAll, "Stop all running timers"),
        ] {
            let selected = cached == candidate;
            let response = ui.add_enabled(
                self.debounce.allow_exit_behavior_setting(),
                egui::RadioButton::new(selected, label),
            );
            let changes = response.clicked() && !selected;
            if changes {
                self.mark_exit_change(candidate);
            }
        }
    }

    fn mark_exit_change(&mut self, behavior: ExitBehavior) {
        self.debounce.mark_exit_behavior_setting_used();
        self.session.clear_error();
        self.actions.push(TabAction::UpdateSettings {
            update: SettingsUpdate::ExitBehavior(behavior),
        });
    }
}

#[cfg(test)]
#[path = "settings_choice_controls_tests.rs"]
mod tests;
