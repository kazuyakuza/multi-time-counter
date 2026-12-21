//! egui application shell: boot wiring (`main.rs` performs the chain via the re-exported `boot_data_dir`/`DATABASE_FILE_NAME`), egui-free app state
//! over the repositories (`app_state`), tab dispatch (`tabs`), timer cards
//! (`timer_card`), the action debounce (`debounce`), boot errors (`boot_error`),
//! the initial-time draft (`initial_time_draft`), the initial-time input renderer
//! (`initial_time_input`), the Running-tab `Pause all` button renderer
//! (`pause_all_button`), the per-timer info-window session state
//! (`info_window_state`), the info-window renderer (`info_window`), its extracted
//! readonly-details renderer (`info_window_details`), the extracted post-render
//! action dispatcher (`action_drain`), the visual policy (`style`), the
//! persisted window geometry store (`window_geometry`), the window-size
//! estimator (`window_sizing`), the session-only History removals
//! (`app_state::history_removals`), the History restore dialog state and
//! renderer (`history_restore_dialog_state`, `history_restore_dialog`), the
//! egui-free crash-checkpoint store (`checkpoint_store`), the one-shot
//! crash-recovery dialog state and renderer (`crash_recovery_dialog_state`,
//! `crash_recovery_dialog`), the settings tab renderers (`settings_tab`,
//! `settings_choice_controls`, `settings_hourly_rate`), the shell-owned
//! `settings_session` drafts, the extracted `tab_action`, the per-timer
//! creation-rate draft (`creation_rate_draft`), its renderer
//! (`creation_rate_input`), the card rate/total row (`card_rate_row`), the
//! rated-creation DTO (`timer_creation`) and the private `debounce/settings` +
//! `action_drain/settings` children, and the clock and
//! data-dir helpers.
//! Module map: `.agent/project-info/architecture.md`. Product scope:
//! `.agent/project-info/brief.md`.

mod action_drain;
mod app_state;
mod app_state_sources;
mod boot_error;
mod card_rate_row;
mod checkpoint_store;
mod clock;
mod crash_recovery_dialog;
mod crash_recovery_dialog_state;
mod creation_rate_draft;
mod creation_rate_input;
mod data_dir;
mod debounce;
mod exit_behavior;
mod exit_confirm_dialog;
mod exit_confirm_dialog_state;
mod history_restore_dialog;
mod history_restore_dialog_state;
mod info_window;
mod info_window_details;
mod info_window_state;
mod initial_time_draft;
mod initial_time_input;
mod pause_all_button;
mod settings_choice_controls;
mod settings_hourly_rate;
mod settings_session;
mod settings_tab;
mod style;
mod tab_action;
mod tabs;
mod tempus_deck_app;
mod timer_card;
mod timer_creation;
mod window_geometry;
mod window_sizing;

pub use app_state::AppState;
pub use app_state_sources::AppStateSources;
pub use boot_error::BootError;
pub use checkpoint_store::CheckpointStore;
pub use clock::now_unix;
pub use data_dir::{boot_data_dir, DATABASE_FILE_NAME};
pub use tempus_deck_app::TempusDeckApp;
pub use window_geometry::{WindowGeometry, WindowGeometryStore};
pub use window_sizing::{launch_size, LaunchInput, TimerCounts};
