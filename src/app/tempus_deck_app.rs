//! The eframe application shell: `with_state` receives the preloaded app state
//! and initializes the shell orientation from the cached settings; `update`
//! renders tabs, info windows, the History restore modal and the one-shot
//! crash-recovery modal, drains actions, applies an accepted orientation switch
//! once (shell field + one content fit), schedules the due checkpoint post-drain,
//! requests one immediate follow-up frame for an accepted change
//! and keeps the running-only tick cadence; `on_exit` clears the checkpoint
//! before the geometry write. The extracted window sizing/geometry helpers
//! live in the private `window` child, crash orchestration in `recovery`, and
//! exit-behavior close interception/deferred Close in the private `exit` child.

mod exit;
mod recovery;
mod window;

use std::time::Duration;

use eframe::egui;

use super::action_drain::ActionDrain;
use super::app_state::AppState;
use super::clock::now_unix;
use super::crash_recovery_dialog_state::CrashRecoveryDialogState;
use super::debounce::DebounceClock;
use super::exit_behavior::ExitBehavior;
use super::exit_confirm_dialog_state::ExitConfirmDialogState;
use super::history_restore_dialog::HistoryRestoreDialogView;
use super::history_restore_dialog_state::HistoryRestoreDialogState;
use super::info_window::InfoWindowView;
use super::info_window_state::InfoWindows;
use super::initial_time_draft::InitialTimeDraft;
use super::settings_session::SettingsSession;
use super::style;
use super::tabs::{Tab, TabAction, TabView};
use super::window_geometry::WindowGeometry;
use super::window_sizing::WindowOrientation;
use crate::domain::UnixSeconds;

/// Repaint cadence while any timer runs: ~4 Hz ticking (global decision D5).
const TICK_INTERVAL_MS: u64 = 250;

pub struct TempusDeckApp {
    app_state: AppState,
    debounce: DebounceClock,
    selected_tab: Tab,
    initial_time_draft: InitialTimeDraft,
    info_windows: InfoWindows,
    size_applied: bool,
    orientation: WindowOrientation,
    latest_geometry: Option<WindowGeometry>,
    history_restore_dialog: HistoryRestoreDialogState,
    crash_recovery_dialog: CrashRecoveryDialogState,
    exit_behavior: ExitBehavior,
    settings_session: SettingsSession,
    exit_confirm_dialog: ExitConfirmDialogState,
    allowed_to_close: bool,
    close_after_drain: bool,
}

impl TempusDeckApp {
    pub fn with_state(creation_context: &eframe::CreationContext<'_>, app_state: AppState) -> Self {
        style::apply(&creation_context.egui_ctx);
        let stale_checkpoint_exists = app_state.stale_crash_checkpoint_exists();
        let exit_behavior = app_state.exit_behavior();
        let settings_session = SettingsSession::new(app_state.settings().hourly_rate_defaults());
        let orientation = app_state.settings().layout_orientation();
        Self {
            app_state,
            debounce: DebounceClock::new(),
            selected_tab: Tab::Running,
            initial_time_draft: InitialTimeDraft::default(),
            info_windows: InfoWindows::default(),
            size_applied: false,
            orientation,
            latest_geometry: None,
            history_restore_dialog: HistoryRestoreDialogState::default(),
            crash_recovery_dialog: CrashRecoveryDialogState::new(stale_checkpoint_exists),
            exit_behavior,
            settings_session,
            exit_confirm_dialog: ExitConfirmDialogState::default(),
            allowed_to_close: false,
            close_after_drain: false,
        }
    }

    fn drain_actions(&mut self, ctx: &egui::Context, actions: Vec<TabAction>) -> bool {
        let (repaint_required, orientation_switch) = {
            let mut drain = ActionDrain {
                app_state: &mut self.app_state,
                initial_time_draft: &mut self.initial_time_draft,
                info_windows: &mut self.info_windows,
                history_restore_dialog: &mut self.history_restore_dialog,
                settings_session: &mut self.settings_session,
                exit_behavior: &mut self.exit_behavior,
                orientation_switch: None,
            };
            let repaint_required = drain.drain(actions);
            (repaint_required, drain.orientation_switch)
        };
        self.apply_orientation_switch(ctx, orientation_switch);
        repaint_required
    }

    fn show_info_windows(
        &mut self,
        ctx: &egui::Context,
        now: UnixSeconds,
        actions: &mut Vec<TabAction>,
    ) {
        let mut view = InfoWindowView {
            windows: &mut self.info_windows,
            now,
            debounce: &mut self.debounce,
            actions,
        };
        view.show(ctx);
    }

    fn show_history_restore_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<TabAction>) {
        if !self.history_restore_dialog.is_open() {
            return;
        }
        let mut view = HistoryRestoreDialogView {
            state: &mut self.history_restore_dialog,
            removed_count: self.app_state.removed_history_timer_count(),
            debounce: &mut self.debounce,
            actions,
        };
        view.show(ctx);
    }
}

impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_initial_window_size_once(ctx);
        self.capture_geometry_snapshot(ctx);
        let mut actions = Vec::new();
        self.handle_close_request(ctx, &mut actions);
        let now = now_unix();
        egui::CentralPanel::default().show(ctx, |ui| {
            let Self {
                app_state,
                debounce,
                selected_tab,
                initial_time_draft,
                settings_session,
                ..
            } = self;
            let mut tab_view = TabView {
                app_state: &*app_state,
                selected: selected_tab,
                orientation: self.orientation,
                now,
                debounce,
                initial_time_draft,
                settings_session,
                actions: &mut actions,
            };
            tab_view.show(ui);
        });
        self.show_info_windows(ctx, now, &mut actions);
        self.show_history_restore_dialog(ctx, &mut actions);
        self.show_crash_recovery_dialog(ctx, &mut actions);
        self.show_exit_confirm_dialog(ctx);
        let repaint_required = self.drain_actions(ctx, actions);
        self.save_checkpoint_after_drain(now);
        // Task 5 spec R19: ONE immediate follow-up frame for an accepted change the
        // drain classified in the R18 matrix, then the unchanged running-only cadence.
        if repaint_required {
            ctx.request_repaint();
        }
        // Repaint-on-tick (D5): the periodic request is scheduled only while at
        // least one timer runs, at TICK_INTERVAL_MS (~4 Hz); apart from the
        // accepted-change immediate request above, paused/stopped/empty frames
        // stay input-driven. This cadence is what makes debounce re-enable
        // observable without user input.
        if self.app_state.has_running_timers() {
            ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
        }
        self.close_after_drain_if_authorized(ctx);
    }

    /// Clean exit clears the checkpoint first, then writes one cached geometry
    /// snapshot; errors go to stderr and shutdown continues.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.clear_checkpoint_on_exit();
        if let Some(geometry) = self.latest_geometry {
            if let Err(error) = self.app_state.save_window_geometry(geometry) {
                eprintln!("Failed to save window geometry: {error}");
            }
        }
    }
}
