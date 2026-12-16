//! DTO extracted from `app_state` to keep that module under the file cap.

use std::path::PathBuf;

use super::checkpoint_store::CheckpointStore;
use super::exit_behavior::ExitBehaviorStore;
use super::window_geometry::WindowGeometryStore;
use crate::persistence::TimerRepository;

/// DTO exception to the max-args rule (same precedent as `TimerStartRequest`).
pub struct AppStateSources {
    pub repository: TimerRepository,
    pub window_geometry_store: WindowGeometryStore,
    pub exit_behavior_store: ExitBehaviorStore,
    pub checkpoint_store: CheckpointStore,
    pub machine_timezone: String,
    pub database_path: PathBuf,
}
