//! The eframe application shell: `with_state` receives the preloaded app state;
//! `update` renders tabs and info windows, drains actions and schedules ticks.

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
use super::window_geometry::WindowGeometry;
use super::window_sizing::{
    constrain_size, content_size, minimum_size, SizeConstraints, TimerCounts, WindowOrientation,
};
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
}

impl TempusDeckApp {
    pub fn with_state(creation_context: &eframe::CreationContext<'_>, app_state: AppState) -> Self {
        style::apply(&creation_context.egui_ctx);
        Self {
            app_state,
            debounce: DebounceClock::new(),
            selected_tab: Tab::Running,
            initial_time_draft: InitialTimeDraft::default(),
            info_windows: InfoWindows::default(),
            size_applied: false,
            orientation: WindowOrientation::Vertical,
            latest_geometry: None,
        }
    }

    /// Launch-only one-shot sizing: restore if valid, else content fit.
    fn apply_initial_window_size_once(&mut self, ctx: &egui::Context) {
        if self.size_applied {
            return;
        }
        self.size_applied = true;
        if let Some(geometry) = self.app_state.restored_window_geometry() {
            self.apply_restored_size_once(ctx, geometry);
        } else {
            self.fit_window_to_content(ctx);
        }
    }

    fn apply_restored_size_once(&self, ctx: &egui::Context, geometry: WindowGeometry) {
        let target = constrain_size(geometry.inner_size(), self.current_constraints(ctx));
        self.send_constrained_size(ctx, target);
    }

    /// Reusable Wave 5 fit hook: dispatch by orientation, send min then target.
    fn fit_window_to_content(&self, ctx: &egui::Context) {
        let target = constrain_size(
            content_size(self.orientation, self.timer_counts()),
            self.current_constraints(ctx),
        );
        self.send_constrained_size(ctx, target);
    }

    fn current_constraints(&self, ctx: &egui::Context) -> SizeConstraints {
        SizeConstraints {
            orientation: self.orientation,
            screen: monitor_screen(ctx),
        }
    }

    fn send_constrained_size(&self, ctx: &egui::Context, target: (f32, f32)) {
        let minimum = minimum_size(self.current_constraints(ctx));
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::Vec2::new(
            minimum.0, minimum.1,
        )));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(
            target.0, target.1,
        )));
    }

    fn timer_counts(&self) -> TimerCounts {
        TimerCounts {
            active: self.app_state.active_timers_newest_first().len(),
            stopped: self.app_state.stopped_timers().len(),
        }
    }

    /// Caches constrained valid geometry; invalid frames keep the prior snapshot (R14).
    fn capture_geometry_snapshot(&mut self, ctx: &egui::Context) {
        let (inner_rect, outer_rect, monitor_size) = ctx.input(|input| {
            let viewport = input.viewport();
            (
                viewport.inner_rect,
                viewport.outer_rect,
                viewport.monitor_size,
            )
        });
        if let (Some(inner_rect), Some(outer_rect)) = (inner_rect, outer_rect) {
            let inner_size = (inner_rect.size().x, inner_rect.size().y);
            let outer_position = (outer_rect.min.x, outer_rect.min.y);
            let constraints = SizeConstraints {
                orientation: self.orientation,
                screen: monitor_size.map(|size| (size.x, size.y)),
            };
            let constrained_inner = constrain_size(inner_size, constraints);
            if let Some(geometry) = WindowGeometry::new(constrained_inner, outer_position) {
                self.latest_geometry = Some(geometry);
            }
        }
    }

    fn drain_actions(&mut self, actions: Vec<TabAction>) {
        let mut drain = ActionDrain {
            app_state: &mut self.app_state,
            initial_time_draft: &mut self.initial_time_draft,
            info_windows: &mut self.info_windows,
        };
        drain.drain(actions);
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
}

/// Monitor size in logical points from the viewport input (spec R8).
fn monitor_screen(ctx: &egui::Context) -> Option<(f32, f32)> {
    ctx.input(|input| input.viewport().monitor_size)
        .map(|size| (size.x, size.y))
}

impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_initial_window_size_once(ctx);
        self.capture_geometry_snapshot(ctx);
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

    /// Clean-exit write of one cached snapshot; errors go to stderr.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(geometry) = self.latest_geometry {
            if let Err(error) = self.app_state.save_window_geometry(geometry) {
                eprintln!("Failed to save window geometry: {error}");
            }
        }
    }
}
