//! egui application shell: boot wiring (`tempus_deck_app`), egui-free app state
//! over the repositories (`app_state`), tab dispatch (`tabs`), the action
//! debounce (`debounce`), boot errors (`boot_error`) and the clock and data-dir
//! helpers.
//! Module map: `.agent/project-info/architecture.md`. Product scope:
//! `.agent/project-info/brief.md`.

mod app_state;
mod boot_error;
mod clock;
mod data_dir;
#[allow(dead_code)]
mod debounce;
mod tabs;
mod tempus_deck_app;

pub use app_state::{AppState, AppStateSources};
pub use boot_error::BootError;
pub use clock::now_unix;
pub use tempus_deck_app::TempusDeckApp;
