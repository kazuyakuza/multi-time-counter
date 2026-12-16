#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Binary entry point: boots the app state (data dir, SQLite connections,
//! machine timezone, persisted window geometry) BEFORE opening the window,
//! then runs the eframe app. Boot failures propagate: the runtime prints the
//! error to stderr and exits non-zero with no window at all (release builds
//! are GUI-only, so the failure is silent there — accepted for now). Debug
//! builds keep the console.

use std::error::Error;

use eframe::egui;

use tempusdeck::app::{
    boot_data_dir, launch_size, now_unix, AppState, AppStateSources, BootError, CheckpointStore,
    ExitBehaviorStore, LaunchInput, TempusDeckApp, TimerCounts, WindowGeometryStore,
    DATABASE_FILE_NAME,
};
use tempusdeck::persistence::{
    CheckpointRepository, SettingsRepository, StorageError, TimerRepository,
};

const APP_NAME: &str = "TempusDeck";

fn main() -> Result<(), Box<dyn Error>> {
    let app_state = boot_app_state()?;
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_resizable(true)
        .with_inner_size(initial_window_size(&app_state))
        .with_clamp_size_to_monitor_size(true);
    if let Some(geometry) = app_state.restored_window_geometry() {
        let (outer_x, outer_y) = geometry.outer_position();
        viewport = viewport.with_position(egui::pos2(outer_x, outer_y));
    }
    let native_options = eframe::NativeOptions {
        viewport,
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

/// Boot chain: data dir → database path → timer connection/repository →
/// settings connection/repository → window-geometry store (its single boot
/// read) → second settings connection/repository → exit-behavior store (its
/// single boot read/default write) → checkpoint connection/repository →
/// checkpoint store (its single boot load) → timezone → state. Any
/// connection/schema/get failure maps through the existing `BootError::Storage`
/// (spec §2).
fn boot_app_state() -> Result<AppState, BootError> {
    let data_directory = boot_data_dir()?;
    let database_path = data_directory.join(DATABASE_FILE_NAME);
    let timer_connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let repository = TimerRepository::new(timer_connection)?;
    let settings_connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let settings_repository = SettingsRepository::new(settings_connection)?;
    let window_geometry_store = WindowGeometryStore::new(settings_repository)?;
    let exit_settings_connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let exit_settings_repository = SettingsRepository::new(exit_settings_connection)?;
    let exit_behavior_store = ExitBehaviorStore::new(exit_settings_repository)?;
    let checkpoint_connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let checkpoint_repository = CheckpointRepository::new(checkpoint_connection)?;
    let checkpoint_store = CheckpointStore::new(checkpoint_repository, now_unix())?;
    let machine_timezone = iana_time_zone::get_timezone()?;
    Ok(AppState::new(AppStateSources {
        repository,
        window_geometry_store,
        exit_behavior_store,
        checkpoint_store,
        machine_timezone,
        database_path,
    })?)
}

/// Initial inner size: the restored geometry when valid, otherwise the
/// vertical content fallback (no monitor is known before the window exists;
/// the first-frame clamp applies the screen cap, spec R8).
fn initial_window_size(app_state: &AppState) -> [f32; 2] {
    let (width, height) = launch_size(LaunchInput {
        restored_inner_size: app_state
            .restored_window_geometry()
            .map(|geometry| geometry.inner_size()),
        counts: TimerCounts {
            active: app_state.active_timers_newest_first().len(),
            stopped: app_state.stopped_timers().len(),
        },
    });
    [width, height]
}
