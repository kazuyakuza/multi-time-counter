//! DTO extracted from `app_state` to keep that module under the file cap.

use std::path::PathBuf;

use super::checkpoint_store::CheckpointStore;
use super::window_geometry::WindowGeometryStore;
use crate::persistence::TimerRepository;
use crate::settings::AppSettingsStore;

/// DTO exception to the max-args rule (same precedent as `TimerStartRequest`).
pub struct AppStateSources {
    pub repository: TimerRepository,
    pub window_geometry_store: WindowGeometryStore,
    pub settings_store: AppSettingsStore,
    pub checkpoint_store: CheckpointStore,
    pub machine_timezone: String,
    pub database_path: PathBuf,
}
