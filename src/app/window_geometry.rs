//! egui-free persisted window geometry: a validated `WindowGeometry` value
//! (inner size + outer top-left, logical points) with a versioned text codec,
//! and a `WindowGeometryStore` that owns the `SettingsRepository`, reads the
//! record once during construction and saves it through a single `set` call
//! on clean exit. Canonical value: `v1,<inner_width>,<inner_height>,<outer_x>,<outer_y>`
//! (spec R6). No eframe/egui imports (spec V16).

use crate::persistence::{SettingsRepository, StorageError};

const GEOMETRY_KEY: &str = "window.geometry";
const GEOMETRY_FORMAT_VERSION: &str = "v1";
const GEOMETRY_FIELD_COUNT: usize = 5;

/// Validated main-window geometry: inner size and outer top-left, in logical
/// points. Copy so boot can inspect position and size without cloning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowGeometry {
    inner_size: (f32, f32),
    outer_position: (f32, f32),
}

impl WindowGeometry {
    /// Validates the complete record: the inner size must be finite and
    /// strictly positive on both axes; the outer position must be finite
    /// (zero and negative values are valid for multi-monitor layouts).
    pub fn new(inner_size: (f32, f32), outer_position: (f32, f32)) -> Option<Self> {
        if rejects_geometry(inner_size, outer_position) {
            return None;
        }
        Some(Self {
            inner_size,
            outer_position,
        })
    }

    pub fn inner_size(&self) -> (f32, f32) {
        self.inner_size
    }

    pub fn outer_position(&self) -> (f32, f32) {
        self.outer_position
    }

    /// Canonical versioned text: `v1,<w>,<h>,<x>,<y>` (Rust f32 Display is
    /// finite and locale-independent; negative positions are preserved).
    fn encode(&self) -> String {
        format!(
            "{},{},{},{},{}",
            GEOMETRY_FORMAT_VERSION,
            self.inner_size.0,
            self.inner_size.1,
            self.outer_position.0,
            self.outer_position.1
        )
    }

    /// Decodes the complete record or nothing: wrong version, wrong field
    /// count, non-numeric/non-finite field, or non-positive inner size
    /// reject the WHOLE record (spec R6).
    fn decode(value: &str) -> Option<Self> {
        let fields: Vec<&str> = value.split(',').collect();
        if fields.len() != GEOMETRY_FIELD_COUNT {
            return None;
        }
        if fields[0] != GEOMETRY_FORMAT_VERSION {
            return None;
        }
        let inner_width = parse_finite(fields[1])?;
        let inner_height = parse_finite(fields[2])?;
        let outer_x = parse_finite(fields[3])?;
        let outer_y = parse_finite(fields[4])?;
        Self::new((inner_width, inner_height), (outer_x, outer_y))
    }
}

fn rejects_geometry(inner_size: (f32, f32), outer_position: (f32, f32)) -> bool {
    !has_positive_inner_size(inner_size) || !has_finite_outer_position(outer_position)
}

fn has_positive_inner_size(inner_size: (f32, f32)) -> bool {
    inner_size.0.is_finite() && inner_size.0 > 0.0 && inner_size.1.is_finite() && inner_size.1 > 0.0
}

fn has_finite_outer_position(outer_position: (f32, f32)) -> bool {
    outer_position.0.is_finite() && outer_position.1.is_finite()
}

fn parse_finite(text: &str) -> Option<f32> {
    text.parse::<f32>().ok().filter(|value| value.is_finite())
}

/// Owns the settings repository; reads the geometry record ONCE during
/// construction and caches the decoded result. Later reads are cached-memory
/// only; a valid save is one `set` call (spec R7).
pub struct WindowGeometryStore {
    repository: SettingsRepository,
    restored: Option<WindowGeometry>,
}

impl WindowGeometryStore {
    /// Boot read: a storage error fails boot (`BootError::Storage` through
    /// the caller's `?`); a malformed/missing record silently falls back to
    /// `None` (spec R2/R6).
    pub fn new(repository: SettingsRepository) -> Result<Self, StorageError> {
        let restored = repository
            .get(GEOMETRY_KEY)?
            .and_then(|value| WindowGeometry::decode(&value));
        Ok(Self {
            repository,
            restored,
        })
    }

    /// Cached restore value; no DB access after construction (spec R7).
    pub fn restored(&self) -> Option<WindowGeometry> {
        self.restored
    }

    /// Encodes and saves the geometry with a single upsert `set` call.
    pub fn save(&mut self, geometry: WindowGeometry) -> Result<(), StorageError> {
        self.repository.set(GEOMETRY_KEY, &geometry.encode())
    }
}

#[cfg(test)]
#[path = "window_geometry_tests.rs"]
mod tests;
