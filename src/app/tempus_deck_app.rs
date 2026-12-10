//! The eframe application shell: `new` performs boot wiring (data dir, SQLite
//! connection, machine timezone) and owns the app state; `update` renders tabs,
//! drains deferred actions, and schedules repaint-on-tick while timers run (D5).

use std::time::Duration;

use eframe::egui;

use super::app_state::{AppState, AppStateSources};
use super::boot_error::BootError;
use super::clock::now_unix;
use super::data_dir;
use super::debounce::DebounceClock;
use super::style;
use super::tabs::{Tab, TabAction, TabView};
use crate::persistence::{StorageError, TimerRepository, TimerTransition};

/// Repaint cadence while any timer runs: ~4 Hz ticking (global decision D5).
const TICK_INTERVAL_MS: u64 = 250;

pub struct TempusDeckApp {
    app_state: AppState,
    debounce: DebounceClock,
    selected_tab: Tab,
}

impl TempusDeckApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Result<Self, BootError> {
        style::apply(&creation_context.egui_ctx);
        let data_directory = data_dir::boot_data_dir()?;
        let database_path = data_directory.join(data_dir::DATABASE_FILE_NAME);
        let connection =
            rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
        let repository = TimerRepository::new(connection)?;
        let machine_timezone = iana_time_zone::get_timezone()?;
        let app_state = AppState::new(AppStateSources {
            repository,
            machine_timezone,
            database_path,
        })?;
        Ok(Self {
            app_state,
            debounce: DebounceClock::new(),
            selected_tab: Tab::Running,
        })
    }

    /// Errors are ignored at the UI layer and the lists are reloaded
    /// defensively (T3-D5: no-op + reload; no logging dependency in Wave 2).
    /// `now` is read per action at drain time (T3-D12).
    fn drain_actions(&mut self, actions: Vec<TabAction>) {
        for tab_action in actions {
            let outcome = match tab_action {
                TabAction::CreateTimer => self.app_state.create_timer(now_unix()),
                TabAction::Apply { timer_id, action } => self.app_state.apply(TimerTransition {
                    timer_id,
                    action,
                    at: now_unix(),
                }),
            };
            if outcome.is_err() {
                let _ = self.app_state.reload_from_db();
            }
        }
    }
}

impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut actions = Vec::new();
        let now = now_unix();
        egui::CentralPanel::default().show(ctx, |ui| {
            let Self {
                app_state,
                debounce,
                selected_tab,
            } = self;
            let mut tab_view = TabView {
                app_state: &*app_state,
                selected: selected_tab,
                now,
                debounce,
                actions: &mut actions,
            };
            tab_view.show(ui);
        });
        self.drain_actions(actions);
        // Repaint-on-tick (D5): scheduled only while at least one timer runs, at
        // TICK_INTERVAL_MS (~4 Hz); paused/stopped/empty frames stay idle. This
        // cadence is what makes debounce re-enable observable without user input.
        if self.app_state.has_running_timers() {
            ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
        }
    }
}
