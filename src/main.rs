#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Binary entry point: configures the eframe window and boots `TempusDeckApp`
//! from the `app` module. Release builds are GUI-only on Windows (no console
//! window); debug builds keep the console.

use eframe::egui;

use tempusdeck::app::TempusDeckApp;

const APP_NAME: &str = "TempusDeck";

fn main() -> eframe::Result {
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
        Box::new(|creation_context| Ok(Box::new(TempusDeckApp::new(creation_context)?))),
    )
}
