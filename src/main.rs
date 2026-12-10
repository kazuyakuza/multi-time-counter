#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Binary entry point: boots the app state (data dir, SQLite connection,
//! machine timezone) BEFORE opening the window, then runs the eframe app.
//! Boot failures propagate: the runtime prints the error to stderr and exits
//! non-zero with no window at all (release builds are GUI-only, so the
//! failure is silent there — accepted for now). Debug builds keep the console.

use std::error::Error;

use eframe::egui;

use tempusdeck::app::{
    boot_data_dir, AppState, AppStateSources, BootError, TempusDeckApp, DATABASE_FILE_NAME,
};
use tempusdeck::persistence::{StorageError, TimerRepository};

const APP_NAME: &str = "TempusDeck";

fn main() -> Result<(), Box<dyn Error>> {
    let app_state = boot_app_state()?;
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_resizable(true)
            .with_inner_size([600.0, 400.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(|creation_context| {
            Ok(Box::new(TempusDeckApp::with_state(
                creation_context,
                app_state,
            )))
        }),
    )?;
    Ok(())
}

/// Boot chain, unchanged in order from the former `TempusDeckApp::new`:
/// data dir → database path → connection → repository → timezone → state.
/// `?` preserves the `BootError::{DataDir, Storage, Timezone}` variants.
fn boot_app_state() -> Result<AppState, BootError> {
    let data_directory = boot_data_dir()?;
    let database_path = data_directory.join(DATABASE_FILE_NAME);
    let connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let repository = TimerRepository::new(connection)?;
    let machine_timezone = iana_time_zone::get_timezone()?;
    Ok(AppState::new(AppStateSources {
        repository,
        machine_timezone,
        database_path,
    })?)
}
