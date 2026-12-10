#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Binary entry point: boots the app state (data dir, SQLite connection,
//! machine timezone) BEFORE opening the window, then runs the eframe app.
//! Boot failures propagate: the runtime prints the error to stderr and exits
//! non-zero with no window at all (release builds are GUI-only, so the
//! failure is silent there — accepted for now). Debug builds keep the console.

use std::error::Error;

use eframe::egui;

use tempusdeck::app::{
    boot_data_dir, content_size, AppState, AppStateSources, BootError, TempusDeckApp,
    DATABASE_FILE_NAME,
};
use tempusdeck::persistence::{StorageError, TimerRepository};

const APP_NAME: &str = "TempusDeck";

fn main() -> Result<(), Box<dyn Error>> {
    let app_state = boot_app_state()?;
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_resizable(true)
            .with_inner_size(initial_window_size(&app_state)),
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

/// Launch size from the preloaded state, without monitor info (the monitor
/// is not reliably known before the window exists; the first-frame clamp in
/// the app applies the screen cap).
fn initial_window_size(app_state: &AppState) -> [f32; 2] {
    let (width, height) = content_size(
        app_state.active_timers_newest_first().len(),
        app_state.stopped_timers().len(),
        None,
    );
    [width, height]
}
