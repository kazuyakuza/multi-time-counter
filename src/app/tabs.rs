//! Tab dispatch: top-level selector row (Running | History | Settings) and the
//! three tab contents — Running lists running+paused timers as cards, History
//! lists stopped cards with session-only Remove and a conditional Restore row,
//! Settings is a Wave 5 placeholder. The Running tab hosts the initial-time input
//! row above the `New timer` + `Pause all` action row (Task 5). Layout switching
//! reuses this content in Wave 5.

use eframe::egui;

use super::app_state::AppState;
use super::debounce::DebounceClock;
use super::initial_time_draft::InitialTimeDraft;
use super::initial_time_input::InitialTimeInput;
use super::pause_all_button::PauseAllButton;
use super::style;
use super::timer_card::TimerCard;
use crate::domain::{OffsetSegments, TimerAction, UnixSeconds};
use crate::persistence::{StoredTimer, TimerDetailsUpdate};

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

/// One user-initiated action queued by the tab content or an info window
/// and applied by the shell's action drain after rendering.
pub enum TabAction {
    /// New timer with the given initial HH/MM/SS offset — a copy of the draft
    /// captured at click time, so later edits cannot alter the queued creation.
    CreateTimer {
        initial_segments: OffsetSegments,
    },
    Apply {
        timer_id: i64,
        action: TimerAction,
    },
    /// Open (or keep open, idempotently) the per-timer info window.
    OpenInfo {
        timer_id: i64,
    },
    /// Commit one info window's name and comment drafts together; the
    /// payload is a copy captured at click time, so later typing cannot
    /// mutate the queued update.
    SaveTimerDetails {
        update: TimerDetailsUpdate,
    },
    /// Hide one visible stopped History card in the session temp table.
    RemoveHistoryTimer {
        timer_id: i64,
    },
    /// Open the Restore confirmation prompt (a zero count never opens it).
    OpenHistoryRestoreDialog,
    /// Confirmed bulk restore of every removed timer (queued only by the modal Yes).
    RestoreRemovedHistoryTimers,
}

/// Param-object exception to the max-args rule: carries state + selection + now
/// plus the per-frame debounce, the shell-owned creation draft (kept across
/// frames) and the deferred-action queue.
pub struct TabView<'a> {
    pub app_state: &'a AppState,
    pub selected: &'a mut Tab,
    pub now: UnixSeconds,
    pub debounce: &'a mut DebounceClock,
    pub initial_time_draft: &'a mut InitialTimeDraft,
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
        egui::ScrollArea::vertical().show(ui, |scroll_ui| {
            self.render_active_cards(scroll_ui);
        });
    }

    /// Creation gate is checked once per frame and drives the three segment
    /// editors AND the `New timer` button (V46). Input row and spacing stay
    /// outside the card `ScrollArea` (V36).
    fn show_creation_controls(&mut self, ui: &mut egui::Ui) {
        let creation_enabled = self.debounce.allow_creation();
        let mut input = InitialTimeInput {
            draft: self.initial_time_draft,
            creation_enabled,
        };
        input.show(ui);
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
            });
        }
    }

    fn render_active_cards(&mut self, scroll_ui: &mut egui::Ui) {
        if self.app_state.active_timers_newest_first().is_empty() {
            scroll_ui.label("No active timers.");
            return;
        }
        self.render_cards(scroll_ui, self.app_state.active_timers_newest_first());
    }

    fn render_cards(&mut self, scroll_ui: &mut egui::Ui, stored_timers: &'a [StoredTimer]) {
        for stored_timer in stored_timers {
            let mut card = TimerCard {
                stored_timer,
                now: self.now,
                debounce: &mut *self.debounce,
                actions: &mut *self.actions,
            };
            card.show(scroll_ui);
        }
    }

    fn render_history_tab(&mut self, ui: &mut egui::Ui) {
        self.show_restore_controls(ui);
        egui::ScrollArea::vertical().show(ui, |scroll_ui| {
            if self.app_state.stopped_timers().is_empty() {
                scroll_ui.label("No stopped timers.");
                return;
            }
            self.render_cards(scroll_ui, self.app_state.stopped_timers());
        });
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

    fn render_settings_tab(&self, ui: &mut egui::Ui) {
        ui.label("Settings (implemented in Wave 5).");
    }
}
