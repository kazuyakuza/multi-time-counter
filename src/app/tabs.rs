//! Tab dispatch: top-level selector row (Running | History | Settings) and the
//! three tab contents — Running lists running+paused timers as cards, History
//! is a read-only list of stopped cards, Settings is a Wave 5 placeholder. The
//! Running tab hosts the "New timer" action. Layout switching reuses this
//! content in Wave 5.

use eframe::egui;

use super::app_state::AppState;
use super::debounce::DebounceClock;
use super::timer_card::TimerCard;
use crate::domain::{TimerAction, UnixSeconds};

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

/// One user-initiated action queued by the tab content and applied by
/// `TempusDeckApp` after rendering (T3-D3).
pub enum TabAction {
    CreateTimer,
    Apply { timer_id: i64, action: TimerAction },
}

/// Param-object exception to the max-args rule: carries state + selection + now
/// plus the per-frame debounce and deferred-action queue.
pub struct TabView<'a> {
    pub app_state: &'a AppState,
    pub selected: &'a mut Tab,
    pub now: UnixSeconds,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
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

    fn render_running_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading(Tab::Running.label());
        self.show_new_timer_button(ui);
        egui::ScrollArea::vertical().show(ui, |scroll_ui| {
            self.render_active_cards(scroll_ui);
        });
    }

    fn show_new_timer_button(&mut self, ui: &mut egui::Ui) {
        let enabled = self.debounce.allow_creation();
        let response = ui.add_enabled(enabled, egui::Button::new("New timer"));
        if response.clicked() {
            self.debounce.mark_creation_used();
            self.actions.push(TabAction::CreateTimer);
        }
    }

    fn render_active_cards(&mut self, scroll_ui: &mut egui::Ui) {
        if !self.has_active_timers() {
            scroll_ui.label("No active timers.");
            return;
        }
        for stored_timer in self.app_state.running_timers() {
            let mut card = TimerCard {
                stored_timer,
                now: self.now,
                debounce: &mut *self.debounce,
                actions: &mut *self.actions,
            };
            card.show(scroll_ui);
        }
        for stored_timer in self.app_state.paused_timers() {
            let mut card = TimerCard {
                stored_timer,
                now: self.now,
                debounce: &mut *self.debounce,
                actions: &mut *self.actions,
            };
            card.show(scroll_ui);
        }
    }

    fn has_active_timers(&self) -> bool {
        !self.app_state.running_timers().is_empty() || !self.app_state.paused_timers().is_empty()
    }

    fn render_history_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading(Tab::History.label());
        egui::ScrollArea::vertical().show(ui, |scroll_ui| {
            if self.app_state.stopped_timers().is_empty() {
                scroll_ui.label("No stopped timers.");
                return;
            }
            for stored_timer in self.app_state.stopped_timers() {
                let mut card = TimerCard {
                    stored_timer,
                    now: self.now,
                    debounce: &mut *self.debounce,
                    actions: &mut *self.actions,
                };
                card.show(scroll_ui);
            }
        });
    }

    fn render_settings_tab(&self, ui: &mut egui::Ui) {
        ui.heading(Tab::Settings.label());
        ui.label("Settings (implemented in Wave 5).");
    }
}
