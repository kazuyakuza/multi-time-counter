//! Readonly presentation half of the per-timer info window: `From:`/`To:`
//! human UTC timestamp rows, the Timezone/rate/cost rows and the complete
//! ordered pause/resume event list whose values use the same human formatter
//! (R14/R16). Split from `info_window` to keep both renderer files within the
//! 200-line rule. Rendering only — no state mutation, AppState, repository or
//! clock access; existing Body sizing of the info rows is retained.

use eframe::egui;

use super::info_window_state::{counted_cost, InfoWindowSession};
use super::style;
use crate::domain::{EventKind, Timer, TimerEvent, TimerState, UnixSeconds};
use crate::time::format_human_utc;

/// Money formatting precision for rate and cost (R16 formatting constant,
/// not a `style.rs` visual metric).
const MONEY_DECIMAL_PLACES: usize = 2;

/// Param-object (max-args rule) for one session's readonly details and events.
pub(super) struct InfoDetails<'a> {
    session: &'a InfoWindowSession,
    now: UnixSeconds,
}

impl<'a> InfoDetails<'a> {
    pub(super) fn new(session: &'a InfoWindowSession, now: UnixSeconds) -> Self {
        Self { session, now }
    }

    /// R14 order: separator + From/To/Timezone/rate/cost, then
    /// separator + the pause/resume event list.
    pub(super) fn show(&self, ui: &mut egui::Ui) {
        self.render_readonly_details(ui);
        self.render_events(ui);
    }

    fn render_readonly_details(&self, ui: &mut egui::Ui) {
        let timer = self.session.timer();
        ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
        ui.separator();
        ui.label(format!("From: {}", format_human_utc(timer.started_at())));
        render_stopped_row(ui, timer);
        ui.label(format!("Timezone: {}", timer.timezone()));
        self.render_rate_and_cost_rows(ui);
    }

    fn render_rate_and_cost_rows(&self, ui: &mut egui::Ui) {
        let timer = self.session.timer();
        let Some(rate) = timer.hourly_rate() else {
            return;
        };
        ui.label(format!(
            "Hourly rate: {:.PREC$} / hour",
            rate.amount(),
            PREC = MONEY_DECIMAL_PLACES
        ));
        match counted_cost(timer, self.now) {
            Ok(Some(cost)) => ui.label(format!(
                "Cost: {:.PREC$}",
                cost,
                PREC = MONEY_DECIMAL_PLACES
            )),
            Ok(None) | Err(_) => ui.label("Cost: unavailable"),
        };
    }

    fn render_events(&self, ui: &mut egui::Ui) {
        ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
        ui.separator();
        ui.label(egui::RichText::new("Pause/resume events").strong());
        let events: Vec<&TimerEvent> = self.session.pause_resume_events().collect();
        if events.is_empty() {
            ui.label("No pause/resume events.");
            return;
        }
        for event in events {
            let prefix = match event.kind() {
                EventKind::Paused => "Paused",
                EventKind::Resumed => "Resumed",
                EventKind::Started | EventKind::Stopped => continue,
            };
            ui.label(format!("{prefix}: {}", format_human_utc(event.at())));
        }
    }
}

fn render_stopped_row(ui: &mut egui::Ui, timer: &Timer) {
    if let TimerState::Stopped = timer.state() {
        let stop_text = timer
            .stopped_at()
            .map(format_human_utc)
            .unwrap_or_else(|| "-".to_string());
        ui.label(format!("To: {stop_text}"));
    }
}
