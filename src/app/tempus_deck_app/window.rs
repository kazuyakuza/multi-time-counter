//! Window sizing/geometry helpers extracted from the shell to keep the parent
//! module under the file cap. Behavior is unchanged: one-shot launch sizing,
//! the content-fit hook, constraints, timer counts, geometry snapshot and the
//! viewport monitor read.

use eframe::egui;

use super::TempusDeckApp;
use crate::app::window_geometry::WindowGeometry;
use crate::app::window_sizing::{
    constrain_size, content_size, minimum_size, SizeConstraints, TimerCounts, WindowOrientation,
};

impl TempusDeckApp {
    /// Launch-only one-shot sizing: restore if valid, else content fit.
    pub(super) fn apply_initial_window_size_once(&mut self, ctx: &egui::Context) {
        if self.size_applied {
            return;
        }
        if let Some(geometry) = self.app_state.restored_window_geometry() {
            self.apply_restored_size_once(ctx, geometry);
        } else {
            self.fit_window_to_content(ctx);
        }
        self.size_applied = true;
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

    /// Task 2 (spec R2): the ONLY runtime mutation of the shell orientation
    /// and the single non-boot fit site — consume the drain's accepted
    /// orientation-switch report once, then fit through the frozen hook.
    pub(super) fn apply_orientation_switch(
        &mut self,
        ctx: &egui::Context,
        switch: Option<WindowOrientation>,
    ) {
        if let Some(orientation) = switch {
            self.orientation = orientation;
            self.fit_window_to_content(ctx);
        }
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
    pub(super) fn capture_geometry_snapshot(&mut self, ctx: &egui::Context) {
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
}

/// Monitor size in logical points from the viewport input (spec R8).
fn monitor_screen(ctx: &egui::Context) -> Option<(f32, f32)> {
    ctx.input(|input| input.viewport().monitor_size)
        .map(|size| (size.x, size.y))
}
