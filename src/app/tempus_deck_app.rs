//! The eframe application shell: `new` performs boot wiring (data dir, SQLite
//! connection, machine timezone) and owns the app state; `update` renders the
//! selected tab through `tabs::TabView`.

use eframe::egui;

use super::app_state::{AppState, AppStateSources};
use super::boot_error::BootError;
use super::data_dir;
use super::tabs::{Tab, TabView};
use crate::persistence::{StorageError, TimerRepository};

pub struct TempusDeckApp {
    app_state: AppState,
    selected_tab: Tab,
}

impl TempusDeckApp {
    pub fn new(_creation_context: &eframe::CreationContext<'_>) -> Result<Self, BootError> {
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
            selected_tab: Tab::Running,
        })
    }
}

impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut tab_view = TabView {
                app_state: &self.app_state,
                selected: &mut self.selected_tab,
            };
            tab_view.show(ui);
        });
    }
}
