//! egui application shell: window app, app state, tab dispatch and boot helpers.

mod app_state;
mod clock;
mod data_dir;
mod tabs;
mod tempus_deck_app;

pub use app_state::{AppState, AppStateSources, BootError};
pub use clock::now_unix;
pub use tempus_deck_app::TempusDeckApp;
