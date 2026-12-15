//! Thin egui renderer for the Running tab's `Pause all` button (20261214 Task 5):
//! an always-present ordinary `egui::Button` disabled without RUNNING timers,
//! with a click-time RUNNING-only id capture queued as one `Apply(Pause)` per
//! id in slice order. Rendering only — it owns no persisted or session state,
//! no repository, no clock and no drain access.

use eframe::egui;

use super::debounce::DebounceClock;
use super::tabs::TabAction;
use crate::domain::TimerAction;
use crate::persistence::StoredTimer;

pub struct PauseAllButton<'a> {
    pub running_timers: &'a [StoredTimer],
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl PauseAllButton<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let gate_open = self.debounce.allow_pause_all();
        let enabled = pause_all_enabled(self.any_running_timer(), gate_open);
        let response = ui.add_enabled(enabled, egui::Button::new("Pause all"));
        if response.clicked() {
            self.queue_pause_all();
        }
    }

    fn any_running_timer(&self) -> bool {
        !self.running_timers.is_empty()
    }

    fn queue_pause_all(&mut self) {
        self.debounce.mark_pause_all_used();
        let running_ids: Vec<i64> = self.running_timers.iter().map(StoredTimer::id).collect();
        for timer_id in running_ids {
            self.actions.push(TabAction::Apply {
                timer_id,
                action: TimerAction::Pause,
            });
        }
    }
}

/// Compound enabled predicate (spec R2): both RUNNING presence and the open
/// 300 ms Pause-all gate are required. Named helper keeps boolean conditions
/// single-section.
fn pause_all_enabled(any_running: bool, gate_open: bool) -> bool {
    any_running && gate_open
}
