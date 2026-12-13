//! Thin egui renderer for every currently open timer info window (R14):
//! editable Name/Comment editors, Save changes/Close controls, the inline
//! save-error row, readonly details (Started/Stopped/Timezone/Rate/Cost)
//! and the complete pause/resume event list. Rendering only — it queues
//! `TabAction`s and holds no AppState, repository, clock or domain mutation
//! access. Window identity is stable per timer id; all metrics come from
//! `style`, money precision from the local formatting constant.

use eframe::egui;

use super::debounce::{DebounceAction, DebounceClock};
use super::info_window_details::InfoDetails;
use super::info_window_state::{InfoWindowSession, InfoWindows};
use super::style;
use super::tabs::TabAction;
use crate::domain::UnixSeconds;
use crate::persistence::TimerDetailsUpdate;

/// Stable window-id prefix: two equal display names or a renamed window
/// must never merge egui window memory (R14).
const INFO_WINDOW_ID_PREFIX: &str = "timer_info";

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
/// close control fired. egui keeps the supplied flag set while the window is
/// normally open and clears it only when the user closes the titlebar.
fn show_window(ctx: &egui::Context, body: &mut InfoWindowBody<'_>) -> bool {
    let mut titlebar_open = true;
    let title = format!("Timer info — {}", body.session.timer().display_name());
    let window = egui::Window::new(title)
        .open(&mut titlebar_open)
        .id(egui::Id::new((INFO_WINDOW_ID_PREFIX, body.timer_id)))
        .collapsible(false)
        .resizable(true)
        .vscroll(true)
        .default_size(egui::Vec2::new(
            style::INFO_WINDOW_DEFAULT_WIDTH,
            style::INFO_WINDOW_DEFAULT_HEIGHT,
        ));
    let _ = window.show(ctx, |ui| render_body(ui, body));
    !titlebar_open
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
    let details = InfoDetails::new(&*body.session, body.now);
    details.show(ui);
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
