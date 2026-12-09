use eframe::egui;

#[derive(Default)]
struct TempusDeckApp;

impl TempusDeckApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("TempusDeck");
            ui.label("Placeholder - full app shell arrives in Wave 2.");
        });
    }
}

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TempusDeck")
            .with_inner_size([600.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "TempusDeck",
        native_options,
        Box::new(|cc| Ok(Box::new(TempusDeckApp::new(cc)))),
    )
}
