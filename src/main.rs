use eframe::egui;

use tempusdeck::app::TempusDeckApp;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TempusDeck")
            .with_resizable(true)
            .with_inner_size([600.0, 400.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        "TempusDeck",
        native_options,
        Box::new(|creation_context| {
            let application = TempusDeckApp::new(creation_context)?;
            Ok(Box::new(application))
        }),
    )
}
