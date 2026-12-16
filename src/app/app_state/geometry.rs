//! Private `AppState` child holding the unchanged window-geometry accessors
//! (moved verbatim from `app_state.rs` to free line-cap room; no behavior
//! change, spec R17).

use crate::app::window_geometry::WindowGeometry;
use crate::persistence::StorageError;

use super::AppState;

impl AppState {
    /// Cached restored geometry from the boot read; by-value copy, never a DB read.
    pub fn restored_window_geometry(&self) -> Option<WindowGeometry> {
        self.window_geometry_store.restored()
    }

    /// Crate-visible save for the shell's clean-exit write (one `set` call).
    pub(crate) fn save_window_geometry(
        &mut self,
        geometry: WindowGeometry,
    ) -> Result<(), StorageError> {
        self.window_geometry_store.save(geometry)
    }
}
