//! The eframe application shell: `with_state` receives the preloaded app
//! state (boot wiring lives in `main.rs`); `update` renders tabs, renders all
//! currently open info windows with the frame's `now`, drains deferred actions
//! through `action_drain`, and schedules repaint-on-tick while timers run (D5).

use std::time::Duration;

use eframe::egui;

use super::action_drain::ActionDrain;
use super::app_state::AppState;
use super::clock::now_unix;
use super::debounce::DebounceClock;
use super::info_window::InfoWindowView;
use super::info_window_state::InfoWindows;
use super::initial_time_draft::InitialTimeDraft;
use super::style;
use super::tabs::{Tab, TabAction, TabView};
use super::window_sizing;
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
}

impl TempusDeckApp {
    /// Sole construction path: receives the app state preloaded by
    /// `main.rs` before `run_native`; applies the app-wide style once.
    pub fn with_state(creation_context: &eframe::CreationContext<'_>, app_state: AppState) -> Self {
        style::apply(&creation_context.egui_ctx);
        Self {
            app_state,
            debounce: DebounceClock::new(),
            selected_tab: Tab::Running,
            initial_time_draft: InitialTimeDraft::default(),
            info_windows: InfoWindows::default(),
            size_applied: false,
        }
    }

    /// Launch-only one-shot guard: the fit runs exactly once, on the first
    /// `update`, before any panel rendering. Later frames, tab switches and
    /// actions never auto-resize, so user resizes are never fought.
    fn apply_initial_window_size_once(&mut self, ctx: &egui::Context) {
        if self.size_applied {
            return;
        }
        self.size_applied = true;
        self.fit_window_to_content(ctx);
    }

    /// Reusable fit-to-content resize (the Wave 5 hook): caps the content
    /// estimate by the monitor size when known and issues exactly one
    /// `InnerSize` command. A missing monitor size sends the uncapped
    /// estimate once; it is never polled or retried.
    fn fit_window_to_content(&self, ctx: &egui::Context) {
        let monitor_size = ctx.input(|input| input.viewport().monitor_size);
        let screen = monitor_size.map(|size| (size.x, size.y));
        let (width, height) = window_sizing::content_size(
            self.app_state.active_timers_newest_first().len(),
            self.app_state.stopped_timers().len(),
            screen,
        );
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(
            width, height,
        )));
    }

    /// Drains deferred actions through the extracted egui-free dispatcher
    /// (create/apply semantics unchanged; OpenInfo/SaveTimerDetails added).
    fn drain_actions(&mut self, actions: Vec<TabAction>) {
        let mut drain = ActionDrain {
            app_state: &mut self.app_state,
            initial_time_draft: &mut self.initial_time_draft,
            info_windows: &mut self.info_windows,
        };
        drain.drain(actions);
    }

    /// Renders all currently open info windows with the same frame `now`
    /// (R18 order: cards → windows → drain → repaint) and removes sessions
    /// closed via the titlebar control or the Close button.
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
}

impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_initial_window_size_once(ctx);
        let mut actions = Vec::new();
        let now = now_unix();
        egui::CentralPanel::default().show(ctx, |ui| {
            let Self {
                app_state,
                debounce,
                selected_tab,
                initial_time_draft,
                ..
            } = self;
            let mut tab_view = TabView {
                app_state: &*app_state,
                selected: selected_tab,
                now,
                debounce,
                initial_time_draft,
                actions: &mut actions,
            };
            tab_view.show(ui);
        });
        self.show_info_windows(ctx, now, &mut actions);
        self.drain_actions(actions);
        // Repaint-on-tick (D5): scheduled only while at least one timer runs, at
        // TICK_INTERVAL_MS (~4 Hz); paused/stopped/empty frames stay idle. This
        // cadence is what makes debounce re-enable observable without user input.
        if self.app_state.has_running_timers() {
            ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
        }
    }
}
