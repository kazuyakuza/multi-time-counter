//! Thin egui renderer for every currently open timer info window (R14):
//! editable Name/Comment editors, Save changes/Close controls, the inline
//! save-error row, readonly details (Started/Stopped/Timezone/Rate/Cost)
//! and the complete pause/resume event list. Rendering only — it queues
//! `TabAction`s and holds no AppState, repository, clock or domain mutation
//! access. Window identity is stable per timer id; all metrics come from
//! `style`, money precision from the local formatting constant.

use eframe::egui;

use super::debounce::{DebounceAction, DebounceClock};
use super::info_window_state::{counted_cost, InfoWindowSession, InfoWindows};
use super::style;
use super::tabs::TabAction;
use crate::domain::{EventKind, Timer, TimerState, UnixSeconds};
use crate::persistence::TimerDetailsUpdate;
use crate::time::format_iso_utc;

/// Stable window-id prefix: two equal display names or a renamed window
/// must never merge egui window memory (R14).
const INFO_WINDOW_ID_PREFIX: &str = "timer_info";

/// Money formatting precision for rate and cost (R16 formatting constant,
/// not a `style.rs` visual metric).
const MONEY_DECIMAL_PLACES: usize = 2;

/// Param-object exception to the max-args rule: everything one frame of
/// info-window rendering needs (R12).
pub struct InfoWindowView<'a> {
    pub windows: &'a mut InfoWindows,
    pub now: UnixSeconds,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

/// Everything one open window's body needs for the current frame.
struct InfoWindowBody<'a> {
    session: &'a mut InfoWindowSession,
    timer_id: i64,
    now: UnixSeconds,
    debounce: &'a mut DebounceClock,
    actions: &'a mut Vec<TabAction>,
    close_requested: bool,
}

impl InfoWindowView<'_> {
    /// Renders every open session on the shared context and removes
    /// sessions closed via the titlebar control or the Close button (R13).
    pub fn show(&mut self, ctx: &egui::Context) {
        let InfoWindowView {
            windows,
            now,
            debounce,
            actions,
        } = self;
        let mut closed_ids: Vec<i64> = Vec::new();
        for timer_id in windows.open_session_ids() {
            let Some(session) = windows.session_mut(timer_id) else {
                continue;
            };
            if !session.is_open() {
                closed_ids.push(timer_id);
                continue;
            }
            let mut body = InfoWindowBody {
                session,
                timer_id,
                now: *now,
                debounce,
                actions,
                close_requested: false,
            };
            let titlebar_closed = show_window(ctx, &mut body);
            if window_should_close(titlebar_closed, body.close_requested) {
                closed_ids.push(timer_id);
            }
        }
        for timer_id in closed_ids {
            windows.close(timer_id);
        }
    }
}

/// Builds and shows one floating window; returns whether the titlebar
/// close control fired (egui flips the `open` flag it is given).
fn show_window(ctx: &egui::Context, body: &mut InfoWindowBody<'_>) -> bool {
    let mut open = true;
    let title = format!("Timer info — {}", body.session.timer().display_name());
    let window = egui::Window::new(title)
        .open(&mut open)
        .id(egui::Id::new((INFO_WINDOW_ID_PREFIX, body.timer_id)))
        .collapsible(false)
        .resizable(true)
        .vscroll(true)
        .default_size(egui::Vec2::new(
            style::INFO_WINDOW_DEFAULT_WIDTH,
            style::INFO_WINDOW_DEFAULT_HEIGHT,
        ));
    let _ = window.show(ctx, |ui| render_body(ui, body));
    open
}

fn window_should_close(titlebar_closed: bool, close_requested: bool) -> bool {
    titlebar_closed || close_requested
}

/// The exact R14 top-to-bottom order: editors, save/close row, error row,
/// separator + readonly details, separator + event list. `close_requested`
/// lives on the body — the Close button flips it, the show loop reads it.
fn render_body(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    render_editors(ui, body);
    render_save_row(ui, body);
    render_error_row(ui, body);
    render_readonly_details(ui, body);
    render_events(ui, body);
}

fn render_editors(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    let name_label = ui.label("Name");
    let name_edit = egui::TextEdit::singleline(body.session.name_draft_mut())
        .desired_width(ui.available_width());
    ui.add(name_edit).labelled_by(name_label.id);
    ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
    let comment_label = ui.label("Comment");
    let comment_edit = egui::TextEdit::multiline(body.session.comment_draft_mut())
        .desired_width(ui.available_width())
        .desired_rows(style::INFO_COMMENT_ROWS);
    ui.add(comment_edit).labelled_by(comment_label.id);
}

fn render_save_row(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
    ui.horizontal_wrapped(|row| {
        render_save_button(row, body);
        render_close_button(row, body);
    });
}

fn render_save_button(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    let save_enabled = save_changes_enabled(body.session, body.timer_id, body.debounce);
    let response = ui.add_enabled(save_enabled, egui::Button::new("Save changes"));
    if response.clicked() {
        body.debounce
            .mark_used(body.timer_id, DebounceAction::SaveDetails);
        body.session.clear_save_error();
        body.actions.push(TabAction::SaveTimerDetails {
            update: TimerDetailsUpdate {
                timer_id: body.timer_id,
                name: body.session.name_draft().to_string(),
                comment: body.session.comment_draft().to_string(),
            },
        });
    }
}

fn render_close_button(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    if ui.button("Close").clicked() {
        body.close_requested = true;
    }
}

/// Compound Save predicate behind a named helper (R15): dirty AND gated.
fn save_changes_enabled(
    session: &InfoWindowSession,
    timer_id: i64,
    debounce: &DebounceClock,
) -> bool {
    session.is_dirty() && debounce.allow(timer_id, DebounceAction::SaveDetails)
}

fn render_error_row(ui: &mut egui::Ui, body: &InfoWindowBody<'_>) {
    if let Some(error) = body.session.save_error() {
        ui.label(
            egui::RichText::new(format!("Timer details update error: {error}"))
                .color(ui.visuals().error_fg_color),
        );
    }
}

fn render_readonly_details(ui: &mut egui::Ui, body: &InfoWindowBody<'_>) {
    let timer = body.session.timer();
    ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
    ui.separator();
    ui.label(format!("Started: {}", format_iso_utc(timer.started_at())));
    render_stopped_row(ui, timer);
    ui.label(format!("Timezone: {}", timer.timezone()));
    render_rate_and_cost_rows(ui, timer, body.now);
}

fn render_stopped_row(ui: &mut egui::Ui, timer: &Timer) {
    if let TimerState::Stopped = timer.state() {
        let stop_text = timer
            .stopped_at()
            .map(format_iso_utc)
            .unwrap_or_else(|| "-".to_string());
        ui.label(format!("Stopped: {stop_text}"));
    }
}

fn render_rate_and_cost_rows(ui: &mut egui::Ui, timer: &Timer, now: UnixSeconds) {
    let Some(rate) = timer.hourly_rate() else {
        return;
    };
    ui.label(format!(
        "Hourly rate: {:.PREC$} / hour",
        rate.amount(),
        PREC = MONEY_DECIMAL_PLACES
    ));
    match counted_cost(timer, now) {
        Ok(Some(cost)) => ui.label(format!(
            "Cost: {:.PREC$}",
            cost,
            PREC = MONEY_DECIMAL_PLACES
        )),
        Ok(None) | Err(_) => ui.label("Cost: unavailable"),
    };
}

fn render_events(ui: &mut egui::Ui, body: &InfoWindowBody<'_>) {
    ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
    ui.separator();
    ui.label(egui::RichText::new("Pause/resume events").strong());
    let events: Vec<&crate::domain::TimerEvent> = body.session.pause_resume_events().collect();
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
        ui.label(format!("{prefix}: {}", format_iso_utc(event.at())));
    }
}
