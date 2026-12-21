//! Tab dispatch: top-level selector row (Running | History | Settings) and the
//! three tab contents — Running lists running+paused timers as cards, History
//! lists stopped cards with session-only Remove and a conditional Restore row,
//! Settings renders the Settings tab (`SettingsTabView`). The Running tab hosts the initial-time input
//! row, a conditional per-timer creation-rate row (Task 3, only while the mode is enabled), then the
//! `New timer` + `Pause all` action row (Task 5). Card-list containers live in the
//! private `card_lists` child and are dispatched per orientation (Task 2 R4); selector, creation,
//! action and Restore rows stay outside every scroll container.

mod card_lists;

use eframe::egui;

use super::app_state::AppState;
use super::creation_rate_draft::CreationRateDraft;
use super::creation_rate_input::CreationRateInput;
use super::debounce::DebounceClock;
use super::initial_time_draft::InitialTimeDraft;
use super::initial_time_input::InitialTimeInput;
use super::pause_all_button::PauseAllButton;
use super::settings_session::SettingsSession;
use super::settings_tab::SettingsTabView;
use super::style;
use super::window_sizing::WindowOrientation;
use crate::domain::UnixSeconds;

pub(crate) use super::tab_action::TabAction;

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

/// Param-object exception to the max-args rule: carries state + selection + now
/// plus the per-frame debounce, the shell-owned creation draft (kept across
/// frames) and the deferred-action queue.
pub struct TabView<'a> {
    pub app_state: &'a AppState,
    pub selected: &'a mut Tab,
    pub orientation: WindowOrientation,
    pub now: UnixSeconds,
    pub debounce: &'a mut DebounceClock,
    pub initial_time_draft: &'a mut InitialTimeDraft,
    pub creation_rate_draft: &'a mut CreationRateDraft,
    pub settings_session: &'a mut SettingsSession,
    pub actions: &'a mut Vec<TabAction>,
}

impl<'a> TabView<'a> {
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
        self.show_creation_controls(ui);
        self.show_active_card_list(ui);
    }

    /// Creation gate is checked once per frame and drives the three segment
    /// editors AND the `New timer` button (V46) — and now the rate controls
    /// (R8). Input/rate rows and spacing stay outside the card `ScrollArea`.
    fn show_creation_controls(&mut self, ui: &mut egui::Ui) {
        let creation_enabled = self.debounce.allow_creation();
        let mut input = InitialTimeInput {
            draft: self.initial_time_draft,
            creation_enabled,
        };
        input.show(ui);
        if self.app_state.settings().hourly_rate_mode_enabled() {
            let mut rate_input = CreationRateInput {
                draft: self.creation_rate_draft,
                money_symbol: self.app_state.settings().hourly_rate_defaults().symbol(),
                creation_enabled,
            };
            rate_input.show(ui);
        }
        ui.add_space(style::INITIAL_TIME_ACTION_SPACING);
        self.show_running_action_row(ui, creation_enabled);
    }

    /// Task 5 (spec R1): one wrapping action row between the initial-time input
    /// and the card `ScrollArea` — `New timer` first, then `Pause all`. The whole
    /// row stays OUTSIDE the scroll region.
    fn show_running_action_row(&mut self, ui: &mut egui::Ui, creation_enabled: bool) {
        ui.horizontal_wrapped(|row_ui| {
            self.show_new_timer_button(row_ui, creation_enabled);
            let mut pause_all = PauseAllButton {
                running_timers: self.app_state.running_timers(),
                debounce: &mut *self.debounce,
                actions: &mut *self.actions,
            };
            pause_all.show(row_ui);
        });
    }

    fn show_new_timer_button(&mut self, ui: &mut egui::Ui, enabled: bool) {
        let response = ui.add_enabled(enabled, egui::Button::new("New timer"));
        if response.clicked() {
            self.debounce.mark_creation_used();
            self.actions.push(TabAction::CreateTimer {
                initial_segments: self.initial_time_draft.segments(),
                hourly_rate: self
                    .creation_rate_draft
                    .resolved_rate_for_mode(self.app_state.settings().hourly_rate_mode_enabled()),
            });
        }
    }

    fn render_history_tab(&mut self, ui: &mut egui::Ui) {
        self.show_restore_controls(ui);
        self.show_stopped_card_list(ui);
    }

    fn show_restore_controls(&mut self, ui: &mut egui::Ui) {
        if self.app_state.removed_history_timer_count() == 0 {
            return;
        }
        let enabled = self.debounce.allow_history_restore_prompt();
        let response = ui.add_enabled(enabled, egui::Button::new("Restore"));
        if response.clicked() {
            self.debounce.mark_history_restore_prompt_used();
            self.actions.push(TabAction::OpenHistoryRestoreDialog);
        }
        ui.add_space(style::HISTORY_ACTION_SPACING);
    }

    fn render_settings_tab(&mut self, ui: &mut egui::Ui) {
        let mut view = SettingsTabView {
            app_state: self.app_state,
            orientation: self.orientation,
            session: &mut *self.settings_session,
            debounce: &mut *self.debounce,
            actions: &mut *self.actions,
        };
        view.show(ui);
    }
}
